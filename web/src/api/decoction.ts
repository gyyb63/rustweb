import { http } from '@/utils/request'

/** 熬药明细快照（创建时从药方复制） */
export interface DecoctionItemRow {
  id: number
  decoction_id: number
  material_id: number
  material_name: string
  dosage_per_portion: string
  total_dosage: string
  unit: string
  usage_text: string | null
  sort_no: number
  create_time: string
  update_time: string
}

/** 扣库明细（确认熬药后逐批次写入） */
export interface DecoctionDeduction {
  id: number
  decoction_id: number
  decoction_item_id: number
  material_id: number
  material_name: string
  inventory_id: number
  batch_no: string
  /** 扣除数量（库存单位） */
  quantity: string
  unit: string
  create_time: string
}

/** 熬药记录主表（列表与详情共用） */
export interface DecoctionItem {
  id: number
  decoction_code: string
  formula_id: number
  /** 药方名称快照 */
  formula_name: string
  /** 熬药份数 */
  portions: number
  operator: string | null
  decoction_times: number
  water_amount: string | null
  yield_amount: string | null
  package_count: number
  /** 0=待确认, 1=已确认, 2=已取消 */
  status: number
  status_text: string
  confirm_time: string | null
  remarks: string | null
  create_time: string
  update_time: string
  items: DecoctionItemRow[]
  deductions: DecoctionDeduction[]
}

export interface DecoctionQueryParams {
  page?: number
  page_size?: number
  keyword?: string
  status?: number
  formula_id?: number
}

export interface DecoctionPageResponse {
  list: DecoctionItem[]
  total: number
  page: number
  page_size: number
}

export interface CreateDecoctionRequest {
  /** 必选：药方 ID */
  formula_id: number
  /** 正整数，默认 1 */
  portions?: number
  operator?: string
  decoction_times?: number
  water_amount?: number | string
  yield_amount?: number | string
  package_count?: number
  remarks?: string
}

export interface UpdateDecoctionRequest {
  portions?: number
  operator?: string
  decoction_times?: number
  water_amount?: number | string
  yield_amount?: number | string
  package_count?: number
  remarks?: string
}

/** 获取熬药记录分页列表 */
export function listDecoctions(params: DecoctionQueryParams = {}): Promise<DecoctionPageResponse> {
  return http.get<DecoctionPageResponse>('/api/herb/decoction', { params })
}

/** 获取熬药详情（含明细快照与扣库批次） */
export function getDecoction(id: number): Promise<DecoctionItem> {
  return http.get<DecoctionItem>(`/api/herb/decoction/${id}`)
}

/** 创建熬药记录（选药方 + 份数，此时不扣库存） */
export function createDecoction(data: CreateDecoctionRequest): Promise<DecoctionItem> {
  return http.post<DecoctionItem>('/api/herb/decoction', data)
}

/** 更新待确认的熬药记录 */
export function updateDecoction(
  id: number,
  data: UpdateDecoctionRequest,
): Promise<DecoctionItem> {
  return http.put<DecoctionItem>(`/api/herb/decoction/${id}`, data)
}

/** 删除熬药记录（已确认的只读） */
export function deleteDecoction(id: number): Promise<void> {
  return http.delete<void>(`/api/herb/decoction/${id}`)
}

/** 确认熬药：按批次扣减库存，重复确认返回 400 */
export function confirmDecoction(id: number): Promise<DecoctionItem> {
  return http.post<DecoctionItem>(`/api/herb/decoction/${id}/confirm`)
}

/** 取消待确认的熬药记录 */
export function cancelDecoction(id: number): Promise<DecoctionItem> {
  return http.post<DecoctionItem>(`/api/herb/decoction/${id}/cancel`)
}
