import { createRouter, createWebHistory } from 'vue-router'
import type { RouteRecordRaw } from 'vue-router'

declare module 'vue-router' {
  interface RouteMeta {
    /** 面包屑与浏览器标题使用的名称 */
    title: string
    /** 侧边菜单名称，缺省时回退到 title */
    nav?: string
    /** 是否需要登录才能访问 */
    requiresAuth?: boolean
  }
}

const routes: RouteRecordRaw[] = [
  {
    path: '/login',
    name: 'login',
    component: () => import('@/views/LoginView.vue'),
    meta: { title: '登录' },
  },
  {
    path: '/',
    redirect: '/dashboard',
  },
  {
    path: '/dashboard',
    name: 'dashboard',
    component: () => import('@/views/DashboardView.vue'),
    meta: { title: '工作台', nav: '首页工作台', requiresAuth: true },
  },
  {
    path: '/inventory',
    name: 'inventory',
    component: () => import('@/views/InventoryView.vue'),
    meta: { title: '药材库存管理', requiresAuth: true },
  },
  {
    path: '/supplier',
    name: 'supplier',
    component: () => import('@/views/SupplierView.vue'),
    meta: { title: '供应商管理', requiresAuth: true },
  },
  {
    path: '/customer',
    name: 'customer',
    component: () => import('@/views/CustomerView.vue'),
    meta: { title: '客户管理', requiresAuth: true },
  },
  {
    path: '/purchase',
    name: 'purchase',
    component: () => import('@/views/PurchaseView.vue'),
    meta: { title: '采购订单管理', requiresAuth: true },
  },
  {
    path: '/sale',
    name: 'sale',
    component: () => import('@/views/SaleView.vue'),
    meta: { title: '销售订单管理', requiresAuth: true },
  },
  {
    path: '/quality',
    name: 'quality',
    component: () => import('@/views/QualityView.vue'),
    meta: { title: '质量检验管理', requiresAuth: true },
  },
  {
    path: '/herb-base',
    name: 'herbBase',
    component: () => import('@/views/HerbBaseView.vue'),
    meta: { title: '药材基本信息', requiresAuth: true },
  },
  {
    path: '/prescription',
    name: 'prescription',
    component: () => import('@/views/PrescriptionView.vue'),
    meta: { title: '处方调剂管理', requiresAuth: true },
  },
  {
    path: '/traceability',
    name: 'traceability',
    component: () => import('@/views/TraceabilityView.vue'),
    meta: { title: '批次溯源', requiresAuth: true },
  },
  {
    path: '/users',
    name: 'users',
    component: () => import('@/views/UsersView.vue'),
    meta: { title: '用户管理', requiresAuth: true },
  },
  {
    path: '/:pathMatch(.*)*',
    redirect: '/login',
  },
]

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes,
  scrollBehavior: () => ({ top: 0 }),
})

router.beforeEach((to, _from, next) => {
  const token = localStorage.getItem('access_token')

  if (to.meta.requiresAuth && !token) {
    return next({ path: '/login', query: { redirect: to.fullPath } })
  }

  if (to.path === '/login' && token) {
    return next('/')
  }

  next()
})

router.afterEach((to) => {
  const title = to.meta.title
  document.title = title ? `${title} · 本草云管理后台` : '本草云 · 管理后台'
})

export default router
