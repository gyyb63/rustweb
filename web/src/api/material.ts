import { http } from '@/utils/request'

export interface CategoryOption {
  id: number
  category_code: string
  category_name: string
  parent_id: number
}

/** 后端返回的产地选项（注意字段名是 origin_code / origin_name） */
export interface OriginOption {
  id: number
  origin_code: string
  origin_name: string
}

export interface MaterialItem {
  id: number
  material_code: string
  material_name: string
  category_id: number
  description: string | null
  status: number
  create_time: string
  update_time: string
  origins: OriginOption[]
}

/** 后端 /material/options 返回项 */
export interface MaterialOption {
  id: number
  material_code: string
  material_name: string
  category_id: number
}

export interface MaterialQueryParams {
  page?: number
  page_size?: number
  category_id?: number
  status?: number
  keyword?: string
}

export interface MaterialPageResponse {
  list: MaterialItem[]
  total: number
  page: number
  page_size: number
}

/** 获取药材品种列表（分页） */
export function listMaterials(params: MaterialQueryParams = {}): Promise<MaterialPageResponse> {
  return http.get<MaterialPageResponse>('/api/herb/material', { params })
}

/** 获取品种详情 */
export function getMaterial(id: number): Promise<MaterialItem> {
  return http.get<MaterialItem>(`/api/herb/material/${id}`)
}

/** 创建品种 */
export function createMaterial(data: {
  material_code: string
  material_name: string
  category_id?: number
  description?: string
  status?: number
}): Promise<MaterialItem> {
  return http.post<MaterialItem>('/api/herb/material', data)
}

/** 更新品种 */
export function updateMaterial(
  id: number,
  data: {
    material_name?: string
    category_id?: number
    description?: string
    status?: number
  },
): Promise<MaterialItem> {
  return http.put<MaterialItem>(`/api/herb/material/${id}`, data)
}

/** 删除品种 */
export function deleteMaterial(id: number): Promise<void> {
  return http.delete<void>(`/api/herb/material/${id}`)
}

/** 获取分类选项（用于筛选下拉） */
export function listCategoryOptions(): Promise<CategoryOption[]> {
  return http.get<CategoryOption[]>('/api/herb/category/options')
}

/** 获取药材选项（用于菜品/处方/溯源等表单下拉） */
export function listMaterialOptions(): Promise<MaterialOption[]> {
  return http.get<MaterialOption[]>('/api/herb/material/options')
}
