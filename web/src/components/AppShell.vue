<script setup lang="ts">
import { computed, ref, watch, onMounted, onUnmounted } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { Bell, Moon, PanelLeftClose, PanelLeftOpen, Power, Sun } from '@lucide/vue'
import { ElDropdown, ElDropdownItem, ElDropdownMenu } from 'element-plus'
import BrandLogo from '@/components/BrandLogo.vue'
import SidebarNav from '@/components/SidebarNav.vue'
import { getMe, logout } from '@/api/auth'
import { clearTokens, getAccessToken, getClaims, getRefreshToken } from '@/utils/token'
import { useTheme } from '@/composables/useTheme'
import { useSidebar } from '@/composables/useSidebar'

const route = useRoute()
const router = useRouter()
const { theme, syncTheme, toggleTheme } = useTheme()
const { collapsed: sidebarCollapsed, syncSidebar, toggleSidebar } = useSidebar()

/** 是否已登录（用于决定是否渲染导航菜单） */
const hasToken = ref(Boolean(getAccessToken()))

/** 移动端侧边抽屉是否展开 */
const drawerVisible = ref(false)

/** 是否为移动端视口（侧栏改为抽屉展示），与 CSS 断点保持一致 */
const isMobile = ref(false)
const MOBILE_QUERY = '(max-width: 1023px)'
let mobileQuery: MediaQueryList | null = null

/** 菜单是否处于展开状态：桌面看侧栏宽度，移动端看抽屉 */
const sidebarOpen = computed(() =>
  isMobile.value ? drawerVisible.value : !sidebarCollapsed.value,
)

/** 收缩按钮的提示文案 */
const sidebarToggleLabel = computed(() => {
  if (isMobile.value) return drawerVisible.value ? '关闭菜单' : '打开菜单'
  return sidebarCollapsed.value ? '展开侧边栏' : '收起侧边栏'
})

/** 视口跨过断点：回到桌面时关闭抽屉，避免状态残留 */
function handleViewportChange(event: MediaQueryListEvent) {
  isMobile.value = event.matches
  if (!event.matches) drawerVisible.value = false
}

const activeId = computed(() => String(route.name ?? 'dashboard'))

/** 当前登录用户 */
const user = ref<{ username: string; roles: string[]; permissions: string[] } | null>(null)
/** 已加载过的 access token，用于判断登录/刷新后是否需要重新拉取用户信息 */
let loadedToken: string | null = null

/** 系统管理员才展示用户管理菜单（口径与后端 PermissionPolicy("admin") 一致） */
const isAdmin = computed(() => {
  const current = user.value
  return !!current && (current.roles.includes('admin') || current.permissions.includes('*'))
})

/** 从 JWT 载荷同步展示用户名与角色，避免等待接口期间显示“未登录” */
function applyClaims() {
  const claims = getClaims()
  user.value = claims
    ? { username: claims.username, roles: claims.roles, permissions: claims.permissions }
    : null
}

/**
 * 加载当前用户
 *
 * AppShell 常驻不随路由重建，登录成功后只发生路由跳转，
 * 因此必须在路由变化时重新检查令牌，否则用户名会一直停留在“未登录”。
 */
async function loadUser() {
  const token = getAccessToken()
  hasToken.value = Boolean(token)
  if (!token) {
    user.value = null
    loadedToken = null
    return
  }
  if (!user.value || loadedToken !== token) applyClaims()
  if (loadedToken === token) return
  loadedToken = token
  try {
    const profile = await getMe()
    user.value = {
      username: profile.username,
      roles: profile.roles,
      // /auth/me 不返回权限编码，从当前 JWT 载荷补齐（用于菜单门禁）
      permissions: getClaims()?.permissions ?? [],
    }
  } catch {
    // 接口不可用时退回 JWT 载荷；令牌失效时 applyClaims 会得到 null
    applyClaims()
  }
}

function handleNavigate(id: string) {
  if (id !== route.name) {
    void router.push({ name: id })
  }
  drawerVisible.value = false
}

/** 菜单统一入口：桌面端切换侧栏宽度，移动端切换抽屉开合 */
function handleSidebarToggle() {
  if (isMobile.value) drawerVisible.value = !drawerVisible.value
  else toggleSidebar()
}

async function handleLogout() {
  // access 与 refresh 都加入服务端黑名单，避免刷新令牌泄露后继续换发
  const tokens = [getAccessToken(), getRefreshToken()].filter(
    (token): token is string => Boolean(token),
  )
  await Promise.allSettled(tokens.map((token) => logout({ token })))
  clearTokens()
  user.value = null
  hasToken.value = false
  drawerVisible.value = false
  void router.push('/login')
}

watch(
  () => route.fullPath,
  () => {
    drawerVisible.value = false
    loadUser()
  },
)

