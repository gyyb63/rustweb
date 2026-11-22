<script setup lang="ts">
import { computed, onMounted, reactive, ref, watch } from 'vue'
import { Plus, Search } from '@lucide/vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import DataTable from '@/components/DataTable.vue'
import FilterBar from '@/components/FilterBar.vue'
import PageHeader from '@/components/PageHeader.vue'
import PaginationBar from '@/components/PaginationBar.vue'
import StatusTag from '@/components/StatusTag.vue'
import {
  createFormula,
  deleteFormula,
  getFormula,
  listFormulas,
  updateFormula,
  type FormulaItem,
  type FormulaItemRow,
  type FormulaPageResponse,
} from '@/api/formula'
import { listMaterialOptions } from '@/api/material'
import { can } from '@/utils/token'
import type { TagTone } from '@/types'

const PAGE_SIZE = 10

/** 状态码与后端保持一致：0=启用, 1=停用 */
const STATUS_LABEL: Record<number, string> = {
  0: '启用',
  1: '停用',
}
const STATUS_TONE: Record<number, TagTone> = {
  0: 'emerald',
  1: 'slate',
}

const query = ref('')
const status = ref<number | 'all'>('all')
const page = ref(1)
const loading = ref(false)

const formulas = ref<FormulaItem[]>([])
const total = ref(0)
const materialOptions = ref<Array<{ value: number; label: string }>>([])

/** 前端仅做体验控制，后端权限中间件仍是最终防线 */
const canManage = computed(() => can('herb:manage'))

const detailVisible = ref(false)
const detail = ref<FormulaItem | null>(null)
const detailLoading = ref(false)

const formVisible = ref(false)
const editingId = ref<number | null>(null)
const saving = ref(false)
const form = reactive({
  formula_name: '',
  alias: '',
  efficacy: '',
  usage_dosage: '',
  contraindication: '',
  remarks: '',
  status: 0,
})
const formItems = reactive<
  Array<{
    material_id: number | null
    dosage: number
    unit: string
    usage_text: string
    sort_no: number
  }>
>([])

function newItem(index: number) {
  return { material_id: null, dosage: 1, unit: 'g', usage_text: '', sort_no: index + 1 }
}

const rows = computed(() =>
  formulas.value.map((item) => ({
    id: item.formula_code,
    dbId: item.id,
    name: item.formula_name,
    alias: item.alias || '-',
    efficacy: item.efficacy || '-',
    herbs: item.item_count,
    status: STATUS_LABEL[item.status] ?? '未知',
    tone: STATUS_TONE[item.status] ?? 'slate',
    createTime: item.create_time.slice(0, 19).replace('T', ' '),
  })),
)

async function loadOptions() {
  try {
    const options = await listMaterialOptions()
    materialOptions.value = options.map((item) => ({
      value: item.id,
      label: item.material_name,
    }))
  } catch {
    // 选项加载失败不阻断主流程
  }
}

async function loadFormulas() {
  loading.value = true
  try {
    const resp: FormulaPageResponse = await listFormulas({
      page: page.value,
      page_size: PAGE_SIZE,
      keyword: query.value.trim() || undefined,
      status: status.value === 'all' ? undefined : status.value,
    })
    formulas.value = resp.list
    total.value = resp.total
  } catch {
    // 保留上一次成功的数据，错误提示由请求拦截器统一处理
  } finally {
    loading.value = false
  }
}

async function openDetail(row: { dbId: number }) {
  detailLoading.value = true
  detailVisible.value = true
  detail.value = null
  try {
    detail.value = await getFormula(row.dbId)
  } catch {
    detailVisible.value = false
  } finally {
    detailLoading.value = false
  }
}

function openCreate() {
  editingId.value = null
  form.formula_name = ''
  form.alias = ''
  form.efficacy = ''
  form.usage_dosage = ''
  form.contraindication = ''
  form.remarks = ''
  form.status = 0
  formItems.splice(0, formItems.length, newItem(0))
  formVisible.value = true
}

/** 列表响应已包含明细，编辑时无需再发详情请求 */
function openEdit(row: { dbId: number }) {
  const item = formulas.value.find((entry) => entry.id === row.dbId)
  if (!item) return
  editingId.value = item.id
  form.formula_name = item.formula_name
  form.alias = item.alias ?? ''
  form.efficacy = item.efficacy ?? ''
  form.usage_dosage = item.usage_dosage ?? ''
  form.contraindication = item.contraindication ?? ''
  form.remarks = item.remarks ?? ''
  form.status = item.status
  formItems.splice(
    0,
    formItems.length,
    ...item.items.map((row: FormulaItemRow, index: number) => ({
      material_id: row.material_id,
      dosage: Number(row.dosage),
      unit: row.unit,
      usage_text: row.usage_text ?? '',
      sort_no: row.sort_no || index + 1,
    })),
  )
  formVisible.value = true
}

