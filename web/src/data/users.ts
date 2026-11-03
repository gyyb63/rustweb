import type { SelectOption, TagTone, UserRole, UserRow, UserStatus } from '@/types'

/** 每页条数 */
export const PAGE_SIZE = 8

export const USER_ROWS: UserRow[] = [
  { name: '赵慧敏', account: 'zhaohuimin', phone: '138****6621', role: '系统管理员', store: '总部', status: '启用', lastLogin: '2026-10-12 08:30' },
  { name: '刘建华', account: 'liujh', phone: '136****7788', role: '库存管理员', store: '总部仓库', status: '启用', lastLogin: '2026-10-12 07:45' },
  { name: '张桂芳', account: 'zhanggf', phone: '139****2130', role: '调剂药师', store: '东城门店', status: '启用', lastLogin: '2026-10-12 09:05' },
  { name: '李海涛', account: 'lihaitao', phone: '137****8890', role: '调剂药师', store: '西城门店', status: '启用', lastLogin: '2026-10-11 18:20' },
  { name: '王海燕', account: 'wanghy', phone: '135****4412', role: '普通用户', store: '东城门店', status: '启用', lastLogin: '2026-10-10 14:00' },
  { name: '周国强', account: 'zhougq', phone: '150****5567', role: '库存管理员', store: '总部仓库', status: '启用', lastLogin: '2026-10-09 16:33' },
  { name: '陈美玲', account: 'chenml', phone: '188****3021', role: '普通用户', store: '南城门店', status: '停用', lastLogin: '2026-09-28 10:12' },
  { name: '孙晓雯', account: 'sunxw', phone: '186****9903', role: '调剂药师', store: '南城门店', status: '停用', lastLogin: '2026-09-15 09:50' },
]

export const ROLE_TONE: Record<UserRole, TagTone> = {
  系统管理员: 'emerald',
  库存管理员: 'teal',
  调剂药师: 'sky',
  普通用户: 'slate',
}

export const USER_STATUS_TONE: Record<UserStatus, TagTone> = {
  启用: 'emerald',
  停用: 'slate',
}

export const ROLE_OPTIONS: SelectOption[] = [
  { value: 'all', label: '全部角色' },
  { value: '系统管理员', label: '系统管理员' },
  { value: '库存管理员', label: '库存管理员' },
  { value: '调剂药师', label: '调剂药师' },
  { value: '普通用户', label: '普通用户' },
]

export const USER_STATUS_OPTIONS: SelectOption[] = [
  { value: 'all', label: '全部状态' },
  { value: '启用', label: '启用' },
  { value: '停用', label: '停用' },
]