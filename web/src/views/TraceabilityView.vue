<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { Search } from '@lucide/vue'
import { ElMessage } from 'element-plus'
import DataTable from '@/components/DataTable.vue'
import FilterBar from '@/components/FilterBar.vue'
import PageHeader from '@/components/PageHeader.vue'
import PaginationBar from '@/components/PaginationBar.vue'
import StatusTag from '@/components/StatusTag.vue'
import CrudDialog, { type CrudField } from '@/components/CrudDialog.vue'
import {
  getTraceability,
  listTraceability,
  updateTraceability,
  type TraceabilityDetail,
  type TraceabilityItem,
  type TraceabilityPageResponse,
} from '@/api/traceability'
import { listOriginOptions } from '@/api/origin'
import { listSupplierOptions } from '@/api/supplier'
import { can } from '@/utils/token'
import type { TagTone } from '@/types'

const PAGE_SIZE = 10

/** 批次状态码：0=在库, 1=已出库, 2=已封存, 3=已售罄 */
const BATCH_STATUS_LABEL: Record<number, string> = {
  0: '在库',
  1: '已出库',
  2: '已封存',
  3: '已售罄',
}
const BATCH_STATUS_TONE: Record<number, TagTone> = {
  0: 'emerald',
  1: 'sky',
  2: 'amber',
  3: 'slate',
}

/** 质检状态码：0=待检, 1=合格, 2=不合格 */
const QC_LABEL: Record<number, string> = { 0: '待检', 1: '合格', 2: '不合格' }
const QC_TONE: Record<number, TagTone> = { 0: 'amber', 1: 'emerald', 2: 'rose' }

const query = ref('')
const origin = ref<number | 'all'>('all')
const status = ref<number | 'all'>('all')
const page = ref(1)
const loading = ref(false)

const batches = ref<TraceabilityItem[]>([])
const total = ref(0)

const originOptions = ref<Array<{ value: number; label: string }>>([])
const supplierOptions = ref<Array<{ value: number | null; label: string }>>([])

/** 前端仅做体验控制，后端权限中间件仍是最终防线 */
const canManage = computed(() => can('herb:manage'))

const detailVisible = ref(false)
const detail = ref<TraceabilityDetail | null>(null)
const detailLoading = ref(false)

/** 批次信息补录弹窗 */
const editVisible = ref(false)
const editingId = ref<number | null>(null)
const saving = ref(false)
const initial = ref<Record<string, unknown>>({})

const editFields = computed<CrudField[]>(() => [
  {
    key: 'origin_id',
    label: '本批产地',
    type: 'select',
    options: [{ value: null, label: '未登记' }, ...originOptions.value],
  },
  {
    key: 'supplier_id',
    label: '本批供应商',
    type: 'select',
    options: [{ value: null, label: '未登记' }, ...supplierOptions.value],
  },
  {
    key: 'batch_status',
    label: '批次状态',
    type: 'select',
    required: true,
    options: Object.entries(BATCH_STATUS_LABEL).map(([value, label]) => ({
      value: Number(value),
      label,
    })),
  },
  { key: 'remarks', label: '备注' },
])

type StepStatus = 'wait' | 'process' | 'finish' | 'error' | 'success'
interface TraceStep {
  title: string
  description: string
  status: StepStatus
}

/** 溯源流转链路：产地采收 → 供应商供货 → 入库质检 → 库存入账 → 出库流向 */
const traceSteps = computed<TraceStep[]>(() => {
  const batch = detail.value
  if (!batch) return []

  const qcTone = QC_TONE[batch.qc_status] ?? 'slate'
  return [
    {
      title: '产地采收',
      description: batch.origin_name ?? '未登记产地',
      status: batch.origin_name ? 'finish' : 'wait',
    },
    {
      title: '供应商供货',
      description: batch.supplier_name ?? '未登记供应商',
      status: batch.supplier_name ? 'finish' : 'wait',
    },
    {
      title: '入库质检',
      description: `质检结果：${QC_LABEL[batch.qc_status] ?? '未知'}`,
      status: qcTone === 'emerald' ? 'success' : qcTone === 'rose' ? 'error' : 'process',
    },
    {
      title: '库存入账',
      description: `已登记入库（${batch.in_date ?? '-'}）`,
      status: 'finish',
    },
    {
      title: '出库流向',
      description:
        batch.batch_status === 0 ? '暂未出库，库存中' : `当前状态：${BATCH_STATUS_LABEL[batch.batch_status] ?? '未知'}`,
      status:
        batch.batch_status === 0
          ? 'process'
          : batch.batch_status === 1
            ? 'success'
            : batch.batch_status === 2
              ? 'error'
              : 'finish',
    },
  ]
})

