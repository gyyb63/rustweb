import { http } from '@/utils/request'

export interface SupplierItem {
  id: number
  supplier_code: string
  supplier_name: string
  contact_person: string | null
  phone: string | null
  address: string | null
  qualification: string | null
  level: number
  credit_score: number
  status: number
  create_time: string
  update_time: string
}

export interface SupplierQueryParams {
  page?: number
  page_size?: number
  keyword?: string
  status?: number
}

export interface SupplierPageResponse {
  list: SupplierItem[]
  total: number
  page: number
  page_size: number
}

export interface SupplierOption {
  id: number
  supplier_code: string
  supplier_name: string
}

export interface CreateSupplierRequest {
  supplier_code: string
  supplier_name: string
  contact_person?: string
  phone?: string
  address?: string
  qualification?: string
  level?: number
  credit_score?: number
  status?: number
}

export interface UpdateSupplierRequest {
  supplier_name?: string
  contact_person?: string
  phone?: string
  address?: string
  qualification?: string
  level?: number
  credit_score?: number
  status?: number
}

/** 获取供应商列表（分页） */
export function listSuppliers(params: SupplierQueryParams = {}): Promise<SupplierPageResponse> {
  return http.get<SupplierPageResponse>('/api/herb/supplier', { params })
}

/** 获取供应商详情 */
export function getSupplier(id: number): Promise<SupplierItem> {
  return http.get<SupplierItem>(`/api/herb/supplier/${id}`)
}

/** 创建供应商 */
export function createSupplier(data: CreateSupplierRequest): Promise<SupplierItem> {
  return http.post<SupplierItem>('/api/herb/supplier', data)
}

/** 更新供应商 */
export function updateSupplier(id: number, data: UpdateSupplierRequest): Promise<SupplierItem> {
  return http.put<SupplierItem>(`/api/herb/supplier/${id}`, data)
}

/** 删除供应商 */
export function deleteSupplier(id: number): Promise<void> {
  return http.delete<void>(`/api/herb/supplier/${id}`)
}

/** 获取供应商选项（用于下拉） */
export function listSupplierOptions(): Promise<SupplierOption[]> {
  return http.get<SupplierOption[]>('/api/herb/supplier/options')
}
