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
  cancelDecoction,
  confirmDecoction,
  createDecoction,
  deleteDecoction,
  getDecoction,
  listDecoctions,
  updateDecoction,
  type DecoctionItem,
  type DecoctionPageResponse,
} from '@/api/decoction'
import { getFormula, listFormulaOptions, type FormulaItem, type FormulaOption } from '@/api/formula'
import { can } from '@/utils/token'
import type { TagTone } from '@/types'

const PAGE_SIZE = 10

/** 状态码与后端保持一致：0=待确认, 1=已确认, 2=已取消 */
const STATUS_LABEL: Record<number, string> = {
  0: '待确认',
  1: '已确认',
  2: '已取消',
}
const STATUS_TONE: Record<number, TagTone> = {
  0: 'amber',
  1: 'emerald',
  2: 'slate',
}

const query = ref('')
const status = ref<number | 'all'>('all')
const formulaFilter = ref<number | 'all'>('all')
const page = ref(1)
const loading = ref(false)

const decoctions = ref<DecoctionItem[]>([])
const total = ref(0)
const formulaOptions = ref<FormulaOption[]>([])

/** 前端仅做体验控制，后端权限中间件仍是最终防线 */
const canManage = computed(() => can('herb:manage'))

const detailVisible = ref(false)
const detail = ref<DecoctionItem | null>(null)
const detailLoading = ref(false)

const formVisible = ref(false)
const editingId = ref<number | null>(null)
const saving = ref(false)
const form = reactive({
  formula_id: null as number | null,
  portions: 1,
  operator: '',
  decoction_times: 1,
  water_amount: null as number | null,
  yield_amount: null as number | null,
  package_count: 1,
  remarks: '',
})

/** 选中药方后拉取明细，用于展示“按份数换算后的总剂量”预览 */
const previewFormula = ref<FormulaItem | null>(null)
const previewLoading = ref(false)
const previewRows = computed(() => {
  const formula = previewFormula.value
  if (!formula) return []
  return formula.items.map((item) => ({
    material_name: item.material_name,
    dosage_per_portion: item.dosage,
    total_dosage: (Number(item.dosage) * form.portions).toFixed(3),
    unit: item.unit,
    usage_text: item.usage_text || '-',
  }))
})

const rows = computed(() =>
  decoctions.value.map((item) => ({
    id: item.decoction_code,
    dbId: item.id,
    formulaName: item.formula_name,
    portions: item.portions,
    operator: item.operator || '-',
    packages: item.package_count,
    status: STATUS_LABEL[item.status] ?? '未知',
    tone: STATUS_TONE[item.status] ?? 'slate',
    createTime: item.create_time.slice(0, 19).replace('T', ' '),
  })),
)

async function loadOptions() {
  try {
    formulaOptions.value = await listFormulaOptions()
  } catch {
    // 选项加载失败不阻断主流程
  }
}

async function loadDecoctions() {
  loading.value = true
  try {
    const resp: DecoctionPageResponse = await listDecoctions({
      page: page.value,
      page_size: PAGE_SIZE,
      keyword: query.value.trim() || undefined,
      status: status.value === 'all' ? undefined : status.value,
      formula_id: formulaFilter.value === 'all' ? undefined : formulaFilter.value,
    })
    decoctions.value = resp.list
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
    detail.value = await getDecoction(row.dbId)
  } catch {
    detailVisible.value = false
  } finally {
    detailLoading.value = false
  }
}

function resetForm() {
  form.formula_id = null
  form.portions = 1
  form.operator = ''
  form.decoction_times = 1
  form.water_amount = null
  form.yield_amount = null
  form.package_count = 1
  form.remarks = ''
  previewFormula.value = null
}

function openCreate() {
  editingId.value = null
  resetForm()
  formVisible.value = true
}