onMounted(() => {
  syncTheme()
  syncSidebar()
  loadUser()
  mobileQuery = window.matchMedia(MOBILE_QUERY)
  isMobile.value = mobileQuery.matches
  mobileQuery.addEventListener('change', handleViewportChange)
})

onUnmounted(() => {
  mobileQuery?.removeEventListener('change', handleViewportChange)
})
</script>

<template>
  <div class="app-shell">
    <!-- 桌面端固定侧边栏（未登录时不显示导航） -->
    <aside
      v-if="hasToken"
      class="app-shell__sidebar"
      :class="{ 'app-shell__sidebar--collapsed': sidebarCollapsed }"
    >
      <BrandLogo />
      <SidebarNav
        :active-id="activeId"
        :is-admin="isAdmin"
        :collapsed="sidebarCollapsed"
        @navigate="handleNavigate"
      />
      <p class="app-shell__copyright">© 2026 本草云</p>
    </aside>

    <!-- 移动端抽屉导航（未登录时不显示） -->
    <el-drawer
      v-if="hasToken"
      v-model="drawerVisible"
      direction="ltr"
      size="256px"
      :with-header="false"
      class="app-shell__drawer"
    >
      <div class="app-shell__drawer-body">
        <BrandLogo>
          <button
            type="button"
            class="app-shell__icon-btn app-shell__drawer-close"
            :aria-label="sidebarToggleLabel"
            :title="sidebarToggleLabel"
            @click="handleSidebarToggle"
          >
            <PanelLeftClose :size="19" />
          </button>
        </BrandLogo>
        <SidebarNav
          :active-id="activeId"
          :is-admin="isAdmin"
          :collapsed="false"
          @navigate="handleNavigate"
        />
        <p class="app-shell__copyright">© 2026 本草云</p>
      </div>
    </el-drawer>

    <div class="app-shell__body">
      <!-- 顶部导航条（未登录时不显示） -->
      <header v-if="hasToken" class="app-shell__header">
        <div class="app-shell__header-left">
          <button
            type="button"
            class="app-shell__icon-btn app-shell__collapse-btn"
            :aria-label="sidebarToggleLabel"
            :title="sidebarToggleLabel"
            @click="handleSidebarToggle"
          >
            <PanelLeftClose v-if="sidebarOpen" :size="19" />
            <PanelLeftOpen v-else :size="19" />
          </button>
        </div>

        <div class="app-shell__header-right">
          <el-badge is-dot class="app-shell__notice">
            <button type="button" class="app-shell__icon-btn" aria-label="通知">
              <Bell :size="19" />
            </button>
          </el-badge>

          <button
            type="button"
            class="app-shell__icon-btn"
            :class="{ 'app-shell__icon-btn--active': theme === 'dark' }"
            aria-label="切换主题"
            @click="toggleTheme"
          >
            <Sun :size="18" v-if="theme === 'dark'" />
            <Moon :size="18" v-else />
          </button>

          <el-dropdown>
            <template #default>
              <div class="app-shell__account">
                <span class="app-shell__avatar">
                  {{ user?.username.slice(0, 1) ?? '管' }}
                </span>
                <div class="app-shell__account-text">
                  <p class="app-shell__account-name">{{ user?.username ?? '未登录' }}</p>
                  <p class="app-shell__account-role">{{ user?.roles?.[0] ?? '-' }}</p>
                </div>
                <Power :size="18" class="app-shell__dropdown-arrow" />
              </div>
            </template>
            <template #dropdown>
              <el-dropdown-menu>
                <el-dropdown-item icon="log-out" @click="handleLogout">退出登录</el-dropdown-item>
              </el-dropdown-menu>
            </template>
          </el-dropdown>
        </div>
      </header>

      <!-- 主内容区 -->
      <main class="app-shell__main">
        <span class="app-shell__glow app-shell__glow--a" aria-hidden="true" />
        <span class="app-shell__glow app-shell__glow--b" aria-hidden="true" />

        <div class="app-shell__container">
          <RouterView v-slot="{ Component }">
            <Transition name="fade" mode="out-in">
              <component :is="Component" />
            </Transition>
          </RouterView>
        </div>
      </main>
    </div>
  </div>
</template>

<style scoped>
.app-shell {
  display: flex;
  min-height: 100vh;
  background-color: var(--bc-page);
  color: var(--bc-text);
}

/* ---------- 侧边栏 ---------- */
.app-shell__sidebar {
  position: sticky;
  top: 0;
  z-index: 30;
  display: flex;
  flex-shrink: 0;
  flex-direction: column;
  width: 256px;
  height: 100vh;
  border-right: 1px solid var(--bc-border);
  background-color: var(--bc-surface);
  transition: width 0.3s ease;
}

