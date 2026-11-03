import { AlertTriangle, ArrowDownToLine, ArrowUpFromLine, Leaf, TrendingDown, TrendingUp } from '@lucide/vue'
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

/** 工作台统计卡片：数值与趋势均为示例数据 */
export const STAT_CARDS: StatCard[] = [
  {
    key: 'total',
    label: '药材总数量',
    value: '12,860',
    unit: '味',
    icon: Leaf,
    iconTone: 'emerald',
    trendIcon: TrendingUp,
    trendText: '较上月 +2.4%',
    trendTone: 'emerald',
  },
  {
    key: 'warning',
    label: '库存预警数量',
    value: '23',
    unit: '味',
    icon: AlertTriangle,
    iconTone: 'amber',
    trendIcon: AlertTriangle,
    trendText: '低于安全库存，需及时补货',
    trendTone: 'amber',
  },
  {
    key: 'inbound',
    label: '本月入库数量',
    value: '486',
    unit: '批',
    icon: ArrowDownToLine,
    iconTone: 'teal',
    trendIcon: TrendingUp,
    trendText: '较上月 +8.1%',
    trendTone: 'teal',
  },
  {
    key: 'outbound',
    label: '本月出库数量',
    value: '412',
    unit: '批',
    icon: ArrowUpFromLine,
    iconTone: 'slate',
    trendIcon: TrendingDown,
    trendText: '较上月 -3.2%',
    trendTone: 'slate',
  },
]