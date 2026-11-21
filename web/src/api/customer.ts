import { http } from '@/utils/request'

export interface CustomerItem {
  id: number
  customer_code: string
  customer_name: string
  contact_person: string | null
  phone: string | null
  address: string | null
  level: number
  credit_limit: string
  status: number
  create_time: string
  update_time: string
}

export interface CustomerQueryParams {
  page?: number
  page_size?: number
  keyword?: string
  status?: number
}

export interface CustomerPageResponse {
  list: CustomerItem[]
  total: number
  page: number
  page_size: number
}

export interface CustomerOption {
  id: number
  customer_code: string
  customer_name: string
}

export interface CreateCustomerRequest {
  customer_code: string
  customer_name: string
  contact_person?: string
  phone?: string
  address?: string
  level?: number
  credit_limit?: number
  status?: number
}

export interface UpdateCustomerRequest {
  customer_name?: string
  contact_person?: string
  phone?: string
  address?: string
  level?: number
  credit_limit?: number
  status?: number
}

/** 获取客户列表（分页） */
export function listCustomers(params: CustomerQueryParams = {}): Promise<CustomerPageResponse> {
  return http.get<CustomerPageResponse>('/api/herb/customer', { params })
}

/** 获取客户详情 */
export function getCustomer(id: number): Promise<CustomerItem> {
  return http.get<CustomerItem>(`/api/herb/customer/${id}`)
}

/** 创建客户 */
export function createCustomer(data: CreateCustomerRequest): Promise<CustomerItem> {
  return http.post<CustomerItem>('/api/herb/customer', data)
}

/** 更新客户 */
export function updateCustomer(id: number, data: UpdateCustomerRequest): Promise<CustomerItem> {
  return http.put<CustomerItem>(`/api/herb/customer/${id}`, data)
}

/** 删除客户 */
export function deleteCustomer(id: number): Promise<void> {
  return http.delete<void>(`/api/herb/customer/${id}`)
}

/** 获取客户选项（用于下拉） */
export function listCustomerOptions(): Promise<CustomerOption[]> {
  return http.get<CustomerOption[]>('/api/herb/customer/options')
}