.app-shell__sidebar--collapsed {
  width: 64px;
}

.app-shell__sidebar--collapsed :deep(.brand) {
  justify-content: center;
  padding: 0 12px;
}

.app-shell__sidebar--collapsed :deep(.brand__text),
.app-shell__sidebar--collapsed .app-shell__copyright {
  display: none;
}

.app-shell__drawer-body {
  display: flex;
  flex-direction: column;
  height: 100%;
  background-color: var(--bc-surface);
}

.app-shell__copyright {
  margin: 0;
  padding: 16px 20px;
  border-top: 1px solid var(--bc-border);
  font-size: 11px;
  color: var(--bc-text-muted);
}

/* ---------- 主体 ---------- */
.app-shell__body {
  display: flex;
  flex: 1;
  flex-direction: column;
  min-width: 0;
}

.app-shell__header {
  position: sticky;
  top: 0;
  z-index: 20;
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: 64px;
  padding: 0 16px;
  border-bottom: 1px solid var(--bc-border);
  background-color: rgba(2, 6, 23, 0.6);
  backdrop-filter: blur(8px);
  transition: background-color 0.3s ease, border-color 0.3s ease;
}

[data-theme="light"] .app-shell__header {
  background-color: rgba(255, 255, 255, 0.7);
  border-bottom-color: #e2e8f0;
}

.app-shell__header-left {
  display: flex;
  align-items: center;
  min-width: 0;
  gap: 12px;
}

.app-shell__header-right {
  display: flex;
  align-items: center;
  gap: 16px;
}

.app-shell__icon-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 36px;
  height: 36px;
  border: 0;
  border-radius: 8px;
  background: transparent;
  color: #cbd5e1;
  cursor: pointer;
  transition: background-color 0.2s, color 0.2s;
}

.app-shell__icon-btn:hover {
  background-color: var(--bc-surface-hover);
  color: var(--bc-text);
}

.app-shell__icon-btn--active {
  background-color: var(--bc-brand-soft);
  color: var(--bc-brand);
}

.app-shell__drawer-close {
  margin-left: auto;
}

.app-shell__notice :deep(.el-badge__content.is-fixed.is-dot) {
  top: 6px;
  right: 8px;
  background-color: #f43f5e;
  box-shadow: 0 0 0 2px #020617;
}

[data-theme="light"] .app-shell__notice :deep(.el-badge__content.is-fixed.is-dot) {
  box-shadow: 0 0 0 2px #ffffff;
}

.app-shell__account {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 4px 8px 4px 4px;
  border-radius: 8px;
  cursor: pointer;
}

.app-shell__account:hover {
  background-color: var(--bc-surface-hover);
}

.app-shell__dropdown-arrow {
  margin-left: 4px;
  font-size: 14px;
  color: var(--bc-text-muted);
}

.app-shell__avatar {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 36px;
  height: 36px;
  border-radius: 50%;
  background: var(--bc-brand-gradient);
  font-size: 14px;
  font-weight: 600;
  color: #ffffff;
}

.app-shell__account-text {
  display: none;
  line-height: 1.3;
}

.app-shell__account-name {
  margin: 0;
  font-size: 14px;
  font-weight: 500;
}

.app-shell__account-role {
  margin: 0;
  font-size: 11px;
  color: var(--bc-text-muted);
}

/* ---------- 内容区 ---------- */
.app-shell__main {
  position: relative;
  flex: 1;
  overflow: hidden;
}

.app-shell__glow {
  position: absolute;
  border-radius: 50%;
  filter: blur(80px);
  pointer-events: none;
}

.app-shell__glow--a {
  top: -96px;
  right: -96px;
  width: 320px;
  height: 320px;
  background: rgba(16, 185, 129, 0.1);
}

.app-shell__glow--b {
  top: 160px;
  left: -64px;
  width: 288px;
  height: 288px;
  background: rgba(20, 184, 166, 0.05);
}

.app-shell__container {
  position: relative;
  width: 100%;
  max-width: 1280px;
  margin: 0 auto;
  padding: 24px 16px;
}

/* ---------- 响应式 ---------- */
@media (max-width: 1023px) {
  .app-shell__sidebar {
    display: none;
  }
}

@media (min-width: 640px) {
  .app-shell__header {
    padding: 0 24px;
  }

  .app-shell__account-text {
    display: block;
  }

  .app-shell__container {
    padding: 24px;
  }
}

@media (min-width: 1024px) {
  .app-shell__container {
    padding: 32px;
  }
}
</style>

<style>
/* el-drawer 默认有内边距，抽屉内布局需要撑满 */
.app-shell__drawer .el-drawer__body {
  padding: 0;
  overflow: hidden;
}
</style>