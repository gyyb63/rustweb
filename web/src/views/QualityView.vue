<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { Plus, Search } from '@lucide/vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import DataTable from '@/components/DataTable.vue'
import FilterBar from '@/components/FilterBar.vue'
import PageHeader from '@/components/PageHeader.vue'
import PaginationBar from '@/components/PaginationBar.vue'
import StatusTag from '@/components/StatusTag.vue'
import CrudDialog, { type CrudField } from '@/components/CrudDialog.vue'
import {
  createQualityInspection,
  deleteQualityInspection,
  listQualityInspections,
  updateQualityInspection,
  type QualityInspectionItem,
  type QualityInspectionPageResponse,
} from '@/api/quality'
import { listMaterialOptions } from '@/api/material'
import { can } from '@/utils/token'

const PAGE_SIZE = 10

const QUALIFIED_LABEL: Record<number, string> = { 0: '不合格', 1: '合格' }
const QUALIFIED_TONE: Record<number, 'rose' | 'emerald'> = { 0: 'rose', 1: 'emerald' }

const query = ref('')
const qualified = ref<number | 'all'>('all')
const page = ref(1)
const loading = ref(false)

const inspections = ref<QualityInspectionItem[]>([])
const total = ref(0)

/** 前端仅做体验控制，后端权限中间件仍是最终防线 */
const canManage = computed(() => can('herb:manage'))

/** 药材下拉选项（新建时选择药材） */
const materialOptions = ref<Array<{ value: number; label: string }>>([])

const dialogVisible = ref(false)
const editingId = ref<number | null>(null)
const saving = ref(false)
const initial = ref<Record<string, unknown>>({})

/** 编辑时不允许修改检验单号与药材 ID，因此动态生成字段 */
const fields = computed<CrudField[]>(() => {
  const base: CrudField[] = [
    { key: 'batch_no', label: '批次号', required: true },
    { key: 'inspection_item', label: '检验项目', required: true },
    { key: 'result', label: '检验结果' },
    {
      key: 'qualified',
      label: '是否合格',
      type: 'select',
      options: [
        { value: 1, label: '合格' },
        { value: 0, label: '不合格' },
      ],
    },
    { key: 'inspector', label: '检验人' },
    { key: 'inspection_date', label: '检验日期', placeholder: '如 2026-01-01 10:00:00' },
    { key: 'certificate_no', label: '证书编号' },
  ]
  if (editingId.value === null) {
    return [
      { key: 'inspection_code', label: '检验单号', required: true },
      {
        key: 'material_id',
        label: '药材名称',
        type: 'select',
        required: true,
        options: materialOptions.value,
      },
      ...base,
    ]
  }
  return base
})

async function loadInspections() {
  loading.value = true
  try {
    const resp: QualityInspectionPageResponse = await listQualityInspections({
      page: page.value,
      page_size: PAGE_SIZE,
      batch_no: query.value.trim() || undefined,
      qualified: qualified.value === 'all' ? undefined : qualified.value,
    })
    inspections.value = resp.list
    total.value = resp.total
  } catch {
    // 保留上一次成功的数据，错误提示由请求拦截器统一处理
  } finally {
    loading.value = false
  }
}

const rows = computed(() =>
  inspections.value.map((item) => ({
    id: item.inspection_code,
    dbId: item.id,
    materialId: item.material_id,
    materialName: item.material_name ?? `#${item.material_id}`,
    batchNo: item.batch_no,
    inspectionItem: item.inspection_item,
    result: item.result || '-',
    qualified: QUALIFIED_LABEL[item.qualified] ?? '未知',
    qualifiedTone: QUALIFIED_TONE[item.qualified] ?? 'slate',
    inspector: item.inspector || '-',
    inspectionDate: item.inspection_date || '-',
    certificateNo: item.certificate_no || '-',
    createTime: item.create_time,
  })),
)

const paged = computed(() => ({ rows: rows.value, total: total.value, current: page.value }))

function openCreate() {
  editingId.value = null
  initial.value = {
    inspection_code: '',
    material_id: 0,
    batch_no: '',
    inspection_item: '',
    result: '',
    qualified: 1,
    inspector: '',
    inspection_date: '',
    certificate_no: '',
  }
  dialogVisible.value = true
}

function openEdit(row: { dbId: number }) {
  const item = inspections.value.find((entry) => entry.id === row.dbId)
  if (!item) return
  editingId.value = item.id
  initial.value = {
    batch_no: item.batch_no,
    inspection_item: item.inspection_item,
    result: item.result ?? '',
    qualified: item.qualified,
    inspector: item.inspector ?? '',
    inspection_date: item.inspection_date ?? '',
    certificate_no: item.certificate_no ?? '',
  }
  dialogVisible.value = true
}

