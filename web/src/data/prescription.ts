import type { PrescriptionRow, PrescriptionStatus, SelectOption, TagTone } from '@/types'

/** 每页条数 */
export const PAGE_SIZE = 8

export const PRESCRIPTION_ROWS: PrescriptionRow[] = [
  { id: 'CF20261012001', patient: '王建国', herbs: 12, amount: 186.5, doctor: '李明远', pharmacist: '待分配', status: '待调剂', createdAt: '2026-10-12 09:20' },
  { id: 'CF20261012002', patient: '刘秀英', herbs: 9, amount: 132.0, doctor: '李明远', pharmacist: '张桂芳', status: '调剂中', createdAt: '2026-10-12 09:45' },
  { id: 'CF20261011018', patient: '陈志强', herbs: 14, amount: 224.8, doctor: '赵慧敏', pharmacist: '张桂芳', status: '已完成', createdAt: '2026-10-11 15:02' },
  { id: 'CF20261011012', patient: '周晓琳', herbs: 7, amount: 98.6, doctor: '赵慧敏', pharmacist: '李海涛', status: '已完成', createdAt: '2026-10-11 11:30' },
  { id: 'CF20261011005', patient: '吴天成', herbs: 10, amount: 154.2, doctor: '李明远', pharmacist: '李海涛', status: '已取消', createdAt: '2026-10-11 09:10' },
  { id: 'CF20261010021', patient: '孙丽娟', herbs: 11, amount: 168.0, doctor: '王海燕', pharmacist: '张桂芳', status: '已完成', createdAt: '2026-10-10 16:40' },
  { id: 'CF20261010009', patient: '郑浩', herbs: 8, amount: 120.4, doctor: '王海燕', pharmacist: '待分配', status: '待调剂', createdAt: '2026-10-10 10:05' },
  { id: 'CF20261009016', patient: '黄春梅', herbs: 13, amount: 205.7, doctor: '赵慧敏', pharmacist: '李海涛', status: '调剂中', createdAt: '2026-10-09 14:22' },
]

export const PRESCRIPTION_STATUS_TONE: Record<PrescriptionStatus, TagTone> = {
  待调剂: 'amber',
  调剂中: 'teal',
  已完成: 'emerald',
  已取消: 'slate',
}

export const PRESCRIPTION_STATUS_OPTIONS: SelectOption[] = [
  { value: 'all', label: '全部状态' },
  { value: '待调剂', label: '待调剂' },
  { value: '调剂中', label: '调剂中' },
  { value: '已完成', label: '已完成' },
  { value: '已取消', label: '已取消' },
]

export const TIME_RANGE_OPTIONS: SelectOption[] = [
  { value: 'all', label: '全部时间' },
  { value: 'today', label: '今天' },
  { value: 'week', label: '近 7 天' },
  { value: 'month', label: '本月' },
]