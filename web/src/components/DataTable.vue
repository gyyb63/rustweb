<script setup lang="ts">
defineProps<{
  /** 当前页数据 */
  data: unknown[]
  /** 行主键字段名 */
  rowKey?: string
  /** 空数据文案 */
  emptyText?: string
  /** 是否正在加载（传递给 el-table 显示 loading 遮罩） */
  loading?: boolean
}>()
</script>

<template>
  <div class="data-table">
    <el-table
      :data="data"
      :row-key="rowKey"
      :empty-text="emptyText"
      :loading="loading"
      class="data-table__table"
      style="width: 100%"
    >
      <slot />
    </el-table>

    <div v-if="$slots.footer" class="data-table__footer">
      <slot name="footer" />
    </div>
  </div>
</template>

<style scoped>
.data-table {
  overflow: hidden;
  border: 1px solid var(--bc-border);
  border-radius: var(--bc-radius);
  background: var(--bc-surface);
}

.data-table__table {
  --el-table-border: none;
  background: transparent;
}

.data-table__footer {
  border-top: 1px solid var(--bc-border);
}
</style>