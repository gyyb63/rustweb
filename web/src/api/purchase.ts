import { request } from '@/utils/request'

export interface PurchaseItemRow {
  id: number
  order_id: number
  material_id: number
  quantity: string
  unit: string
  unit_price: string
  total_price: string
  batch_no: string | null
  production_date: string | null
  expiry_date: string | null
  create_time: string
  update_time: string
}

export interface PurchaseOrderItem {
  id: number
  order_code: string
  supplier_id: number
  purchase_date: string
  total_amount: string
  status: number
  handler: string | null
  remarks: string | null
  create_time: string
  update_time: string
  items: PurchaseItemRow[]
}

export interface PurchaseOrderQueryParams {
  page?: number
  page_size?: number
  keyword?: string
  supplier_id?: number
  status?: number
}

export interface PurchaseOrderPageResponse {
  list: PurchaseOrderItem[]
  total: number
  page: number
  page_size: number
}

export interface PurchaseOrderOption {
  id: number
  order_code: string
  supplier_id: number
}

export interface CreatePurchaseItemRequest {
  material_id: number
  quantity: number | string
  unit: string
  unit_price: number | string
  batch_no?: string
  production_date?: string
  expiry_date?: string
}

export interface CreatePurchaseOrderRequest {
  supplier_id: number
  purchase_date: string
  status?: number
  handler?: string
  remarks?: string
  items: CreatePurchaseItemRequest[]
}

export interface UpdatePurchaseOrderRequest {
  supplier_id?: number
  purchase_date?: string
  status?: number
  handler?: string
  remarks?: string
}

/** 获取采购订单列表（分页） */
export function listPurchaseOrders(params: PurchaseOrderQueryParams = {}) {
  return request.get<PurchaseOrderPageResponse>('/api/herb/purchase', { params })
}

/** 获取采购订单详情（含明细） */
export function getPurchaseOrder(id: number) {
  return request.get<PurchaseOrderItem>(`/api/herb/purchase/${id}`)
}

/** 创建采购订单（含明细） */
export function createPurchaseOrder(data: CreatePurchaseOrderRequest) {
  return request.post<PurchaseOrderItem>('/api/herb/purchase', data)
}

/** 更新采购订单 */
export function updatePurchaseOrder(
  id: number,
  data: UpdatePurchaseOrderRequest,
) {
  return request.put<PurchaseOrderItem>(`/api/herb/purchase/${id}`, data)
}

/** 删除采购订单（级联删除明细） */
export function deletePurchaseOrder(id: number) {
  return request.delete(`/api/herb/purchase/${id}`)
}

/** 获取采购订单选项（用于下拉） */
export function listPurchaseOrderOptions(): Promise<PurchaseOrderOption[]> {
  return request.get<PurchaseOrderOption[]>('/api/herb/purchase/options') as unknown as Promise<PurchaseOrderOption[]>
}
