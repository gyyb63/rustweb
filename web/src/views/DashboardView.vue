<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { buildStatCards, type DashboardCounts, type StatCard, type StatIconTone, type StatTrendTone } from '@/data/dashboard'
import { listMaterials } from '@/api/material'
import { listInventory } from '@/api/inventory'
import { listPurchaseOrders } from '@/api/purchase'
import { listSaleOrders } from '@/api/sale'

const loading = ref(false)
const cards = ref<StatCard[]>(buildStatCards({
  materials: null,
  inventory: null,
  purchase: null,
  sale: null,
}))

/** 用各列表接口的分页总数汇总为工作台指标 */
async function loadStats() {
  loading.value = true
  const counts: DashboardCounts = {
    materials: null,
    inventory: null,
    purchase: null,
    sale: null,
  }
  const [materials, inventory, purchase, sale] = await Promise.allSettled([
    listMaterials({ page: 1, page_size: 1 }),
    listInventory({ page: 1, page_size: 1 }),
    listPurchaseOrders({ page: 1, page_size: 1 }),
    listSaleOrders({ page: 1, page_size: 1 }),
  ])
  if (materials.status === 'fulfilled') counts.materials = materials.value.total
  if (inventory.status === 'fulfilled') counts.inventory = inventory.value.total
  if (purchase.status === 'fulfilled') counts.purchase = purchase.value.total
  if (sale.status === 'fulfilled') counts.sale = sale.value.total
  cards.value = buildStatCards(counts)
  loading.value = false
}

onMounted(() => void loadStats())

const ICON_TONE_CLASS: Record<StatIconTone, string> = {
  emerald: 'stat-card__icon--emerald',
  amber: 'stat-card__icon--amber',
  teal: 'stat-card__icon--teal',
  slate: 'stat-card__icon--slate',
}

const TREND_TONE_CLASS: Record<StatTrendTone, string> = {
  emerald: 'stat-card__trend--emerald',
  amber: 'stat-card__trend--amber',
  teal: 'stat-card__trend--teal',
  slate: 'stat-card__trend--slate',
}
</script>

<template>
  <div>
    <header class="dashboard__header">
      <h1 class="dashboard__title">工作台</h1>
      <p class="dashboard__desc">
        欢迎回来，这里是基于业务数据的运营概览。
        <span v-if="loading" class="dashboard__loading">正在更新统计…</span>
      </p>
    </header>

    <section aria-label="关键指标" class="dashboard__grid">
      <article v-for="card in cards" :key="card.key" class="stat-card">
        <div class="stat-card__header">
          <span class="stat-card__icon" :class="ICON_TONE_CLASS[card.iconTone]">
            <component :is="card.icon" :size="20" :stroke-width="2.1" />
          </span>
          <span class="stat-card__trend" :class="TREND_TONE_CLASS[card.trendTone]">
            <component :is="card.trendIcon" :size="12" />
            <span>{{ card.trendText }}</span>
          </span>
        </div>

        <p class="stat-card__label">{{ card.label }}</p>
        <p class="stat-card__value">
          <span class="stat-card__number">{{ card.value }}</span>
          <span class="stat-card__unit">{{ card.unit }}</span>
        </p>
      </article>
    </section>
  </div>
</template>

<style scoped>
.dashboard__header {
  margin-bottom: 24px;
}

.dashboard__title {
  margin: 0;
  font-size: 20px;
  font-weight: 600;
  letter-spacing: -0.01em;
  color: var(--bc-text);
}

.dashboard__desc {
  margin: 6px 0 0;
  font-size: 14px;
  color: var(--bc-text-secondary);
}

.dashboard__loading {
  margin-left: 8px;
  color: var(--bc-brand);
}

.dashboard__grid {
  display: grid;
  grid-template-columns: repeat(1, minmax(0, 1fr));
  gap: 20px;
}

@media (min-width: 640px) {
  .dashboard__title {
    font-size: 24px;
  }

  .dashboard__grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

@media (min-width: 1280px) {
  .dashboard__grid {
    grid-template-columns: repeat(4, minmax(0, 1fr));
  }
}

/* ---------- 统计卡片 ---------- */
.stat-card {
  position: relative;
  overflow: hidden;
  padding: 20px;
  border: 1px solid var(--bc-border);
  border-radius: var(--bc-radius);
  background: var(--bc-surface);
  transition: all 0.25s cubic-bezier(0.4, 0, 0.2, 1);
}

.stat-card:hover {
  border-color: rgba(16, 185, 129, 0.3);
  background: rgba(30, 41, 59, 0.5);
  transform: translateY(-2px);
  box-shadow: 0 12px 24px rgba(2, 6, 23, 0.4);
}

[data-theme="light"] .stat-card:hover {
  background: rgba(255, 255, 255, 0.3);
  box-shadow: 0 12px 24px rgba(2, 6, 23, 0.1);
}

.stat-card::before {
  content: '';
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  height: 3px;
  background: var(--bc-brand-gradient);
  opacity: 0;
  transition: opacity 0.25s ease;
}

.stat-card:hover::before {
  opacity: 1;
}

.stat-card__header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 16px;
}

.stat-card__icon {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 44px;
  height: 44px;
  border-radius: 12px;
  border: 1px solid transparent;
}

.stat-card__icon--emerald {
  background: rgba(16, 185, 129, 0.15);
  border-color: rgba(16, 185, 129, 0.2);
  color: #34d399;
}

.stat-card__icon--amber {
  background: rgba(245, 158, 11, 0.15);
  border-color: rgba(245, 158, 11, 0.2);
  color: #fbbf24;
}

.stat-card__icon--teal {
  background: rgba(20, 184, 166, 0.15);
  border-color: rgba(20, 184, 166, 0.2);
  color: #5eead4;
}

.stat-card__icon--slate {
  background: rgba(100, 116, 139, 0.15);
  border-color: rgba(100, 116, 139, 0.2);
  color: #cbd5e1;
}

.stat-card__label {
  margin: 0 0 6px;
  font-size: 13px;
  font-weight: 500;
  color: var(--bc-text-secondary);
}

.stat-card__value {
  display: flex;
  align-items: baseline;
  gap: 4px;
  margin: 0;
}

.stat-card__number {
  font-size: 32px;
  font-weight: 700;
  letter-spacing: -0.02em;
  line-height: 1.1;
  /* 跟随主题：深色近白、浅色近黑，避免浅色主题下白字看不清 */
  color: var(--bc-text);
}

.stat-card__unit {
  font-size: 13px;
  color: var(--bc-text-muted);
}

.stat-card__trend {
  display: flex;
  align-items: center;
  gap: 4px;
  font-size: 11px;
  font-weight: 500;
}

.stat-card__trend--emerald {
  color: #34d399;
}

.stat-card__trend--amber {
  color: #fbbf24;
}

.stat-card__trend--teal {
  color: #5eead4;
}

.stat-card__trend--slate {
  color: #94a3b8;
}
</style>
