import { http } from '@/utils/request'

/** 后端 /origin/options 返回项 */
export interface OriginOption {
  id: number
  origin_code: string
  origin_name: string
}

/** 获取产地选项（用于溯源筛选与补录） */
export function listOriginOptions(): Promise<OriginOption[]> {
  return http.get<OriginOption[]>('/api/herb/origin/options')
}
