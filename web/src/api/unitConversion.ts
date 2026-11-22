import { http } from '@/utils/request'

/** 单位换算规则 */
export interface UnitConversionItem {
  id: number
  /** 0=全局规则；>0=药材 ID */
  material_id: number
  /** material_id=0 时显示“全局规则” */
  material_name: string
  from_unit: string
  to_unit: string
  /** 1 源单位 = factor 目标单位 */
  factor: string
  remarks: string | null
  create_time: string
  update_time: string
}

export interface UnitConversionQueryParams {
  page?: number
  page_size?: number
  keyword?: string
  /** 0=只看全局规则 */
  material_id?: number
}

export interface UnitConversionPageResponse {
  list: UnitConversionItem[]
  total: number
  page: number
  page_size: number
}

export interface CreateUnitConversionRequest {
  /** 0=全局规则 */
  material_id?: number
  from_unit: string
  to_unit: string
  factor: number | string
  remarks?: string
}

export interface UpdateUnitConversionRequest {
  material_id?: number
  from_unit?: string
  to_unit?: string
  factor?: number | string
  remarks?: string
}

/** 获取换算规则分页列表 */
export function listUnitConversions(
  params: UnitConversionQueryParams = {},
): Promise<UnitConversionPageResponse> {
  return http.get<UnitConversionPageResponse>('/api/herb/unit-conversion', { params })
}

/** 获取换算规则详情 */
export function getUnitConversion(id: number): Promise<UnitConversionItem> {
  return http.get<UnitConversionItem>(`/api/herb/unit-conversion/${id}`)
}

/** 新建换算规则 */
export function createUnitConversion(
  data: CreateUnitConversionRequest,
): Promise<UnitConversionItem> {
  return http.post<UnitConversionItem>('/api/herb/unit-conversion', data)
}

/** 更新换算规则 */
export function updateUnitConversion(
  id: number,
  data: UpdateUnitConversionRequest,
): Promise<UnitConversionItem> {
  return http.put<UnitConversionItem>(`/api/herb/unit-conversion/${id}`, data)
}

/** 删除换算规则 */
export function deleteUnitConversion(id: number): Promise<void> {
  return http.delete<void>(`/api/herb/unit-conversion/${id}`)
}
