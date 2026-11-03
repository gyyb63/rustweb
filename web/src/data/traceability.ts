import type { BatchRow, BatchStatus, QcResult, SelectOption, TagTone } from '@/types'

/** 每页条数 */
export const PAGE_SIZE = 8

export const BATCH_ROWS: BatchRow[] = [
  { batch: 'PC-2026-1008-01', herb: '黄芪', origin: '甘肃陇西', supplier: '陇西中药材合作社', inDate: '2026-10-08', qc: '合格', status: '在库' },
  { batch: 'PC-2026-1005-03', herb: '枸杞子', origin: '宁夏中宁', supplier: '中宁杞源商贸', inDate: '2026-10-05', qc: '合格', status: '在库' },
  { batch: 'PC-2026-0926-02', herb: '当归', origin: '甘肃岷县', supplier: '岷县药材公司', inDate: '2026-09-26', qc: '待检', status: '在库' },
  { batch: 'PC-2026-0919-01', herb: '白术', origin: '浙江磐安', supplier: '磐安药材市场', inDate: '2026-09-19', qc: '合格', status: '已出库' },
  { batch: 'PC-2026-0912-04', herb: '川贝母', origin: '四川阿坝', supplier: '阿坝高原药源', inDate: '2026-09-12', qc: '合格', status: '已出库' },
  { batch: 'PC-2026-0903-02', herb: '金银花', origin: '山东平邑', supplier: '平邑金银花合作社', inDate: '2026-09-03', qc: '不合格', status: '已封存' },
  { batch: 'PC-2026-0830-01', herb: '党参', origin: '山西长治', supplier: '长治参源药业', inDate: '2026-08-30', qc: '合格', status: '已售罄' },
  { batch: 'PC-2026-0821-03', herb: '丹参', origin: '山东临沂', supplier: '临沂本草商贸', inDate: '2026-08-21', qc: '合格', status: '已出库' },
]

export const QC_TONE: Record<QcResult, TagTone> = {
  合格: 'emerald',
  待检: 'amber',
  不合格: 'rose',
}

export const BATCH_STATUS_TONE: Record<BatchStatus, TagTone> = {
  在库: 'emerald',
  已出库: 'sky',
  已封存: 'rose',
  已售罄: 'slate',
}

export const ORIGIN_OPTIONS: SelectOption[] = [
  { value: 'all', label: '全部产地' },
  { value: '甘肃', label: '甘肃' },
  { value: '宁夏', label: '宁夏' },
  { value: '浙江', label: '浙江' },
  { value: '四川', label: '四川' },
  { value: '山东', label: '山东' },
  { value: '山西', label: '山西' },
]

export const BATCH_STATUS_OPTIONS: SelectOption[] = [
  { value: 'all', label: '全部状态' },
  { value: '在库', label: '在库' },
  { value: '已出库', label: '已出库' },
  { value: '已封存', label: '已封存' },
  { value: '已售罄', label: '已售罄' },
]