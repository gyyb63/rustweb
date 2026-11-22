import { http } from '@/utils/request'

export interface PurchaseItemRow {
  id: number
  order_id: number
  material_id: number
  /** 药材名称（后端回填） */
  material_name: string | null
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
  /** 供应商名称（后端回填） */
  supplier_name: string | null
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
export function listPurchaseOrders(
  params: PurchaseOrderQueryParams = {},
): Promise<PurchaseOrderPageResponse> {
  return http.get<PurchaseOrderPageResponse>('/api/herb/purchase', { params })
}

/** 获取采购订单详情（含明细） */
export function getPurchaseOrder(id: number): Promise<PurchaseOrderItem> {
  return http.get<PurchaseOrderItem>(`/api/herb/purchase/${id}`)
}

/** 创建采购订单（含明细） */
export function createPurchaseOrder(data: CreatePurchaseOrderRequest): Promise<PurchaseOrderItem> {
  return http.post<PurchaseOrderItem>('/api/herb/purchase', data)
}

/** 更新采购订单 */
export function updatePurchaseOrder(
  id: number,
  data: UpdatePurchaseOrderRequest,
): Promise<PurchaseOrderItem> {
  return http.put<PurchaseOrderItem>(`/api/herb/purchase/${id}`, data)
}

/** 删除采购订单（级联删除明细） */
export function deletePurchaseOrder(id: number): Promise<void> {
  return http.delete<void>(`/api/herb/purchase/${id}`)
}

/** 获取采购订单选项（用于下拉） */
export function listPurchaseOrderOptions(): Promise<PurchaseOrderOption[]> {
  return http.get<PurchaseOrderOption[]>('/api/herb/purchase/options')
}
