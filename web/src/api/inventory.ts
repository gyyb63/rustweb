import { http } from '@/utils/request'

export interface InventoryItem {
  id: number
  material_id: number
  /** 药材名称（后端回填） */
  material_name: string | null
  batch_no: string
  quantity: string
  available_quantity: string
  unit: string
  unit_price: string
  in_date: string | null
  expiry_date: string | null
  location: string | null
  status: number
  create_time: string
  update_time: string
}

export interface InventoryQueryParams {
  page?: number
  page_size?: number
  material_id?: number
  batch_no?: string
  status?: number
}

export interface InventoryPageResponse {
  list: InventoryItem[]
  total: number
  page: number
  page_size: number
}

export interface InventoryOption {
  id: number
  material_id: number
  batch_no: string
}

export interface CreateInventoryRequest {
  material_id: number
  batch_no: string
  quantity: number | string
  available_quantity?: number | string
  unit: string
  unit_price?: number | string
  in_date?: string
  expiry_date?: string
  location?: string
  status?: number
}

export interface UpdateInventoryRequest {
  material_id?: number
  batch_no?: string
  quantity?: number | string
  available_quantity?: number | string
  unit?: string
  unit_price?: number | string
  in_date?: string
  expiry_date?: string
  location?: string
  status?: number
}

/** 获取库存列表（分页） */
export function listInventory(params: InventoryQueryParams = {}): Promise<InventoryPageResponse> {
  return http.get<InventoryPageResponse>('/api/herb/inventory', { params })
}

/** 获取库存详情 */
export function getInventory(id: number): Promise<InventoryItem> {
  return http.get<InventoryItem>(`/api/herb/inventory/${id}`)
}

/** 创建库存记录 */
export function createInventory(data: CreateInventoryRequest): Promise<InventoryItem> {
  return http.post<InventoryItem>('/api/herb/inventory', data)
}

/** 更新库存记录 */
export function updateInventory(id: number, data: UpdateInventoryRequest): Promise<InventoryItem> {
  return http.put<InventoryItem>(`/api/herb/inventory/${id}`, data)
}

/** 删除库存记录 */
export function deleteInventory(id: number): Promise<void> {
  return http.delete<void>(`/api/herb/inventory/${id}`)
}

/** 获取库存选项（用于下拉） */
export function listInventoryOptions(): Promise<InventoryOption[]> {
  return http.get<InventoryOption[]>('/api/herb/inventory/options')
}
