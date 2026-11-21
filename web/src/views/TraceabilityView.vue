<script setup lang="ts">
import { computed, ref } from 'vue'
import { ScanLine, Search } from '@lucide/vue'
import DataTable from '@/components/DataTable.vue'
import FilterBar from '@/components/FilterBar.vue'
import PageHeader from '@/components/PageHeader.vue'
import PaginationBar from '@/components/PaginationBar.vue'
import StatusTag from '@/components/StatusTag.vue'
import {
  BATCH_ROWS,
  BATCH_STATUS_OPTIONS,
  BATCH_STATUS_TONE,
  ORIGIN_OPTIONS,
  PAGE_SIZE,
  QC_TONE,
} from '@/data/traceability'
import type { BatchRow, BatchStatus, QcResult } from '@/types'
import { paginate } from '@/utils/paginate'

type StepStatus = 'wait' | 'process' | 'finish' | 'error' | 'success'

interface TraceStep {
  title: string
  description: string
  status: StepStatus
}

/** 入库质检节点的状态跟随质检结果 */
const QC_STEP_STATUS: Record<QcResult, StepStatus> = {
  合格: 'success',
  待检: 'process',
  不合格: 'error',
}

/** 出库流向节点的状态跟随批次当前状态 */
const OUTBOUND_STEP_STATUS: Record<BatchStatus, StepStatus> = {
  在库: 'process',
  已出库: 'success',
  已封存: 'error',
  已售罄: 'finish',
}

const query = ref('')
const origin = ref('all')
const status = ref('all')
const page = ref(1)

/** 当前查看溯源的批次，null 表示未选中 */
const activeBatch = ref<BatchRow | null>(null)
const dialogVisible = computed({
  get: () => activeBatch.value !== null,
  set: (visible: boolean) => {
    if (!visible) activeBatch.value = null
  },
})

/** 溯源流转链路：产地采收 → 供应商供货 → 入库质检 → 库存入账 → 出库流向 */
const traceSteps = computed<TraceStep[]>(() => {
  const batch = activeBatch.value
  if (!batch) return []

  return [
    {
      title: '产地采收',
      description: batch.origin,
      status: 'finish',
    },
    {
      title: '供应商供货',
      description: batch.supplier,
      status: 'finish',
    },
    {
      title: '入库质检',
      description: `质检结果：${batch.qc}`,
      status: QC_STEP_STATUS[batch.qc],
    },
    {
      title: '库存入账',
      description: `已登记入库（${batch.inDate}）`,
      status: 'finish',
    },
    {
      title: '出库流向',
      description: batch.status === '在库' ? '暂未出库，库存中' : `当前状态：${batch.status}`,
      status: OUTBOUND_STEP_STATUS[batch.status],
    },
  ]
})

const filtered = computed(() => {
  const keyword = query.value.trim().toLowerCase()

  return BATCH_ROWS.filter((row) => {
    const matchKeyword =
      !keyword ||
      row.batch.toLowerCase().includes(keyword) ||
      row.herb.toLowerCase().includes(keyword)
    const matchOrigin = origin.value === 'all' || row.origin.includes(origin.value)
    const matchStatus = status.value === 'all' || row.status === status.value

    return matchKeyword && matchOrigin && matchStatus
  })
})

const paged = computed(() => paginate(filtered.value, page.value, PAGE_SIZE))

function reset() {
  query.value = ''
  origin.value = 'all'
  status.value = 'all'
  page.value = 1
}
</script>

