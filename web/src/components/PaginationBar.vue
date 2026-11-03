<script setup lang="ts">
import { computed } from 'vue'

const props = defineProps<{
  /** 过滤后的总条数 */
  total: number
  /** 当前页码（已越界修正） */
  page: number
  pageSize: number
}>()

const emit = defineEmits<{
  'update:page': [value: number]
}>()

const pageCount = computed(() => Math.max(1, Math.ceil(props.total / props.pageSize)))
</script>

<template>
  <div class="pagination-bar">
    <p class="pagination-bar__summary">
      共 {{ total }} 条 · 第 {{ page }} / {{ pageCount }} 页
    </p>
    <el-pagination
      :current-page="page"
      :page-size="pageSize"
      :total="total"
      :pager-count="5"
      layout="prev, pager, next"
      background
      @current-change="(value: number) => emit('update:page', value)"
    />
  </div>
</template>

<style scoped>
.pagination-bar {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 12px 16px;
}

.pagination-bar__summary {
  margin: 0;
  font-size: 12px;
  color: var(--bc-text-muted);
}

@media (min-width: 640px) {
  .pagination-bar {
    flex-direction: row;
  }
}
</style>