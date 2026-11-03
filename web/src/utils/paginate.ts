export interface Paginated<T> {
  /** 当前页数据 */
  rows: T[]
  /** 过滤后的总条数 */
  total: number
  /** 总页数，至少为 1 */
  pageCount: number
  /** 越界修正后的当前页码 */
  current: number
}

/**
 * 前端分页：把完整数据切分成当前页的一批。
 * page 超出范围时会被修正到 [1, pageCount]，避免出现空白页。
 */
export function paginate<T>(items: T[], page: number, pageSize: number): Paginated<T> {
  const total = items.length
  const pageCount = Math.max(1, Math.ceil(total / pageSize))
  const current = Math.min(Math.max(1, page), pageCount)
  const start = (current - 1) * pageSize

  return {
    rows: items.slice(start, start + pageSize),
    total,
    pageCount,
    current,
  }
}