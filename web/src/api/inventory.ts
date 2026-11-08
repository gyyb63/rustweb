import { request } from '@/utils/request'

export interface InventoryItem {
  id: number
  material_id: number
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
export function listInventory(params: InventoryQueryParams = {}) {
  return request.get<InventoryPageResponse>('/api/herb/inventory', { params })
}

/** 获取库存详情 */
export function getInventory(id: number) {
  return request.get<InventoryItem>(`/api/herb/inventory/${id}`)
}

/** 创建库存记录 */
export function createInventory(data: CreateInventoryRequest) {
  return request.post<InventoryItem>('/api/herb/inventory', data)
}

/** 更新库存记录 */
export function updateInventory(
  id: number,
  data: UpdateInventoryRequest,
) {
  return request.put<InventoryItem>(`/api/herb/inventory/${id}`, data)
}

/** 删除库存记录 */
export function deleteInventory(id: number) {
  return request.delete(`/api/herb/inventory/${id}`)
}

/** 获取库存选项（用于下拉） */
export function listInventoryOptions(): Promise<InventoryOption[]> {
  return request.get<InventoryOption[]>('/api/herb/inventory/options') as unknown as Promise<InventoryOption[]>
}
