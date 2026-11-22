import { http } from '@/utils/request'

export interface SaleItemRow {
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
  create_time: string
  update_time: string
}

export interface SaleOrderItem {
  id: number
  order_code: string
  customer_id: number
  /** 客户名称（后端回填） */
  customer_name: string | null
  sale_date: string
  total_amount: string
  status: number
  handler: string | null
  remarks: string | null
  create_time: string
  update_time: string
  items: SaleItemRow[]
}

export interface SaleOrderQueryParams {
  page?: number
  page_size?: number
  keyword?: string
  customer_id?: number
  status?: number
}

export interface SaleOrderPageResponse {
  list: SaleOrderItem[]
  total: number
  page: number
  page_size: number
}

export interface SaleOrderOption {
  id: number
  order_code: string
  customer_id: number
}

export interface CreateSaleItemRequest {
  material_id: number
  quantity: number | string
  unit: string
  unit_price: number | string
  batch_no?: string
}

export interface CreateSaleOrderRequest {
  customer_id: number
  sale_date: string
  status?: number
  handler?: string
  remarks?: string
  items: CreateSaleItemRequest[]
}

export interface UpdateSaleOrderRequest {
  customer_id?: number
  sale_date?: string
  status?: number
  handler?: string
  remarks?: string
}

/** 获取销售订单列表（分页） */
export function listSaleOrders(params: SaleOrderQueryParams = {}): Promise<SaleOrderPageResponse> {
  return http.get<SaleOrderPageResponse>('/api/herb/sale', { params })
}

/** 获取销售订单详情（含明细） */
export function getSaleOrder(id: number): Promise<SaleOrderItem> {
  return http.get<SaleOrderItem>(`/api/herb/sale/${id}`)
}

/** 创建销售订单（含明细） */
export function createSaleOrder(data: CreateSaleOrderRequest): Promise<SaleOrderItem> {
  return http.post<SaleOrderItem>('/api/herb/sale', data)
}

/** 更新销售订单 */
export function updateSaleOrder(id: number, data: UpdateSaleOrderRequest): Promise<SaleOrderItem> {
  return http.put<SaleOrderItem>(`/api/herb/sale/${id}`, data)
}

/** 删除销售订单（级联删除明细） */
export function deleteSaleOrder(id: number): Promise<void> {
  return http.delete<void>(`/api/herb/sale/${id}`)
}

/** 获取销售订单选项（用于下拉） */
export function listSaleOrderOptions(): Promise<SaleOrderOption[]> {
  return http.get<SaleOrderOption[]>('/api/herb/sale/options')
}
