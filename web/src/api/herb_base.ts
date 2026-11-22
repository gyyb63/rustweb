import { http } from '@/utils/request'

export interface HerbBaseItem {
  id: number
  material_code: string
  /** 药材名称（后端回填） */
  material_name: string | null
  latin_name: string | null
  source_part: string | null
  xing: string | null
  wei: string | null
  meridian: string | null
  efficacy: string | null
  indication: string | null
  usage_dosage: string | null
  contraindication: string | null
  image_url: string | null
  create_time: string
  update_time: string
}

export interface HerbBaseQueryParams {
  page?: number
  page_size?: number
  keyword?: string
}

export interface HerbBasePageResponse {
  list: HerbBaseItem[]
  total: number
  page: number
  page_size: number
}

export interface HerbBaseOption {
  id: number
  material_code: string
}

export interface CreateHerbBaseRequest {
  material_code: string
  latin_name?: string
  source_part?: string
  xing?: string
  wei?: string
  meridian?: string
  efficacy?: string
  indication?: string
  usage_dosage?: string
  contraindication?: string
  image_url?: string
}

export interface UpdateHerbBaseRequest {
  latin_name?: string
  source_part?: string
  xing?: string
  wei?: string
  meridian?: string
  efficacy?: string
  indication?: string
  usage_dosage?: string
  contraindication?: string
  image_url?: string
}

/** 获取药材基本信息列表（分页） */
export function listHerbBases(params: HerbBaseQueryParams = {}): Promise<HerbBasePageResponse> {
  return http.get<HerbBasePageResponse>('/api/herb/herb_base', { params })
}

/** 获取药材基本信息详情 */
export function getHerbBase(id: number): Promise<HerbBaseItem> {
  return http.get<HerbBaseItem>(`/api/herb/herb_base/${id}`)
}

/** 创建药材基本信息 */
export function createHerbBase(data: CreateHerbBaseRequest): Promise<HerbBaseItem> {
  return http.post<HerbBaseItem>('/api/herb/herb_base', data)
}

/** 更新药材基本信息 */
export function updateHerbBase(id: number, data: UpdateHerbBaseRequest): Promise<HerbBaseItem> {
  return http.put<HerbBaseItem>(`/api/herb/herb_base/${id}`, data)
}

/** 删除药材基本信息 */
export function deleteHerbBase(id: number): Promise<void> {
  return http.delete<void>(`/api/herb/herb_base/${id}`)
}

/** 获取药材基本信息选项（用于下拉） */
export function listHerbBaseOptions(): Promise<HerbBaseOption[]> {
  return http.get<HerbBaseOption[]>('/api/herb/herb_base/options')
}
