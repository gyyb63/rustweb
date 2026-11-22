import { http } from '@/utils/request'

export interface QualityInspectionItem {
  id: number
  inspection_code: string
  material_id: number
  /** 药材名称（后端回填） */
  material_name: string | null
  batch_no: string
  inspection_item: string
  result: string | null
  qualified: number
  inspector: string | null
  inspection_date: string | null
  certificate_no: string | null
  create_time: string
  update_time: string
}

export interface QualityInspectionQueryParams {
  page?: number
  page_size?: number
  material_id?: number
  batch_no?: string
  qualified?: number
}

export interface QualityInspectionPageResponse {
  list: QualityInspectionItem[]
  total: number
  page: number
  page_size: number
}

export interface QualityInspectionOption {
  id: number
  inspection_code: string
  material_id: number
}

export interface CreateQualityInspectionRequest {
  inspection_code: string
  material_id: number
  batch_no: string
  inspection_item: string
  result?: string
  qualified?: number
  inspector?: string
  inspection_date?: string
  certificate_no?: string
}

export interface UpdateQualityInspectionRequest {
  batch_no?: string
  inspection_item?: string
  result?: string
  qualified?: number
  inspector?: string
  inspection_date?: string
  certificate_no?: string
}

/** 获取质量检验列表（分页） */
export function listQualityInspections(
  params: QualityInspectionQueryParams = {},
): Promise<QualityInspectionPageResponse> {
  return http.get<QualityInspectionPageResponse>('/api/herb/quality', { params })
}

/** 获取质量检验详情 */
export function getQualityInspection(id: number): Promise<QualityInspectionItem> {
  return http.get<QualityInspectionItem>(`/api/herb/quality/${id}`)
}

/** 创建质量检验记录 */
export function createQualityInspection(
  data: CreateQualityInspectionRequest,
): Promise<QualityInspectionItem> {
  return http.post<QualityInspectionItem>('/api/herb/quality', data)
}

/** 更新质量检验记录 */
export function updateQualityInspection(
  id: number,
  data: UpdateQualityInspectionRequest,
): Promise<QualityInspectionItem> {
  return http.put<QualityInspectionItem>(`/api/herb/quality/${id}`, data)
}

/** 删除质量检验记录 */
export function deleteQualityInspection(id: number): Promise<void> {
  return http.delete<void>(`/api/herb/quality/${id}`)
}

/** 获取质量检验选项（用于下拉） */
export function listQualityInspectionOptions(): Promise<QualityInspectionOption[]> {
  return http.get<QualityInspectionOption[]>('/api/herb/quality/options')
}