async function save() {
  if (!form.formula_name.trim() || formItems.length === 0) {
    ElMessage.warning('请填写药方名称并至少录入一味药材')
    return
  }
  if (
    formItems.some(
      (item) => !item.material_id || item.dosage <= 0 || !item.unit.trim(),
    )
  ) {
    ElMessage.warning('请完整填写每条明细的药材、剂量与单位')
    return
  }

  const items = formItems.map((item, index) => ({
    material_id: item.material_id as number,
    dosage: item.dosage,
    unit: item.unit.trim() || 'g',
    usage_text: item.usage_text,
    sort_no: item.sort_no || index + 1,
  }))
  const payload = {
    formula_name: form.formula_name.trim(),
    alias: form.alias,
    efficacy: form.efficacy,
    usage_dosage: form.usage_dosage,
    contraindication: form.contraindication,
    remarks: form.remarks,
    status: form.status,
    items,
  }

  saving.value = true
  try {
    if (editingId.value === null) {
      await createFormula(payload)
      ElMessage.success('药方已创建')
    } else {
      await updateFormula(editingId.value, payload)
      ElMessage.success('药方已更新')
    }
    formVisible.value = false
    await loadFormulas()
  } finally {
    saving.value = false
  }
}

async function remove(row: { dbId: number; id: string; name: string }) {
  try {
    await ElMessageBox.confirm(
      `确认删除药方「${row.name}」（${row.id}）？已被熬药记录引用的药方不能删除。`,
      '删除确认',
      { type: 'warning' },
    )
  } catch {
    return
  }
  await deleteFormula(row.dbId)
  ElMessage.success('药方已删除')
  if (formulas.value.length === 1 && page.value > 1) page.value -= 1
  else await loadFormulas()
}

function reset() {
  query.value = ''
  status.value = 'all'
  page.value = 1
  void loadFormulas()
}

onMounted(() => {
  void loadOptions()
  void loadFormulas()
})

watch([query, status], () => {
  if (page.value === 1) void loadFormulas()
  else page.value = 1
})
watch(page, () => void loadFormulas())
</script>

