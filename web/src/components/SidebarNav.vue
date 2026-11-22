<script setup lang="ts">
import { computed } from 'vue'
import { NAV_ITEMS } from '@/constants/nav'

const props = withDefaults(
  defineProps<{
    /** 当前激活的路由 name */
    activeId: string
    /** 当前用户是否为系统管理员 */
    isAdmin: boolean
    /** 是否折叠为仅图标（移动端抽屉固定为 false） */
    collapsed?: boolean
  }>(),
  { collapsed: false },
)

/** 管理员专属菜单只对 admin 展示 */
const visibleItems = computed(() =>
  props.isAdmin ? NAV_ITEMS : NAV_ITEMS.filter((item) => !item.adminOnly),
)

const emit = defineEmits<{
  navigate: [id: string]
}>()
</script>

<template>
  <nav class="sidebar-nav" :class="{ 'sidebar-nav--collapsed': props.collapsed }">
    <p v-if="!props.collapsed" class="sidebar-nav__title">功能导航</p>
    <el-menu
      :default-active="activeId"
      :collapse="props.collapsed"
      class="sidebar-nav__menu"
      @select="(index: string) => emit('navigate', index)"
    >
      <el-menu-item v-for="item in visibleItems" :key="item.id" :index="item.id">
        <component :is="item.icon" class="sidebar-nav__icon" :size="18" :stroke-width="2" />
        <!-- title 槽：展开时作菜单文字，折叠时由 Element Plus 显示为悬浮提示 -->
        <template #title><span>{{ item.label }}</span></template>
      </el-menu-item>
    </el-menu>
  </nav>
</template>

<style scoped>
.sidebar-nav {
  flex: 1;
  overflow-x: hidden;
  overflow-y: auto;
  padding: 16px 12px;
}

.sidebar-nav__title {
  margin: 0 0 8px;
  padding: 0 12px;
  font-size: 11px;
  font-weight: 500;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--bc-text-muted);
}

.sidebar-nav__menu {
  border-right: none;
  background: transparent;
}

.sidebar-nav__icon {
  width: 18px;
  height: 18px;
  margin-right: 12px;
}

.sidebar-nav :deep(.el-menu-item) {
  height: 42px;
  margin-bottom: 4px;
  padding: 0 12px !important;
  border-radius: 8px;
  font-size: 14px;
  line-height: 42px;
}

.sidebar-nav :deep(.el-menu-item:hover) {
  color: var(--bc-text);
}

.sidebar-nav :deep(.el-menu-item.is-active) {
  background-color: rgba(16, 185, 129, 0.1);
  font-weight: 500;
}

/* ---------- 折叠态：只显示图标并居中 ---------- */
.sidebar-nav--collapsed {
  padding: 16px 0;
}

.sidebar-nav--collapsed .sidebar-nav__icon {
  margin-right: 0;
}

.sidebar-nav--collapsed :deep(.el-menu--collapse) {
  width: 100%;
}

.sidebar-nav--collapsed :deep(.el-menu-item),
.sidebar-nav--collapsed :deep(.el-menu-tooltip__trigger) {
  justify-content: center;
  padding: 0 !important;
}
</style>
