import { http } from '@/utils/request'

/** 批次溯源列表项（库存批次 + herb_batch 扩展信息） */
export interface TraceabilityItem {
  /** 库存记录 ID，作为详情 / 更新路径参数 */
  id: number
  material_id: number
  material_name: string
  batch_no: string
  origin_id: number | null
  origin_name: string | null
  supplier_id: number | null
  supplier_name: string | null
  /** 0=在库, 1=已出库, 2=已封存, 3=已售罄 */
  batch_status: number
  /** 0=待检, 1=合格, 2=不合格 */
  qc_status: number
  quantity: string
  available_quantity: string
  unit: string
  unit_price: string
  in_date: string | null
  expiry_date: string | null
  location: string | null
  remarks: string | null
  update_time: string
}

export interface TraceQualityRecord {
  id: number
  inspection_code: string
  inspection_item: string
  result: string | null
  qualified: number
  inspector: string | null
  inspection_date: string | null
  certificate_no: string | null
}

export interface TracePurchaseRecord {
  item_id: number
  order_code: string
  supplier_name: string | null
  purchase_date: string
  quantity: string
  unit: string
  unit_price: string
  total_price: string
  status: number
}

export interface TraceSaleRecord {
  item_id: number
  order_code: string
  customer_name: string | null
  sale_date: string
  quantity: string
  unit: string
  unit_price: string
  total_price: string
  status: number
}

/** 批次溯源详情：基础信息 + 三类历史记录 */
export interface TraceabilityDetail extends TraceabilityItem {
  quality_records: TraceQualityRecord[]
  purchase_records: TracePurchaseRecord[]
  sale_records: TraceSaleRecord[]
}

export interface TraceabilityQueryParams {
  page?: number
  page_size?: number
  keyword?: string
  material_id?: number
  origin_id?: number
  /** 0=在库, 1=已出库, 2=已封存, 3=已售罄 */
  status?: number
}

export interface TraceabilityPageResponse {
  list: TraceabilityItem[]
  total: number
  page: number
  page_size: number
}

export interface UpdateTraceabilityRequest {
  /** 显式传 null 表示清空为未登记 */
  origin_id?: number | null
  supplier_id?: number | null
  batch_status?: number
  remarks?: string
}

/** 获取批次溯源分页列表 */
export function listTraceability(
  params: TraceabilityQueryParams = {},
): Promise<TraceabilityPageResponse> {
  return http.get<TraceabilityPageResponse>('/api/herb/traceability', { params })
}

/** 获取批次溯源详情 */
export function getTraceability(id: number): Promise<TraceabilityDetail> {
  return http.get<TraceabilityDetail>(`/api/herb/traceability/${id}`)
}

/** 补录 / 更新批次溯源信息 */
export function updateTraceability(
  id: number,
  data: UpdateTraceabilityRequest,
): Promise<TraceabilityItem> {
  return http.put<TraceabilityItem>(`/api/herb/traceability/${id}`, data)
}
