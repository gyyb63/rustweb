import { createApp } from 'vue'
import ElementPlus from 'element-plus'
import zhCn from 'element-plus/es/locale/lang/zh-cn'

import 'element-plus/dist/index.css'
import 'element-plus/theme-chalk/dark/css-vars.css'
import '@/styles/index.css'
import '@/styles/element-theme.css'

import App from './App.vue'
import router from './router'
import { useTheme } from './composables/useTheme'

// 首屏主题已由 index.html 的内联脚本写入 DOM，这里只同步响应式状态，避免闪烁
useTheme().syncTheme()

const app = createApp(App)

app.use(router)
app.use(ElementPlus, { locale: zhCn })
app.mount('#app')
