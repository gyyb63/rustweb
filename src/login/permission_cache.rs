use once_cell::sync::Lazy;
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::time::Instant;

/// 角色视图快照：缓存内保存序列化就绪的角色数据（含权限列表拆分）。
#[derive(Debug, Clone)]
pub struct RoleView {
    pub id: i32,
    pub role_code: String,
    pub role_name: String,
    pub description: Option<String>,
    pub permissions: Vec<String>,
}

impl RoleView {
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "id": self.id,
            "roleCode": self.role_code,
            "roleName": self.role_name,
            "description": self.description,
            "permissions": self.permissions,
        })
    }
}

struct Entry {
    expire_at: Instant,
    role_ids: HashSet<i32>,
    roles: Vec<RoleView>,
    granted: Option<HashSet<String>>,
}

struct Inner {
    store: HashMap<i32, Entry>,
    hits: i64,
    misses: i64,
}

const DEFAULT_TTL_SECONDS: f64 = 60.0;
const DEFAULT_MAXSIZE: usize = 10_000;

pub struct PermissionCache {
    ttl: f64,
    maxsize: usize,
    inner: Mutex<Inner>,
}

impl PermissionCache {
    pub fn new(ttl: f64, maxsize: usize) -> Self {
        PermissionCache {
            ttl: ttl.max(0.001),
            maxsize: maxsize.max(1),
            inner: Mutex::new(Inner {
                store: HashMap::new(),
                hits: 0,
                misses: 0,
            }),
        }
    }

    /// 命中返回 (roles, perms|None) 快照副本；未命中或已过期返回 None（懒过期回收）。
    pub fn get(&self, user_id: i32) -> Option<(Vec<RoleView>, Option<HashSet<String>>)> {
        let mut inner = self.inner.lock().unwrap();
        let Some(entry) = inner.store.get(&user_id) else {
            return None;
        };
        if Instant::now() > entry.expire_at {
            inner.store.remove(&user_id);
            inner.misses += 1;
            return None;
        }
        let snapshot = (entry.roles.clone(), entry.granted.clone());
        inner.hits += 1;
        Some(snapshot)
    }

    pub fn set(
        &self,
        user_id: i32,
        roles: Vec<RoleView>,
        granted: Option<HashSet<String>>,
    ) {
        let mut inner = self.inner.lock().unwrap();
        let role_ids: HashSet<i32> = roles.iter().map(|r| r.id).collect();
        let expire_at = Instant::now()
            .checked_add(std::time::Duration::from_secs_f64(self.ttl))
            .unwrap_or_else(|| Instant::now() + std::time::Duration::from_secs(60));
        inner.store.insert(
            user_id,
            Entry {
                expire_at,
                role_ids,
                roles,
                granted,
            },
        );
        inner.store.retain(|_, e| Instant::now() <= e.expire_at);
        while inner.store.len() > self.maxsize {
            let mut oldest: Option<i32> = None;
            let mut oldest_at = Instant::now();
            for (uid, e) in inner.store.iter() {
                if oldest.is_none() || e.expire_at < oldest_at {
                    oldest = Some(*uid);
                    oldest_at = e.expire_at;
                }
            }
            if let Some(victim) = oldest {
                inner.store.remove(&victim);
            } else {
                break;
            }
        }
    }

    pub fn invalidate_user(&self, user_id: i32) {
        self.inner.lock().unwrap().store.remove(&user_id);
    }

    pub fn invalidate_role(&self, role_id: i32) {
        let mut inner = self.inner.lock().unwrap();
        let victims: Vec<i32> = inner
            .store
            .iter()
            .filter(|(_, e)| e.role_ids.contains(&role_id))
            .map(|(uid, _)| *uid)
            .collect();
        for uid in victims {
            inner.store.remove(&uid);
        }
    }

    pub fn invalidate_all(&self) {
        self.inner.lock().unwrap().store.clear();
    }

    pub fn clear(&self) {
        let mut inner = self.inner.lock().unwrap();
        inner.store.clear();
        inner.hits = 0;
        inner.misses = 0;
    }
}

/// 全局单例：登录/权限校验/失效路径共用同一实例（进程内实现，多实例部署需替换为 Redis 等共享缓存）。
pub static PERMISSION_CACHE: Lazy<PermissionCache> =
    Lazy::new(|| PermissionCache::new(DEFAULT_TTL_SECONDS, DEFAULT_MAXSIZE));

/// 统计：命中数 / 未命中数 / 当前条目数（供 metrics 快照）。
pub fn stats() -> (i64, i64, usize) {
    let inner = PERMISSION_CACHE.inner.lock().unwrap();
    (inner.hits, inner.misses, inner.store.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(id: i32) -> RoleView {
        RoleView {
            id,
            role_code: format!("r{id}"),
            role_name: format!("R{id}"),
            description: None,
            permissions: vec![],
        }
    }

    #[test]
    fn roundtrip_and_invalidate() {
        let cache = PermissionCache::new(60.0, 10);
        cache.set(1, vec![view(2)], Some(HashSet::new()));
        let (roles, _) = cache.get(1).unwrap();
        assert_eq!(roles.len(), 1);
        cache.invalidate_role(2);
        assert!(cache.get(1).is_none());
        cache.set(2, vec![view(3)], Some(HashSet::new()));
        cache.invalidate_user(2);
        assert!(cache.get(2).is_none());
    }
}