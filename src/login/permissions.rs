pub const ALL_PERMISSION: &str = "*";
pub const ADMIN_ROLE_CODE: &str = "admin";

pub const SENSITIVE_PERMISSIONS: [&str; 2] = ["user:manage", "role:manage"];

pub const PERMISSIONS: [(&str, &str); 6] = [
    ("user:manage", "用户管理"),
    ("role:manage", "角色管理"),
    ("category:manage", "药材分类管理"),
    ("origin:manage", "药材产地域管理"),
    ("herb:manage", "中药管理"),
    ("decoction:manage", "汤药管理"),
];

/// 校验并去重权限编码；未知编码返回 Err（由调用方转 400）。
pub fn validate_permissions(codes: &[String]) -> Result<Vec<String>, String> {
    let mut result: Vec<String> = Vec::new();
    for raw in codes {
        let code = raw.trim().to_string();
        if code.is_empty() {
            continue;
        }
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
    PERMISSIONS
        .iter()
        .map(|(code, name)| serde_json::json!({"code": code, "name": name}))
        .collect()
}