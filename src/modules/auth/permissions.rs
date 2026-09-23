use std::collections::HashSet;

pub const ALL_PERMISSION: &str = "*";
pub const ADMIN_ROLE_CODE: &str = "admin";

pub const SENSITIVE_PERMISSIONS: &[&str] = &["user:manage", "role:manage"];

pub const PERMISSIONS: &[(&str, &str)] = &[
    ("user:manage", "用户管理"),
    ("role:manage", "角色管理"),
    ("category:manage", "药材分类管理"),
    ("origin:manage", "药材产地域管理"),
    ("herb:manage", "中药管理"),
    ("decoction:manage", "汤药管理"),
];

pub fn all_permission_codes() -> Vec<&'static str> {
    PERMISSIONS.iter().map(|(c, _)| *c).collect()
}

pub fn permission_names() -> Vec<(&'static str, &'static str)> {
    PERMISSIONS.iter().map(|(c, n)| (*c, *n)).collect()
}

pub fn validate_permissions(codes: &[String]) -> Result<Vec<String>, String> {
    let mut result = Vec::new();
    for raw in codes {
        let code = raw.trim().to_string();
        if code.is_empty() { continue; }
        if !PERMISSIONS.iter().any(|(c, _)| *c == code) {
            return Err(format!("未知权限编码: {}", code));
        }
        if !result.contains(&code) {
            result.push(code);
        }
    }
    Ok(result)
}

pub fn permission_catalog_json() -> Vec<serde_json::Value> {
    PERMISSIONS.iter().map(|(code, name)| serde_json::json!({"code": code, "name": name})).collect()
}

pub fn is_admin_permission(permissions: &[String]) -> bool {
    permissions.iter().any(|p| p == ALL_PERMISSION)
}

pub fn compute_granted_permissions(roles: &[RoleView]) -> Option<HashSet<String>> {
    if roles.iter().any(|r| r.role_code == ADMIN_ROLE_CODE) {
        return None;
    }
    let mut granted = HashSet::new();
    for r in roles {
        granted.extend(r.permissions.iter().cloned());
    }
    Some(granted)
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct RoleView {
    pub id: i32,
    pub role_code: String,
    pub role_name: String,
    pub description: Option<String>,
    pub permissions: Vec<String>,
}