/** 编辑仅允许改份数/煎煮信息；药方快照不可修改 */
function openEdit(row: { dbId: number }) {
  const item = decoctions.value.find((entry) => entry.id === row.dbId)
  if (!item) return
  editingId.value = item.id
  form.formula_id = item.formula_id
  form.portions = item.portions
  form.operator = item.operator ?? ''
  form.decoction_times = item.decoction_times
  form.water_amount = item.water_amount === null ? null : Number(item.water_amount)
  form.yield_amount = item.yield_amount === null ? null : Number(item.yield_amount)
  form.package_count = item.package_count
  form.remarks = item.remarks ?? ''
  void loadPreview(item.formula_id)
  formVisible.value = true
}

async function loadPreview(formulaId: number | null) {
  if (!formulaId) {
    previewFormula.value = null
    return
  }
  previewLoading.value = true
  try {
    previewFormula.value = await getFormula(formulaId)
  } catch {
    previewFormula.value = null
  } finally {
    previewLoading.value = false
  }
}

watch(() => form.formula_id, (value) => void loadPreview(value))

async function save() {
  if (editingId.value === null && !form.formula_id) {
    ElMessage.warning('请选择熬药所用的药方')
    return
  }
  if (form.portions < 1 || form.decoction_times < 1 || form.package_count < 1) {
    ElMessage.warning('份数、煎煮次数和包装份数都必须为正整数')
    return
  }

  const payload = {
    portions: form.portions,
    operator: form.operator,
    decoction_times: form.decoction_times,
    water_amount: form.water_amount ?? undefined,
    yield_amount: form.yield_amount ?? undefined,
    package_count: form.package_count,
    remarks: form.remarks,
  }

  saving.value = true
  try {
    if (editingId.value === null) {
      await createDecoction({ ...payload, formula_id: form.formula_id as number })
      ElMessage.success('熬药记录已创建，尚未扣减库存')
    } else {
      await updateDecoction(editingId.value, payload)
      ElMessage.success('熬药记录已更新')
    }
    formVisible.value = false
    await loadDecoctions()
  } finally {
    saving.value = false
  }
}

async function confirm(row: { dbId: number; id: string }) {
  try {
    await ElMessageBox.confirm(
      `确认熬药记录「${row.id}」？确认后将按批次自动从库存扣除对应药材。`,
      '确认熬药',
      { type: 'warning' },
    )
  } catch {
    return
  }
  await confirmDecoction(row.dbId)
  ElMessage.success('熬药已确认，库存已扣除')
  await loadDecoctions()
}

async function cancel(row: { dbId: number; id: string }) {
  try {
    await ElMessageBox.confirm(`确认取消熬药记录「${row.id}」？`, '取消确认', { type: 'warning' })
  } catch {
    return
  }
  await cancelDecoction(row.dbId)
  ElMessage.success('熬药记录已取消')
  await loadDecoctions()
}

async function remove(row: { dbId: number; id: string }) {
  try {
    await ElMessageBox.confirm(`确认删除熬药记录「${row.id}」？`, '删除确认', { type: 'warning' })
  } catch {
    return
  }
  await deleteDecoction(row.dbId)
  ElMessage.success('熬药记录已删除')
  if (decoctions.value.length === 1 && page.value > 1) page.value -= 1
  else await loadDecoctions()
}

function reset() {
  query.value = ''
  status.value = 'all'
  formulaFilter.value = 'all'
  page.value = 1
  void loadDecoctions()
}

onMounted(() => {
  void loadOptions()
  void loadDecoctions()
})

watch([query, status, formulaFilter], () => {
  if (page.value === 1) void loadDecoctions()
  else page.value = 1
})
watch(page, () => void loadDecoctions())
</script>