const rows = computed(() =>
  batches.value.map((item) => ({
    ...item,
    batchStatus: BATCH_STATUS_LABEL[item.batch_status] ?? '未知',
    batchTone: BATCH_STATUS_TONE[item.batch_status] ?? 'slate',
    qc: QC_LABEL[item.qc_status] ?? '未知',
    qcTone: QC_TONE[item.qc_status] ?? 'slate',
  })),
)

const paged = computed(() => ({ rows: rows.value, total: total.value, current: page.value }))

async function loadOptions() {
  try {
    const [origins, suppliers] = await Promise.all([listOriginOptions(), listSupplierOptions()])
    originOptions.value = origins.map((item) => ({
      value: item.id,
      label: item.origin_name,
    }))
    supplierOptions.value = suppliers.map((item) => ({
      value: item.id,
      label: item.supplier_name,
    }))
  } catch {
    // 选项加载失败不阻断主流程
  }
}

async function loadBatches() {
  loading.value = true
  try {
    const resp: TraceabilityPageResponse = await listTraceability({
      page: page.value,
      page_size: PAGE_SIZE,
      keyword: query.value.trim() || undefined,
      origin_id: origin.value === 'all' ? undefined : origin.value,
      status: status.value === 'all' ? undefined : status.value,
    })
    batches.value = resp.list
    total.value = resp.total
  } catch {
    // 保留上一次成功的数据，错误提示由请求拦截器统一处理
  } finally {
    loading.value = false
  }
}

async function openDetail(row: { id: number }) {
  detailLoading.value = true
  detailVisible.value = true
  detail.value = null
  try {
    detail.value = await getTraceability(row.id)
  } catch {
    detailVisible.value = false
  } finally {
    detailLoading.value = false
  }
}

function openEdit(row: TraceabilityItem) {
  editingId.value = row.id
  initial.value = {
    origin_id: row.origin_id ?? null,
    supplier_id: row.supplier_id ?? null,
    batch_status: row.batch_status,
    remarks: row.remarks ?? '',
  }
  editVisible.value = true
}

async function save(value: Record<string, unknown>) {
  if (editingId.value === null) return
  saving.value = true
  try {
    await updateTraceability(editingId.value, {
      origin_id: (value.origin_id as number | null) ?? null,
      supplier_id: (value.supplier_id as number | null) ?? null,
      batch_status: Number(value.batch_status),
      remarks: String(value.remarks ?? ''),
    })
    ElMessage.success('批次信息已更新')
    editVisible.value = false
    await loadBatches()
  } finally {
    saving.value = false
  }
}

function reset() {
  query.value = ''
  origin.value = 'all'
  status.value = 'all'
  page.value = 1
  void loadBatches()
}

onMounted(() => {
  void loadOptions()
  void loadBatches()
})

watch([query, origin, status], () => {
  if (page.value === 1) void loadBatches()
  else page.value = 1
})
watch(page, () => void loadBatches())
</script>

