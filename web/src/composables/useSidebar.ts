import { ref } from 'vue'

/** 侧边栏折叠状态（全局唯一，避免入口与布局组件各持一份） */
const collapsed = ref(false)

/** localStorage 键名 */
const STORAGE_KEY = 'sidebarCollapsed'

/**
 * 侧边栏折叠管理
 *
 * 与 useTheme 保持同一风格：应用启动后同步本地存储状态，
 * 用户切换时写回 localStorage，刷新页面后保留上次选择。
 */
export function useSidebar() {
  /** 应用折叠状态并持久化 */
  function applyCollapsed(value: boolean): void {
    collapsed.value = value
    localStorage.setItem(STORAGE_KEY, value ? '1' : '0')
  }

  /** 从 localStorage 同步状态 */
  function syncSidebar(): void {
    collapsed.value = localStorage.getItem(STORAGE_KEY) === '1'
  }

  /** 切换折叠状态 */
  function toggleSidebar(): void {
    applyCollapsed(!collapsed.value)
  }

  return { collapsed, syncSidebar, toggleSidebar }
}
