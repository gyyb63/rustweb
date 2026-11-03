/** 状态标签的语义色调，对应 StatusTag 的六种配色 */
export type TagTone = 'emerald' | 'teal' | 'amber' | 'rose' | 'sky' | 'slate'

export interface SelectOption {
  value: string
  label: string
}

/* ---------- 药材库存 ---------- */

export type StockStatus = '正常' | '预警' | '缺货'

export interface InventoryRow {
  id: string
  name: string
  category: string
  spec: string
  stock: number
  unit: string
  safety: number
  status: StockStatus
  lastIn: string
}

/* ---------- 处方调剂 ---------- */

export type PrescriptionStatus = '待调剂' | '调剂中' | '已完成' | '已取消'

export interface PrescriptionRow {
  id: string
  patient: string
  herbs: number
  amount: number
  doctor: string
  pharmacist: string
  status: PrescriptionStatus
  createdAt: string
}

/* ---------- 批次溯源 ---------- */

export type QcResult = '合格' | '待检' | '不合格'
export type BatchStatus = '在库' | '已出库' | '已封存' | '已售罄'

export interface BatchRow {
  batch: string
  herb: string
  origin: string
  supplier: string
  inDate: string
  qc: QcResult
  status: BatchStatus
}

/* ---------- 用户 ---------- */

export type UserRole = '系统管理员' | '库存管理员' | '调剂药师' | '普通用户'
export type UserStatus = '启用' | '停用'

export interface UserRow {
  name: string
  account: string
  phone: string
  role: UserRole
  store: string
  status: UserStatus
  lastLogin: string
}