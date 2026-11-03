import { request } from '@/utils/request'

export interface CategoryOption {
  id: number
  category_code: string
  category_name: string
  parent_id: number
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
  origins: Array<{ id: number; material_code: string; material_name: string; category_id: number }>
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
export function listMaterials(params: MaterialQueryParams = {}) {
  return request.get<MaterialPageResponse>('/api/herb/material', { params })
}

/** 获取品种详情 */
export function getMaterial(id: number) {
  return request.get<MaterialItem>(`/api/herb/material/${id}`)
}

/** 创建品种 */
export function createMaterial(data: {
  material_code: string
  material_name: string
  category_id?: number
  description?: string
  status?: number
}) {
  return request.post<MaterialItem>('/api/herb/material', data)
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
) {
  return request.put<MaterialItem>(`/api/herb/material/${id}`, data)
}

/** 删除品种 */
export function deleteMaterial(id: number) {
  return request.delete(`/api/herb/material/${id}`)
}

/** 获取分类选项（用于筛选下拉） */
export function listCategoryOptions(): Promise<CategoryOption[]> {
  return request.get<CategoryOption[]>('/api/herb/category/options') as unknown as Promise<CategoryOption[]>
}