<template>
  <div>
    <PageHeader title="批次溯源" description="按批次查询药材的产地、供应商、质检结果与流向。" />

    <FilterBar>
      <el-input v-model="query" placeholder="搜索批次号 / 药材名称" clearable @input="page = 1">
        <template #prefix>
          <Search :size="16" />
        </template>
      </el-input>
      <el-select v-model="origin" aria-label="产地筛选" @change="page = 1">
        <el-option value="all" label="全部产地" />
        <el-option v-for="option in originOptions" :key="option.value" :value="option.value" :label="option.label" />
      </el-select>
      <el-select v-model="status" aria-label="状态筛选" @change="page = 1">
        <el-option value="all" label="全部状态" />
        <el-option v-for="(label, value) in BATCH_STATUS_LABEL" :key="value" :value="Number(value)" :label="label" />
      </el-select>
      <el-button class="filter-bar__reset" @click="reset">重置</el-button>
    </FilterBar>

    <DataTable :data="paged.rows" row-key="id" :loading="loading" empty-text="未找到匹配的批次">
      <el-table-column label="批次号" min-width="160">
        <template #default="{ row }">
          <span class="cell-mono">{{ row.batch_no }}</span>
        </template>
      </el-table-column>
      <el-table-column prop="material_name" label="药材名称" min-width="110" />
      <el-table-column prop="origin_name" label="产地" min-width="110">
        <template #default="{ row }">{{ row.origin_name || '未登记' }}</template>
      </el-table-column>
      <el-table-column prop="supplier_name" label="供应商" min-width="150" show-overflow-tooltip>
        <template #default="{ row }">{{ row.supplier_name || '未登记' }}</template>
      </el-table-column>
      <el-table-column prop="in_date" label="入库日期" min-width="120">
        <template #default="{ row }">{{ row.in_date || '-' }}</template>
      </el-table-column>
      <el-table-column label="质检结果" min-width="100">
        <template #default="{ row }">
          <StatusTag :tone="row.qcTone">{{ row.qc }}</StatusTag>
        </template>
      </el-table-column>
      <el-table-column label="状态" min-width="100">
        <template #default="{ row }">
          <StatusTag :tone="row.batchTone">{{ row.batchStatus }}</StatusTag>
        </template>
      </el-table-column>
      <el-table-column label="操作" width="150" fixed="right">
        <template #default="{ row }">
          <div class="row-actions">
            <el-button link type="primary" @click="openDetail(row)">查看溯源</el-button>
            <el-button v-if="canManage" link type="primary" @click="openEdit(row)">补录</el-button>
          </div>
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

    <el-dialog
      v-model="detailVisible"
      width="min(900px, 92vw)"
      align-center
      class="trace-dialog"
      v-loading="detailLoading"
    >
      <template #header>
        <div v-if="detail" class="trace-dialog__header">
          <p class="trace-dialog__caption">批次溯源</p>
          <h3 class="trace-dialog__title">{{ detail.batch_no }}</h3>
          <p class="trace-dialog__sub">{{ detail.material_name }} · 入库日期 {{ detail.in_date ?? '-' }}</p>
        </div>
      </template>

      <template v-if="detail">
        <el-descriptions :column="3" border class="trace-dialog__desc">
          <el-descriptions-item label="药材名称">
            <span class="cell-strong">{{ detail.material_name }}</span>
          </el-descriptions-item>
          <el-descriptions-item label="产地">{{ detail.origin_name || '未登记' }}</el-descriptions-item>
          <el-descriptions-item label="供应商">{{ detail.supplier_name || '未登记' }}</el-descriptions-item>
          <el-descriptions-item label="质检结果">
            <StatusTag :tone="QC_TONE[detail.qc_status] ?? 'slate'">
              {{ QC_LABEL[detail.qc_status] ?? '未知' }}
            </StatusTag>
          </el-descriptions-item>
          <el-descriptions-item label="批次状态">
            <StatusTag :tone="BATCH_STATUS_TONE[detail.batch_status] ?? 'slate'">
              {{ BATCH_STATUS_LABEL[detail.batch_status] ?? '未知' }}
            </StatusTag>
          </el-descriptions-item>
          <el-descriptions-item label="剩余数量">
            {{ detail.available_quantity }}{{ detail.unit }}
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

        <p class="trace-dialog__section-title">关联记录</p>
        <el-tabs type="border-card">
          <el-tab-pane :label="`质检记录 (${detail.quality_records.length})`">
            <el-table :data="detail.quality_records" size="small" border>
              <el-table-column prop="inspection_code" label="检验单号" min-width="150" />
              <el-table-column prop="inspection_item" label="检验项目" min-width="130" />
              <el-table-column prop="result" label="结果" min-width="110" />
              <el-table-column prop="inspector" label="检验人" min-width="100" />
              <el-table-column prop="inspection_date" label="检验日期" min-width="120" />
              <el-table-column prop="certificate_no" label="证书编号" min-width="130" />
            </el-table>
          </el-tab-pane>
          <el-tab-pane :label="`采购记录 (${detail.purchase_records.length})`">
            <el-table :data="detail.purchase_records" size="small" border>
              <el-table-column prop="order_code" label="采购单号" min-width="160" />
              <el-table-column prop="supplier_name" label="供应商" min-width="140" />
              <el-table-column prop="purchase_date" label="采购日期" min-width="160" />
              <el-table-column prop="quantity" label="数量" min-width="100" />
              <el-table-column prop="total_price" label="小计" min-width="110" />
            </el-table>
          </el-tab-pane>
          <el-tab-pane :label="`销售记录 (${detail.sale_records.length})`">
            <el-table :data="detail.sale_records" size="small" border>
              <el-table-column prop="order_code" label="销售单号" min-width="160" />
              <el-table-column prop="customer_name" label="客户" min-width="140" />
              <el-table-column prop="sale_date" label="销售日期" min-width="160" />
              <el-table-column prop="quantity" label="数量" min-width="100" />
              <el-table-column prop="total_price" label="小计" min-width="110" />
            </el-table>
          </el-tab-pane>
        </el-tabs>
      </template>

      <template #footer>
        <el-button @click="detailVisible = false">关闭</el-button>
      </template>
    </el-dialog>

    <CrudDialog
      v-model="editVisible"
      title="补录 / 更新批次信息"
      :fields="editFields"
      :initial="initial"
      :saving="saving"
      @submit="save"
    />
  </div>
</template>

<style scoped>
.cell-mono {
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 12px;
  color: var(--bc-text-secondary);
}

.cell-strong {
  font-weight: 500;
  color: var(--bc-text);
}

.row-actions {
  display: flex;
  align-items: center;
  gap: 12px;
}

.row-actions .el-button.is-link {
  height: auto;
  padding: 0;
  font-size: 12px;
  font-weight: 500;
  vertical-align: baseline;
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
  margin: 24px 0 12px;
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
