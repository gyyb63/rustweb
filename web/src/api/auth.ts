import { http } from '@/utils/request'

export interface LoginRequest {
  username: string
  password: string
}

export interface UserProfile {
  id: number
  username: string
  email: string
  roles: string[]
}

export interface TokenPair {
  access_token: string
  refresh_token: string
  token_type: string
  expires_in: number
}

export interface LoginResponse extends TokenPair {
  user: UserProfile
}

/** 用户登录 */
export function login(data: LoginRequest): Promise<LoginResponse> {
  return http.post<LoginResponse>('/auth/login', data)
}

/** 刷新令牌 */
export function refresh(data: { token: string }): Promise<TokenPair> {
  return http.post<TokenPair>('/auth/refresh', data)
}

/** 用户登出（把指定令牌加入服务端黑名单） */
export function logout(data: { token: string }): Promise<void> {
  return http.post<void>('/auth/logout', data)
}

/** 获取当前用户信息 */
export function getMe(): Promise<UserProfile> {
  return http.get<UserProfile>('/auth/me')
}

/** 检查管理员权限（演示端点） */
export function checkAdmin(): Promise<string> {
  return http.get<string>('/auth/admin-only')
}
