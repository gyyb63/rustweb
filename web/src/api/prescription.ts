import { http } from '@/utils/request'

/** 处方明细（金额由后端计算） */
export interface PrescriptionItemRow {
  id: number
  prescription_id: number
  material_id: number
  material_name: string
  dosage: string
  unit: string
  unit_price: string
  amount: string
  usage_text: string | null
  create_time: string
  update_time: string
}

/** 处方主表（列表与详情共用） */
export interface PrescriptionItem {
  id: number
  prescription_code: string
  patient_name: string
  patient_phone: string | null
  doctor_name: string | null
  pharmacist_name: string | null
  /** 0=待调剂, 1=调剂中, 2=已完成, 3=已取消 */
  status: number
  status_text: string
  total_amount: string
  item_count: number
  prescribed_at: string
  completed_at: string | null
  remarks: string | null
  create_time: string
  update_time: string
  items: PrescriptionItemRow[]
}

export interface PrescriptionQueryParams {
  page?: number
  page_size?: number
  keyword?: string
  status?: number
}

export interface PrescriptionPageResponse {
  list: PrescriptionItem[]
  total: number
  page: number
  page_size: number
}

export interface PrescriptionItemRequest {
  material_id: number
  dosage: number | string
  unit?: string
  unit_price: number | string
  usage_text?: string
}

export interface CreatePrescriptionRequest {
  patient_name: string
  patient_phone?: string
  doctor_name?: string
  pharmacist_name?: string
  prescribed_at?: string
  remarks?: string
  items: PrescriptionItemRequest[]
}

export interface UpdatePrescriptionRequest {
  patient_name?: string
  patient_phone?: string
  doctor_name?: string
  pharmacist_name?: string
  prescribed_at?: string
  remarks?: string
  items?: PrescriptionItemRequest[]
}

export interface UpdatePrescriptionStatusRequest {
  /** 0=待调剂, 1=调剂中, 2=已完成, 3=已取消 */
  status: number
  /** 0 -> 1 时可同时分配药师 */
  pharmacist_name?: string
}

/** 获取处方分页列表 */
export function listPrescriptions(
  params: PrescriptionQueryParams = {},
): Promise<PrescriptionPageResponse> {
  return http.get<PrescriptionPageResponse>('/api/herb/prescription', { params })
}

/** 获取处方详情（含明细） */
export function getPrescription(id: number): Promise<PrescriptionItem> {
  return http.get<PrescriptionItem>(`/api/herb/prescription/${id}`)
}

/** 新建处方 */
export function createPrescription(data: CreatePrescriptionRequest): Promise<PrescriptionItem> {
  return http.post<PrescriptionItem>('/api/herb/prescription', data)
}

/** 更新处方 */
export function updatePrescription(
  id: number,
  data: UpdatePrescriptionRequest,
): Promise<PrescriptionItem> {
  return http.put<PrescriptionItem>(`/api/herb/prescription/${id}`, data)
}

/** 删除处方 */
export function deletePrescription(id: number): Promise<void> {
  return http.delete<void>(`/api/herb/prescription/${id}`)
}

/** 更新调剂状态（含药师分配 / 完成 / 取消） */
export function updatePrescriptionStatus(
  id: number,
  data: UpdatePrescriptionStatusRequest,
): Promise<PrescriptionItem> {
  return http.post<PrescriptionItem>(`/api/herb/prescription/${id}/status`, data)
}
