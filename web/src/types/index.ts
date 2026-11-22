/** 状态标签的语义色调，对应 StatusTag 的六种配色 */
export type TagTone = 'emerald' | 'teal' | 'amber' | 'rose' | 'sky' | 'slate'

/** 通用下拉选项 */
export interface SelectOption {
  value: string
  label: string
}
