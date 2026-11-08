import { request } from '@/utils/request'

export interface QualityInspectionItem {
  id: number
  inspection_code: string
  material_id: number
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
export function listQualityInspections(params: QualityInspectionQueryParams = {}) {
  return request.get<QualityInspectionPageResponse>('/api/herb/quality', { params })
}

/** 获取质量检验详情 */
export function getQualityInspection(id: number) {
  return request.get<QualityInspectionItem>(`/api/herb/quality/${id}`)
}

/** 创建质量检验记录 */
export function createQualityInspection(data: CreateQualityInspectionRequest) {
  return request.post<QualityInspectionItem>('/api/herb/quality', data)
}

/** 更新质量检验记录 */
export function updateQualityInspection(
  id: number,
  data: UpdateQualityInspectionRequest,
) {
  return request.put<QualityInspectionItem>(`/api/herb/quality/${id}`, data)
}

/** 删除质量检验记录 */
export function deleteQualityInspection(id: number) {
  return request.delete(`/api/herb/quality/${id}`)
}

/** 获取质量检验选项（用于下拉） */
export function listQualityInspectionOptions(): Promise<QualityInspectionOption[]> {
  return request.get<QualityInspectionOption[]>('/api/herb/quality/options') as unknown as Promise<QualityInspectionOption[]>
}
