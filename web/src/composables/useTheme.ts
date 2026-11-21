import { ref } from 'vue'

/** 主题类型 */
export type Theme = 'light' | 'dark'

/** 全局唯一的主题状态，避免入口与布局组件各持一份 */
const theme = ref<Theme>('light')

/**
 * 主题管理
 *
 * index.html 里的内联脚本会在首屏前把 data-theme 写好，
 * 这里负责在应用启动后同步状态，以及响应用户切换。
 */
export function useTheme() {
  /** 应用主题到 DOM 并持久化 */
  function applyTheme(value: Theme): void {
    theme.value = value
    localStorage.setItem('theme', value)
    const html = document.documentElement
    html.setAttribute('data-theme', value)
    html.classList.toggle('dark', value === 'dark')
  }

  /** 从 DOM / localStorage 同步状态（不重复写 DOM） */
  function syncTheme(): void {
    const saved = localStorage.getItem('theme') as Theme | null
    const domValue = document.documentElement.getAttribute('data-theme') as Theme | null
    theme.value = saved ?? domValue ?? 'light'
  }

  /** 切换明暗主题 */
  function toggleTheme(): void {
    applyTheme(theme.value === 'light' ? 'dark' : 'light')
  }

  return { theme, syncTheme, toggleTheme }
}