<template>
  <div>
    <PageHeader title="批次溯源" description="按批次查询药材的产地、供应商、质检结果与流向。">
      <template #action>
        <el-tag type="warning" effect="plain">演示数据</el-tag>
        <el-button type="primary" disabled>
          <ScanLine class="btn-icon" :size="16" :stroke-width="2.2" />
          扫码溯源
        </el-button>
      </template>
    </PageHeader>

    <FilterBar>
      <el-input
        v-model="query"
        placeholder="搜索批次号 / 药材名称"
        clearable
        @input="page = 1"
      >
        <template #prefix>
          <Search :size="16" />
        </template>
      </el-input>

      <el-select v-model="origin" aria-label="产地筛选" @change="page = 1">
        <el-option
          v-for="option in ORIGIN_OPTIONS"
          :key="option.value"
          :label="option.label"
          :value="option.value"
        />
      </el-select>

      <el-select v-model="status" aria-label="状态筛选" @change="page = 1">
        <el-option
          v-for="option in BATCH_STATUS_OPTIONS"
          :key="option.value"
          :label="option.label"
          :value="option.value"
        />
      </el-select>

      <el-button class="filter-bar__reset" @click="reset">重置</el-button>
    </FilterBar>

    <DataTable :data="paged.rows" row-key="batch" empty-text="未找到匹配的批次">
      <el-table-column label="批次号" min-width="160">
        <template #default="{ row }">
          <span class="cell-mono">{{ row.batch }}</span>
        </template>
      </el-table-column>

      <el-table-column prop="herb" label="药材名称" min-width="110" />
      <el-table-column prop="origin" label="产地" min-width="110" />
      <el-table-column prop="supplier" label="供应商" min-width="150" show-overflow-tooltip />
      <el-table-column prop="inDate" label="入库日期" min-width="120" />

      <el-table-column label="质检结果" min-width="100">
        <template #default="{ row }">
          <StatusTag :tone="QC_TONE[row.qc as QcResult]">{{ row.qc }}</StatusTag>
        </template>
      </el-table-column>

      <el-table-column label="状态" min-width="100">
        <template #default="{ row }">
          <StatusTag :tone="BATCH_STATUS_TONE[row.status as BatchStatus]">{{ row.status }}</StatusTag>
        </template>
      </el-table-column>

      <el-table-column label="操作" width="110" fixed="right">
        <template #default="{ row }">
          <el-button link type="primary" @click="activeBatch = row">查看溯源</el-button>
        </template>
      </el-table-column>

      <template #footer>
        <PaginationBar
          :total="paged.total"
          :page="paged.current"
          :page-size="PAGE_SIZE"
          @update:page="page = $event"
        />
      </template>
    </DataTable>

    <!-- 溯源详情对话框 -->
    <el-dialog
      v-model="dialogVisible"
      width="min(880px, 92vw)"
      align-center
      class="trace-dialog"
    >
      <template #header>
        <div v-if="activeBatch" class="trace-dialog__header">
          <p class="trace-dialog__caption">批次溯源</p>
          <h3 class="trace-dialog__title">{{ activeBatch.batch }}</h3>
          <p class="trace-dialog__sub">
            {{ activeBatch.herb }} · 入库日期 {{ activeBatch.inDate }}
          </p>
        </div>
      </template>

      <template v-if="activeBatch">
        <el-descriptions :column="3" border class="trace-dialog__desc">
          <el-descriptions-item label="药材名称">
            <span class="cell-strong">{{ activeBatch.herb }}</span>
          </el-descriptions-item>
          <el-descriptions-item label="产地">
            {{ activeBatch.origin }}
          </el-descriptions-item>
          <el-descriptions-item label="供应商">
            {{ activeBatch.supplier }}
          </el-descriptions-item>
          <el-descriptions-item label="质检结果">
            <StatusTag :tone="QC_TONE[activeBatch.qc]">{{ activeBatch.qc }}</StatusTag>
          </el-descriptions-item>
          <el-descriptions-item label="当前状态" :span="2">
            <StatusTag :tone="BATCH_STATUS_TONE[activeBatch.status]">
              {{ activeBatch.status }}
            </StatusTag>
          </el-descriptions-item>
        </el-descriptions>

        <p class="trace-dialog__section-title">流转链路</p>
        <el-steps :active="traceSteps.length" align-center class="trace-dialog__steps">
          <el-step
            v-for="step in traceSteps"
            :key="step.title"
            :title="step.title"
            :description="step.description"
            :status="step.status"
          />
        </el-steps>
      </template>

      <template #footer>
        <el-button @click="dialogVisible = false">关闭</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<style scoped>
.btn-icon {
  width: 16px;
  height: 16px;
  margin-right: 8px;
}

.cell-strong {
  font-weight: 500;
  color: var(--bc-text);
}

.trace-dialog__header {
  padding-right: 32px;
}

.trace-dialog__caption {
  margin: 0;
  font-size: 12px;
  color: var(--bc-text-muted);
}

.trace-dialog__title {
  margin: 4px 0 0;
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 16px;
  font-weight: 600;
  color: var(--bc-text);
}

.trace-dialog__sub {
  margin: 4px 0 0;
  font-size: 13px;
  color: var(--bc-text-secondary);
}

.trace-dialog__section-title {
  margin: 24px 0 16px;
  font-size: 13px;
  font-weight: 600;
  color: var(--bc-text-secondary);
}

.trace-dialog__steps :deep(.el-step__description) {
  margin-top: 4px;
  font-size: 12px;
  line-height: 1.5;
  color: var(--bc-text-muted);
}

.trace-dialog__steps :deep(.el-step__title) {
  font-size: 14px;
}
</style>
