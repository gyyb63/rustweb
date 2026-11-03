import { request } from '@/utils/request'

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

export interface LoginResponse {
  access_token: string
  refresh_token: string
  token_type: string
  expires_in: number
  user: UserProfile
}

/** 用户登录 */
export function login(data: LoginRequest): Promise<LoginResponse> {
  return request.post<LoginResponse>('/auth/login', data) as unknown as Promise<LoginResponse>
}

/** 刷新令牌 */
export function refresh(data: { token: string }): Promise<{ access_token: string; refresh_token: string }> {
  return request.post('/auth/refresh', data) as unknown as Promise<{ access_token: string; refresh_token: string }>
}

/** 用户登出 */
export function logout(data: { token: string }): Promise<void> {
  return request.post('/auth/logout', data) as unknown as Promise<void>
}

/** 获取当前用户信息 */
export function getMe(): Promise<UserProfile> {
  return request.get<UserProfile>('/auth/me') as unknown as Promise<UserProfile>
}

/** 检查管理员权限（演示端点） */
export function checkAdmin(): Promise<string> {
  return request.get<string>('/auth/admin-only') as unknown as Promise<string>
}
