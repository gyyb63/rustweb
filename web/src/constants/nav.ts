import { ClipboardList, GitBranch, LayoutDashboard, Package, Users, Building, ShoppingCart, DollarSign, ShieldCheck, Flame, UserCog, NotebookPen, CookingPot, ArrowLeftRight, MessageCircle } from '@lucide/vue'
import type { LucideIcon } from '@lucide/vue'

export interface NavItem {
  /** 与路由 name 对应 */
  id: string
  label: string
  icon: LucideIcon
  /** 仅系统管理员可见 */
  adminOnly?: boolean
}

export const NAV_ITEMS: NavItem[] = [
  { id: 'dashboard', label: '首页工作台', icon: LayoutDashboard },
  { id: 'inventory', label: '药材库存管理', icon: Package },
  { id: 'supplier', label: '供应商管理', icon: Building },
  { id: 'customer', label: '客户管理', icon: Users },
  { id: 'purchase', label: '采购订单管理', icon: ShoppingCart },
  { id: 'sale', label: '销售订单管理', icon: DollarSign },
  { id: 'quality', label: '质量检验管理', icon: ShieldCheck },
  { id: 'herbBase', label: '药材基本信息', icon: Flame },
  { id: 'prescription', label: '处方调剂管理', icon: ClipboardList },
  { id: 'traceability', label: '批次溯源', icon: GitBranch },
  { id: 'formula', label: '药方管理', icon: NotebookPen },
  { id: 'decoction', label: '熬药记录', icon: CookingPot },
  { id: 'unitConversion', label: '单位换算', icon: ArrowLeftRight },
  { id: 'chat', label: '团队聊天室', icon: MessageCircle },
  { id: 'users', label: '用户管理', icon: UserCog, adminOnly: true },
]