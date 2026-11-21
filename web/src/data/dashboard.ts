import { Activity, Boxes, ClipboardList, Leaf, ShoppingCart } from '@lucide/vue'
import type { LucideIcon } from '@lucide/vue'

export type StatIconTone = 'emerald' | 'amber' | 'teal' | 'slate'
export type StatTrendTone = 'emerald' | 'teal' | 'amber' | 'slate'

export interface StatCard {
  key: string
  label: string
  value: string
  unit: string
  icon: LucideIcon
  iconTone: StatIconTone
  trendIcon: LucideIcon
  trendText: string
  trendTone: StatTrendTone
}

/** 工作台统计口径：数量来自各业务列表接口的分页总数 */
export interface DashboardCounts {
  /** 药材品种数 */
  materials: number | null
  /** 库存批次数 */
  inventory: number | null
  /** 采购订单数 */
  purchase: number | null
  /** 销售订单数 */
  sale: number | null
}

/** 单个统计项的展示配置 */
const CARD_DEFS: Array<{
  key: keyof DashboardCounts
  label: string
  unit: string
  icon: LucideIcon
  iconTone: StatIconTone
  trendTone: StatTrendTone
}> = [
  {
    key: 'materials',
    label: '药材品种总数',
    unit: '种',
    icon: Leaf,
    iconTone: 'emerald',
    trendTone: 'emerald',
  },
  {
    key: 'inventory',
    label: '库存批次总数',
    unit: '批',
    icon: Boxes,
    iconTone: 'amber',
    trendTone: 'amber',
  },
  {
    key: 'purchase',
    label: '采购订单总数',
    unit: '单',
    icon: ClipboardList,
    iconTone: 'teal',
    trendTone: 'teal',
  },
  {
    key: 'sale',
    label: '销售订单总数',
    unit: '单',
    icon: ShoppingCart,
    iconTone: 'slate',
    trendTone: 'slate',
  },
]

/**
 * 根据实时统计结果生成卡片配置
 *
 * 接口失败时对应值为 null，展示为“—”，不伪造数字或环比趋势。
 */
export function buildStatCards(counts: DashboardCounts): StatCard[] {
  return CARD_DEFS.map((def) => ({
    key: def.key,
    label: def.label,
    value: counts[def.key] === null ? '—' : String(counts[def.key]),
    unit: counts[def.key] === null ? '' : def.unit,
    icon: def.icon,
    iconTone: def.iconTone,
    trendIcon: Activity,
    trendText: counts[def.key] === null ? '数据加载失败' : '当前累计',
    trendTone: def.trendTone,
  }))
}
