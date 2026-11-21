import { http } from '@/utils/request'

/** 用户列表 / 详情行（字段与后端 DTO 一致） */
export interface UserItem {
  id: number
  name: string
  username: string
  email: string
  phone: string
  role_id: number
  role_code: string
  role_name: string
  store_id: number | null
  store_name: string
  /** 1=启用，0=停用 */
  status: number
  /** RFC3339 UTC 时间；无记录为 null */
  last_login: string | null
  create_time: string
}

export interface UserQueryParams {
  page?: number
  page_size?: number
  keyword?: string
  role_id?: number
  store_id?: number
  status?: number
}

export interface UserPageResponse {
  list: UserItem[]
  total: number
  page: number
  page_size: number
}

export interface StoreOption {
  id: number
  store_code: string
  store_name: string
}

export interface RoleOption {
  id: number
  role_code: string
  role_name: string
}

export interface CreateUserRequest {
  username: string
  password: string
  name: string
  email?: string
  phone?: string
  role_id: number
  store_id?: number | null
}

export interface UpdateUserRequest {
  name: string
  email?: string
  phone?: string
  role_id: number
  store_id?: number | null
}

export interface ResetPasswordRequest {
  password: string
}

export interface UserStatusUpdateRequest {
  /** 1=启用，0=停用 */
  status: number
}

/** 获取用户分页列表 */
export function listUsers(params: UserQueryParams = {}): Promise<UserPageResponse> {
  return http.get<UserPageResponse>('/api/admin/users', { params })
}

/** 获取用户详情 */
export function getUser(id: number): Promise<UserItem> {
  return http.get<UserItem>(`/api/admin/users/${id}`)
}

/** 新增用户 */
export function createUser(data: CreateUserRequest): Promise<UserItem> {
  return http.post<UserItem>('/api/admin/users', data)
}

/** 更新用户 */
export function updateUser(id: number, data: UpdateUserRequest): Promise<UserItem> {
  return http.put<UserItem>(`/api/admin/users/${id}`, data)
}

/** 重置密码 */
export function resetUserPassword(id: number, data: ResetPasswordRequest): Promise<void> {
  return http.post<void>(`/api/admin/users/${id}/reset-password`, data)
}

/** 启用 / 停用用户 */
export function updateUserStatus(id: number, data: UserStatusUpdateRequest): Promise<void> {
  return http.put<void>(`/api/admin/users/${id}/status`, data)
}

/** 门店下拉选项 */
export function listStoreOptions(): Promise<StoreOption[]> {
  return http.get<StoreOption[]>('/api/admin/stores/options')
}

/** 角色下拉选项 */
export function listRoleOptions(): Promise<RoleOption[]> {
  return http.get<RoleOption[]>('/api/admin/roles/options')
}
