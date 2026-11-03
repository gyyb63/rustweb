import type { InventoryRow, SelectOption, StockStatus, TagTone } from '@/types'

/** 每页条数 */
export const PAGE_SIZE = 8

export const INVENTORY_ROWS: InventoryRow[] = [
  { id: 'YP-0012', name: '黄芪', category: '根及根茎类', spec: '统片 500g/袋', stock: 128, unit: 'kg', safety: 50, status: '正常', lastIn: '2026-10-08' },
  { id: 'YP-0031', name: '当归', category: '根及根茎类', spec: '统片 500g/袋', stock: 18, unit: 'kg', safety: 40, status: '预警', lastIn: '2026-09-26' },
  { id: 'YP-0045', name: '党参', category: '根及根茎类', spec: '统片 500g/袋', stock: 0, unit: 'kg', safety: 30, status: '缺货', lastIn: '2026-08-30' },
  { id: 'YP-0062', name: '金银花', category: '花叶类', spec: '净制 250g/袋', stock: 76, unit: 'kg', safety: 25, status: '正常', lastIn: '2026-10-11' },
  { id: 'YP-0078', name: '枸杞子', category: '果实种子类', spec: '特级 500g/袋', stock: 210, unit: 'kg', safety: 60, status: '正常', lastIn: '2026-10-05' },
  { id: 'YP-0089', name: '白术', category: '根及根茎类', spec: '统片 500g/袋', stock: 34, unit: 'kg', safety: 45, status: '预警', lastIn: '2026-09-19' },
  { id: 'YP-0102', name: '茯苓', category: '菌类', spec: '块状 500g/袋', stock: 156, unit: 'kg', safety: 50, status: '正常', lastIn: '2026-10-02' },
  { id: 'YP-0123', name: '甘草', category: '根及根茎类', spec: '统片 500g/袋', stock: 92, unit: 'kg', safety: 40, status: '正常', lastIn: '2026-09-28' },
  { id: 'YP-0140', name: '川贝母', category: '根及根茎类', spec: '精选 100g/罐', stock: 6, unit: 'kg', safety: 15, status: '预警', lastIn: '2026-09-12' },
  { id: 'YP-0158', name: '丹参', category: '根及根茎类', spec: '统片 500g/袋', stock: 0, unit: 'kg', safety: 35, status: '缺货', lastIn: '2026-07-21' },
]

export const STOCK_STATUS_TONE: Record<StockStatus, TagTone> = {
  正常: 'emerald',
  预警: 'amber',
  缺货: 'rose',
}

export const CATEGORY_OPTIONS: SelectOption[] = [
  { value: 'all', label: '全部分类' },
  { value: '根及根茎类', label: '根及根茎类' },
  { value: '花叶类', label: '花叶类' },
  { value: '果实种子类', label: '果实种子类' },
  { value: '菌类', label: '菌类' },
]

export const STOCK_STATUS_OPTIONS: SelectOption[] = [
  { value: 'all', label: '全部状态' },
  { value: '正常', label: '正常' },
  { value: '预警', label: '预警' },
  { value: '缺货', label: '缺货' },
]