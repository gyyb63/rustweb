/**
 * 令牌与身份信息统一入口
 *
 * 当前使用 localStorage，集中管理是为了避免各页面重复读写 key；
 * 后续迁移到 httpOnly Cookie / 内存存储时只需改这里。
 */

const ACCESS_TOKEN_KEY = 'access_token'
const REFRESH_TOKEN_KEY = 'refresh_token'

/** JWT 载荷（与后端 Claims 对应） */
export interface JwtClaims {
  /** 用户 ID */
  sub: number
  /** 用户名 */
  username: string
  /** 角色编码列表 */
  roles: string[]
  /** 权限编码列表；admin 为 ['*'] */
  permissions: string[]
  /** 过期时间（秒级 Unix 时间戳） */
  exp: number
  /** 签发时间（秒级 Unix 时间戳） */
  iat: number
  /** 令牌类型：'access' | 'refresh' */
  typ: string
  /** 会话 ID（对应后端 sys_user_session.session_id，用于登录互斥） */
  sid: string
}

/** 读取 access token */
export function getAccessToken(): string | null {
  return localStorage.getItem(ACCESS_TOKEN_KEY)
}

/** 读取 refresh token */
export function getRefreshToken(): string | null {
  return localStorage.getItem(REFRESH_TOKEN_KEY)
}

/** 写入登录成功后返回的令牌对 */
export function setTokens(accessToken: string, refreshToken: string): void {
  localStorage.setItem(ACCESS_TOKEN_KEY, accessToken)
  localStorage.setItem(REFRESH_TOKEN_KEY, refreshToken)
}

/** 清理本地令牌 */
export function clearTokens(): void {
  localStorage.removeItem(ACCESS_TOKEN_KEY)
  localStorage.removeItem(REFRESH_TOKEN_KEY)
}

/**
 * 解析 access token 的 JWT 载荷
 *
 * 仅用于前端展示与按钮门禁，不做签名校验（签名由后端中间件负责）。
 * 解析失败返回 null，调用方需按“无权限”处理。
 */
export function getClaims(): JwtClaims | null {
  const token = getAccessToken()
  if (!token) return null

  const parts = token.split('.')
  if (parts.length !== 3) return null

  try {
    const base64 = parts[1].replace(/-/g, '+').replace(/_/g, '/')
    const json = decodeURIComponent(
      atob(base64)
        .split('')
        .map((char) => `%${char.charCodeAt(0).toString(16).padStart(2, '0')}`)
        .join(''),
    )
    const claims = JSON.parse(json) as JwtClaims
    return claims.typ === 'access' ? claims : null
  } catch {
    return null
  }
}

/** access token 是否已过期（无有效载荷也视为过期） */
export function isAccessTokenExpired(): boolean {
  const claims = getClaims()
  return !claims || claims.exp * 1000 <= Date.now()
}

/**
 * 是否拥有指定权限
 *
 * 'permissions' 含 '*' 表示全量权限；前端仅作体验控制，
 * 真正的权限校验始终由后端 permission_middleware 完成。
 */
export function can(permission: string): boolean {
  const claims = getClaims()
  if (!claims) return false
  return claims.permissions.includes('*') || claims.permissions.includes(permission)
}

/**
 * 当前登录用户是否为系统管理员
 *
 * 判断口径与后端 `PermissionPolicy("admin")` 保持一致：
 * 角色编码含 `admin`，或权限编码含 `*`。
 */
export function isAdminUser(): boolean {
  const claims = getClaims()
  if (!claims) return false
  return claims.roles.includes('admin') || claims.permissions.includes('*')
}