<template>
  <div>
    <PageHeader title="药方管理" description="维护可复用的药方模板与每味药材剂量，供熬药时直接选用。">
      <template #action>
        <el-button v-if="canManage" type="primary" @click="openCreate">
          <Plus class="btn-icon" :size="16" :stroke-width="2.2" />
          新建药方
        </el-button>
      </template>
    </PageHeader>

    <FilterBar>
      <el-input v-model="query" placeholder="搜索药方编号 / 名称 / 别名" clearable @input="page = 1">
        <template #prefix>
          <Search :size="16" />
        </template>
      </el-input>
      <el-select v-model="status" aria-label="状态筛选" @change="page = 1">
        <el-option value="all" label="全部状态" />
        <el-option v-for="(label, value) in STATUS_LABEL" :key="value" :value="Number(value)" :label="label" />
      </el-select>
      <el-button class="filter-bar__reset" @click="reset">重置</el-button>
    </FilterBar>

    <DataTable :data="rows" row-key="id" :loading="loading" empty-text="未找到匹配的药方">
      <el-table-column label="药方编号" min-width="170">
        <template #default="{ row }"><span class="cell-mono">{{ row.id }}</span></template>
      </el-table-column>
      <el-table-column prop="name" label="药方名称" min-width="140" />
      <el-table-column prop="alias" label="别名" min-width="110" />
      <el-table-column prop="efficacy" label="功效" min-width="130" />
      <el-table-column label="药味数" min-width="90">
        <template #default="{ row }"><span class="cell-muted">{{ row.herbs }} 味</span></template>
      </el-table-column>
      <el-table-column label="状态" min-width="100">
        <template #default="{ row }">
          <StatusTag :tone="row.tone">{{ row.status }}</StatusTag>
        </template>
      </el-table-column>
      <el-table-column prop="createTime" label="创建时间" min-width="170" />
      <el-table-column label="操作" width="200" fixed="right">
        <template #default="{ row }">
          <div class="row-actions">
            <el-button link type="primary" @click="openDetail(row)">详情</el-button>
            <el-button v-if="canManage" link type="primary" @click="openEdit(row)">编辑</el-button>
            <el-button v-if="canManage" link class="row-actions__danger" @click="remove(row)">删除</el-button>
          </div>
        </template>
      </el-table-column>
      <template #footer>
        <PaginationBar
          :total="total"
          :page="page"
          :page-size="PAGE_SIZE"
          @update:page="page = $event"
        />
      </template>
    </DataTable>

    <el-dialog v-model="detailVisible" title="药方详情" width="min(820px, 92vw)" v-loading="detailLoading">
      <template v-if="detail">
        <el-descriptions :column="3" border>
          <el-descriptions-item label="药方编号">{{ detail.formula_code }}</el-descriptions-item>
          <el-descriptions-item label="药方名称">{{ detail.formula_name }}</el-descriptions-item>
          <el-descriptions-item label="别名">{{ detail.alias || '-' }}</el-descriptions-item>
          <el-descriptions-item label="功效">{{ detail.efficacy || '-' }}</el-descriptions-item>
          <el-descriptions-item label="用法用量">{{ detail.usage_dosage || '-' }}</el-descriptions-item>
          <el-descriptions-item label="禁忌">{{ detail.contraindication || '-' }}</el-descriptions-item>
          <el-descriptions-item label="状态">
            <StatusTag :tone="STATUS_TONE[detail.status] ?? 'slate'">{{ detail.status_text }}</StatusTag>
          </el-descriptions-item>
          <el-descriptions-item label="药味数">{{ detail.item_count }} 味</el-descriptions-item>
          <el-descriptions-item label="备注">{{ detail.remarks || '-' }}</el-descriptions-item>
        </el-descriptions>

        <p class="detail-section-title">药方组成（每份剂量）</p>
        <el-table :data="detail.items" size="small" border>
          <el-table-column prop="material_name" label="药材名称" min-width="130" />
          <el-table-column prop="dosage" label="每份剂量" min-width="110" />
          <el-table-column prop="unit" label="单位" min-width="80" />
          <el-table-column prop="usage_text" label="特殊煎法" min-width="130">
            <template #default="{ row }">{{ row.usage_text || '-' }}</template>
          </el-table-column>
          <el-table-column prop="sort_no" label="排序" min-width="70" />
        </el-table>
      </template>
      <template #footer>
        <el-button @click="detailVisible = false">关闭</el-button>
      </template>
    </el-dialog>

    <el-dialog v-model="formVisible" :title="editingId === null ? '新建药方' : '编辑药方'" width="880px">
      <el-form label-width="90px">
        <div class="form-grid">
          <el-form-item label="药方名称">
            <el-input v-model="form.formula_name" placeholder="必填" />
          </el-form-item>
          <el-form-item label="别名">
            <el-input v-model="form.alias" />
          </el-form-item>
          <el-form-item label="功效">
            <el-input v-model="form.efficacy" />
          </el-form-item>
          <el-form-item label="用法用量">
            <el-input v-model="form.usage_dosage" />
          </el-form-item>
          <el-form-item label="禁忌">
            <el-input v-model="form.contraindication" />
          </el-form-item>
          <el-form-item label="状态">
            <el-select v-model="form.status">
              <el-option :value="0" label="启用" />
              <el-option :value="1" label="停用" />
            </el-select>
          </el-form-item>
        </div>
        <el-form-item label="备注">
          <el-input v-model="form.remarks" />
        </el-form-item>
      </el-form>
      <div class="items-header">
        <span>药方组成（每份剂量；单位需配置换算规则）</span>
        <el-button size="small" @click="formItems.push(newItem(formItems.length))">添加一味</el-button>
      </div>
      <el-table :data="formItems" size="small" border>
        <el-table-column label="药材" min-width="170">
          <template #default="{ row }">
            <el-select v-model="row.material_id" filterable placeholder="选择药材">
              <el-option v-for="option in materialOptions" :key="option.value" :value="option.value" :label="option.label" />
            </el-select>
          </template>
        </el-table-column>
        <el-table-column label="每份剂量" min-width="120">
          <template #default="{ row }"><el-input-number v-model="row.dosage" :min="0" :precision="3" :controls="false" /></template>
        </el-table-column>
        <el-table-column label="单位" min-width="90">
          <template #default="{ row }"><el-input v-model="row.unit" placeholder="g" /></template>
        </el-table-column>
        <el-table-column label="特殊煎法" min-width="130">
          <template #default="{ row }"><el-input v-model="row.usage_text" /></template>
        </el-table-column>
        <el-table-column label="排序" min-width="80">
          <template #default="{ row }"><el-input-number v-model="row.sort_no" :min="0" :controls="false" /></template>
        </el-table-column>
        <el-table-column label="操作" width="70">
          <template #default="{ $index }">
            <el-button link class="row-actions__danger" :disabled="formItems.length === 1" @click="formItems.splice($index, 1)">
              移除
            </el-button>
          </template>
        </el-table-column>
      </el-table>
      <template #footer>
        <el-button @click="formVisible = false">取消</el-button>
        <el-button type="primary" :loading="saving" @click="save">保存</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<style scoped>
.cell-mono {
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 12px;
  color: var(--bc-text-secondary);
}

.cell-muted {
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
  gap: 10px;
  flex-wrap: wrap;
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

.detail-section-title {
  margin: 20px 0 12px;
  font-size: 13px;
  font-weight: 600;
  color: var(--bc-text-secondary);
}

.form-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 0 16px;
}

.items-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin: 8px 0 12px;
  font-size: 13px;
  font-weight: 500;
}
</style>
