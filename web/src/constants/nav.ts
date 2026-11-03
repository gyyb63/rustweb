import { ClipboardList, GitBranch, LayoutDashboard, Package, Users } from '@lucide/vue'
import type { LucideIcon } from '@lucide/vue'

export interface NavItem {
  /** 与路由 name 对应 */
  id: string
  label: string
  icon: LucideIcon
}

export const NAV_ITEMS: NavItem[] = [
  { id: 'dashboard', label: '首页工作台', icon: LayoutDashboard },
  { id: 'inventory', label: '药材库存管理', icon: Package },
  { id: 'prescription', label: '处方调剂管理', icon: ClipboardList },
  { id: 'traceability', label: '批次溯源', icon: GitBranch },
  { id: 'users', label: '用户管理', icon: Users },
]