<template>
  <div>
    <PageHeader title="熬药记录" description="选择药方与熬药份数创建记录，确认后按批次自动扣除库存。">
      <template #action>
        <el-button v-if="canManage" type="primary" @click="openCreate">
          <Plus class="btn-icon" :size="16" :stroke-width="2.2" />
          新建熬药
        </el-button>
      </template>
    </PageHeader>

    <FilterBar>
      <el-input v-model="query" placeholder="搜索熬药编号 / 药方 / 操作人" clearable @input="page = 1">
        <template #prefix>
          <Search :size="16" />
        </template>
      </el-input>
      <el-select v-model="formulaFilter" aria-label="药方筛选" @change="page = 1">
        <el-option value="all" label="全部药方" />
        <el-option v-for="option in formulaOptions" :key="option.id" :value="option.id" :label="option.formula_name" />
      </el-select>
      <el-select v-model="status" aria-label="状态筛选" @change="page = 1">
        <el-option value="all" label="全部状态" />
        <el-option v-for="(label, value) in STATUS_LABEL" :key="value" :value="Number(value)" :label="label" />
      </el-select>
      <el-button class="filter-bar__reset" @click="reset">重置</el-button>
    </FilterBar>

    <DataTable :data="rows" row-key="id" :loading="loading" empty-text="未找到匹配的熬药记录">
      <el-table-column label="熬药编号" min-width="180">
        <template #default="{ row }"><span class="cell-mono">{{ row.id }}</span></template>
      </el-table-column>
      <el-table-column prop="formulaName" label="药方" min-width="130" />
      <el-table-column label="份数" min-width="80">
        <template #default="{ row }"><span class="cell-strong">{{ row.portions }}</span></template>
      </el-table-column>
      <el-table-column prop="operator" label="操作人" min-width="100" />
      <el-table-column label="包装份数" min-width="100">
        <template #default="{ row }">{{ row.packages }}</template>
      </el-table-column>
      <el-table-column label="状态" min-width="100">
        <template #default="{ row }">
          <StatusTag :tone="row.tone">{{ row.status }}</StatusTag>
        </template>
      </el-table-column>
      <el-table-column prop="createTime" label="创建时间" min-width="170" />
      <el-table-column label="操作" width="300" fixed="right" class-name="decoction-actions-cell">
        <template #default="{ row }">
          <div class="row-actions">
            <el-button link type="primary" @click="openDetail(row)">详情</el-button>
            <el-button v-if="canManage && row.status === '待确认'" link type="primary" @click="openEdit(row)">
              编辑
            </el-button>
            <el-button v-if="canManage && row.status === '待确认'" link type="primary" @click="confirm(row)">
              确认熬药
            </el-button>
            <el-button v-if="canManage && row.status === '待确认'" link type="warning" @click="cancel(row)">
              取消
            </el-button>
            <el-button v-if="canManage && row.status !== '已确认'" link class="row-actions__danger" @click="remove(row)">
              删除
            </el-button>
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

    <el-dialog v-model="detailVisible" title="熬药详情" width="min(900px, 94vw)" v-loading="detailLoading">
      <template v-if="detail">
        <el-descriptions :column="4" border>
          <el-descriptions-item label="熬药编号">{{ detail.decoction_code }}</el-descriptions-item>
          <el-descriptions-item label="药方">{{ detail.formula_name }}</el-descriptions-item>
          <el-descriptions-item label="熬药份数">{{ detail.portions }}</el-descriptions-item>
          <el-descriptions-item label="操作人">{{ detail.operator || '-' }}</el-descriptions-item>
          <el-descriptions-item label="煎煮次数">{{ detail.decoction_times }}</el-descriptions-item>
          <el-descriptions-item label="加水量">{{ detail.water_amount || '-' }} ml</el-descriptions-item>
          <el-descriptions-item label="取汁量">{{ detail.yield_amount || '-' }} ml</el-descriptions-item>
          <el-descriptions-item label="包装份数">{{ detail.package_count }}</el-descriptions-item>
          <el-descriptions-item label="状态">
            <StatusTag :tone="STATUS_TONE[detail.status] ?? 'slate'">{{ detail.status_text }}</StatusTag>
          </el-descriptions-item>
          <el-descriptions-item label="确认时间">{{ detail.confirm_time || '-' }}</el-descriptions-item>
          <el-descriptions-item label="备注" :span="2">{{ detail.remarks || '-' }}</el-descriptions-item>
        </el-descriptions>

        <p class="detail-section-title">药材明细快照（总剂量 = 每份剂量 × 份数）</p>
        <el-table :data="detail.items" size="small" border>
          <el-table-column prop="material_name" label="药材" min-width="120" />
          <el-table-column prop="dosage_per_portion" label="每份剂量" min-width="100" />
          <el-table-column prop="total_dosage" label="总剂量" min-width="100" />
          <el-table-column prop="unit" label="单位" min-width="70" />
          <el-table-column prop="usage_text" label="特殊煎法" min-width="120">
            <template #default="{ row }">{{ row.usage_text || '-' }}</template>
          </el-table-column>
        </el-table>

        <p class="detail-section-title">扣库批次明细（{{ detail.deductions.length }} 条）</p>
        <el-table :data="detail.deductions" size="small" border empty-text="尚未确认，未扣减库存">
          <el-table-column prop="material_name" label="药材" min-width="120" />
          <el-table-column prop="batch_no" label="批次号" min-width="170" />
          <el-table-column prop="quantity" label="扣除数量" min-width="110" />
          <el-table-column prop="unit" label="库存单位" min-width="100" />
          <el-table-column prop="inventory_id" label="库存 ID" min-width="90" />
        </el-table>
      </template>
      <template #footer>
        <el-button @click="detailVisible = false">关闭</el-button>
      </template>
    </el-dialog>

    <el-dialog v-model="formVisible" :title="editingId === null ? '新建熬药' : '编辑熬药记录'" width="760px">
      <el-form label-width="100px">
        <div class="form-grid">
          <el-form-item label="药方" required>
            <el-select
              v-model="form.formula_id"
              filterable
              placeholder="必选：选择熬药药方"
              :disabled="editingId !== null"
            >
              <el-option
                v-for="option in formulaOptions"
                :key="option.id"
                :value="option.id"
                :label="`${option.formula_name}（${option.formula_code}，${option.item_count} 味）`"
              />
            </el-select>
          </el-form-item>
          <el-form-item label="熬药份数" required>
            <el-input-number v-model="form.portions" :min="1" :max="10000" />
          </el-form-item>
          <el-form-item label="操作人">
            <el-input v-model="form.operator" />
          </el-form-item>
          <el-form-item label="煎煮次数">
            <el-input-number v-model="form.decoction_times" :min="1" :max="1000" />
          </el-form-item>
          <el-form-item label="加水量(ml)">
            <el-input-number v-model="form.water_amount" :min="0" :precision="3" :controls="false" />
          </el-form-item>
          <el-form-item label="取汁量(ml)">
            <el-input-number v-model="form.yield_amount" :min="0" :precision="3" :controls="false" />
          </el-form-item>
          <el-form-item label="包装份数">
            <el-input-number v-model="form.package_count" :min="1" :max="1000" />
          </el-form-item>
        </div>
        <el-form-item label="备注">
          <el-input v-model="form.remarks" />
        </el-form-item>
      </el-form>

      <div class="items-header" v-loading="previewLoading">
        <span>药材清单预览（按当前份数换算总剂量）</span>
        <span class="cell-muted">{{ previewRows.length }} 味</span>
      </div>
      <el-table :data="previewRows" size="small" border empty-text="请先选择药方">
        <el-table-column prop="material_name" label="药材" min-width="130" />
        <el-table-column prop="dosage_per_portion" label="每份剂量" min-width="100" />
        <el-table-column prop="total_dosage" label="总剂量" min-width="100" />
        <el-table-column prop="unit" label="单位" min-width="80" />
        <el-table-column prop="usage_text" label="特殊煎法" min-width="130" />
      </el-table>
      <p class="form-hint">创建时不扣库存；点击列表中的“确认熬药”后才会按批次自动扣除。</p>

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

.cell-strong {
  font-weight: 500;
  color: var(--bc-text);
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
  gap: 6px;
  flex-wrap: nowrap;
  white-space: nowrap;
}

/* 收紧操作列单元格内边距，给一行按钮留足空间 */
:deep(.decoction-actions-cell .cell) {
  padding: 0 8px;
}

.row-actions .el-button.is-link {
  flex-shrink: 0;
  height: auto;
  padding: 0;
  font-size: 12px;
  font-weight: 500;
  white-space: nowrap;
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

.form-hint {
  margin: 12px 0 0;
  font-size: 12px;
  color: var(--bc-text-secondary);
}
</style>
