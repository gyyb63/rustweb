import { http } from '@/utils/request'

/** 药方明细（每份剂量，不含单价） */
export interface FormulaItemRow {
  id: number
  formula_id: number
  material_id: number
  material_name: string
  dosage: string
  unit: string
  usage_text: string | null
  sort_no: number
  create_time: string
  update_time: string
}

/** 药方主表（列表与详情共用） */
export interface FormulaItem {
  id: number
  formula_code: string
  formula_name: string
  alias: string | null
  efficacy: string | null
  usage_dosage: string | null
  contraindication: string | null
  remarks: string | null
  /** 0=启用, 1=停用 */
  status: number
  status_text: string
  item_count: number
  create_time: string
  update_time: string
  items: FormulaItemRow[]
}

/** 药方下拉选项（仅启用） */
export interface FormulaOption {
  id: number
  formula_code: string
  formula_name: string
  item_count: number
}

export interface FormulaQueryParams {
  page?: number
  page_size?: number
  keyword?: string
  status?: number
}

export interface FormulaPageResponse {
  list: FormulaItem[]
  total: number
  page: number
  page_size: number
}

export interface FormulaItemRequest {
  material_id: number
  /** 每份剂量 */
  dosage: number | string
  /** 默认 g，需存在换算规则 */
  unit?: string
  usage_text?: string
  sort_no?: number
}

export interface CreateFormulaRequest {
  formula_name: string
  alias?: string
  efficacy?: string
  usage_dosage?: string
  contraindication?: string
  remarks?: string
  status?: number
  items: FormulaItemRequest[]
}

export interface UpdateFormulaRequest {
  formula_name?: string
  alias?: string
  efficacy?: string
  usage_dosage?: string
  contraindication?: string
  remarks?: string
  status?: number
  items?: FormulaItemRequest[]
}

/** 获取药方分页列表 */
export function listFormulas(params: FormulaQueryParams = {}): Promise<FormulaPageResponse> {
  return http.get<FormulaPageResponse>('/api/herb/formula', { params })
}

/** 获取药方详情（含明细） */
export function getFormula(id: number): Promise<FormulaItem> {
  return http.get<FormulaItem>(`/api/herb/formula/${id}`)
}

/** 获取启用药方的下拉选项（熬药创建页使用） */
export function listFormulaOptions(): Promise<FormulaOption[]> {
  return http.get<FormulaOption[]>('/api/herb/formula/options')
}

/** 新建药方 */
export function createFormula(data: CreateFormulaRequest): Promise<FormulaItem> {
  return http.post<FormulaItem>('/api/herb/formula', data)
}

/** 更新药方 */
export function updateFormula(id: number, data: UpdateFormulaRequest): Promise<FormulaItem> {
  return http.put<FormulaItem>(`/api/herb/formula/${id}`, data)
}

/** 删除药方（已被熬药记录引用时后端会拒绝） */
export function deleteFormula(id: number): Promise<void> {
  return http.delete<void>(`/api/herb/formula/${id}`)
}