async function save(value: Record<string, unknown>) {
  saving.value = true
  try {
    const payload = {
      batch_no: String(value.batch_no ?? ''),
      inspection_item: String(value.inspection_item ?? ''),
      result: String(value.result ?? ''),
      qualified: Number(value.qualified ?? 1),
      inspector: String(value.inspector ?? ''),
      inspection_date: String(value.inspection_date ?? ''),
      certificate_no: String(value.certificate_no ?? ''),
    }
    if (editingId.value === null) {
      await createQualityInspection({
        inspection_code: String(value.inspection_code ?? ''),
        material_id: Number(value.material_id ?? 0),
        ...payload,
      })
      ElMessage.success('检验记录已创建')
    } else {
      await updateQualityInspection(editingId.value, payload)
      ElMessage.success('检验记录已更新')
    }
    dialogVisible.value = false
    await loadInspections()
  } finally {
    saving.value = false
  }
}

async function remove(row: { dbId: number; id: string }) {
  try {
    await ElMessageBox.confirm(`确认删除检验单「${row.id}」？`, '删除确认', { type: 'warning' })
  } catch {
    return
  }
  await deleteQualityInspection(row.dbId)
  ElMessage.success('检验记录已删除')
  if (inspections.value.length === 1 && page.value > 1) page.value -= 1
  else await loadInspections()
}

function reset() {
  query.value = ''
  qualified.value = 'all'
  page.value = 1
  void loadInspections()
}

onMounted(() => {
  void loadInspections()
  void listMaterialOptions()
    .then((options) => {
      materialOptions.value = options.map((item) => ({
        value: item.id,
        label: item.material_name,
      }))
    })
    .catch(() => {
      // 选项加载失败不阻断列表展示
    })
})

// 筛选变化只触发一次请求：已在第一页时主动加载，否则交给 page 的 watcher
watch([query, qualified], () => {
  if (page.value === 1) void loadInspections()
  else page.value = 1
})
watch(page, () => void loadInspections())
</script>

<template>
  <div>
    <PageHeader title="质量检验管理" description="维护中药材质量检验记录，包括农残、重金属、硫磺等检验项目。">
      <template #action>
        <el-button v-if="canManage" type="primary" @click="openCreate">
          <Plus class="btn-icon" :size="16" :stroke-width="2.2" />
          新增检验记录
        </el-button>
      </template>
    </PageHeader>

    <FilterBar>
      <el-input v-model="query" placeholder="搜索批次号" clearable>
        <template #prefix>
          <Search :size="16" />
        </template>
      </el-input>
      <el-select v-model="qualified" aria-label="是否合格筛选">
        <el-option value="all" label="全部结果" />
        <el-option :value="0" label="不合格" />
        <el-option :value="1" label="合格" />
      </el-select>
      <el-button class="filter-bar__reset" @click="reset">重置</el-button>
    </FilterBar>

    <DataTable :data="paged.rows" row-key="id" :loading="loading" empty-text="未找到匹配的检验记录">
      <el-table-column label="检验单号" min-width="160">
        <template #default="{ row }">
          <span class="cell-mono">{{ row.id }}</span>
        </template>
      </el-table-column>
      <el-table-column prop="materialName" label="药材名称" min-width="120" />
      <el-table-column prop="batchNo" label="批次号" min-width="140" />
      <el-table-column prop="inspectionItem" label="检验项目" min-width="140" />
      <el-table-column prop="result" label="检验结果" min-width="200" />
      <el-table-column label="是否合格" min-width="100">
        <template #default="{ row }">
          <StatusTag :tone="row.qualifiedTone">{{ row.qualified }}</StatusTag>
        </template>
      </el-table-column>
      <el-table-column prop="inspector" label="检验人" min-width="100" />
      <el-table-column prop="inspectionDate" label="检验日期" min-width="160" />
      <el-table-column prop="certificateNo" label="证书编号" min-width="140" />
      <el-table-column prop="createTime" label="创建时间" min-width="160" />
      <el-table-column v-if="canManage" label="操作" width="140" fixed="right">
        <template #default="{ row }">
          <div class="row-actions">
            <el-button link type="primary" @click="openEdit(row)">编辑</el-button>
            <el-button link class="row-actions__danger" @click="remove(row)">删除</el-button>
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

    <CrudDialog
      v-model="dialogVisible"
      :title="editingId === null ? '新增检验记录' : '编辑检验记录'"
      :fields="fields"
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

.btn-icon {
  width: 16px;
  height: 16px;
  margin-right: 8px;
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

.row-actions__danger.el-button.is-link {
  color: #94a3b8;
}

.row-actions__danger.el-button.is-link:hover {
  color: #fb7185;
}
</style>
