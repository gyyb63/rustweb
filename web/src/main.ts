import { createApp } from 'vue'
import ElementPlus from 'element-plus'
import zhCn from 'element-plus/es/locale/lang/zh-cn'

import 'element-plus/dist/index.css'
import 'element-plus/theme-chalk/dark/css-vars.css'
import '@/styles/index.css'
import '@/styles/element-theme.css'

import App from './App.vue'
import router from './router'

/** 初始化主题：优先使用本地保存的选择，其次跟随系统偏好 */
function initTheme() {
  const saved = localStorage.getItem('theme') as 'light' | 'dark' | null
  const systemDark = window.matchMedia('(prefers-color-scheme: dark)').matches
  const theme = saved ?? (systemDark ? 'dark' : 'light')

  const html = document.documentElement
  html.setAttribute('data-theme', theme)
  if (theme === 'dark') {
    html.classList.add('dark')
  } else {
    html.classList.remove('dark')
  }
}

initTheme()

const app = createApp(App)

app.use(router)
app.use(ElementPlus, { locale: zhCn })
app.mount('#app')
