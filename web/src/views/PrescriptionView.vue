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
  createPrescription,
  deletePrescription,
  getPrescription,
  listPrescriptions,
  updatePrescription,
  updatePrescriptionStatus,
  type PrescriptionItem,
  type PrescriptionItemRow,
  type PrescriptionPageResponse,
} from '@/api/prescription'
import { listMaterialOptions } from '@/api/material'
import { can } from '@/utils/token'
import type { TagTone } from '@/types'

const PAGE_SIZE = 10

/** 状态码与后端保持一致：0=待调剂, 1=调剂中, 2=已完成, 3=已取消 */
const STATUS_LABEL: Record<number, string> = {
  0: '待调剂',
  1: '调剂中',
  2: '已完成',
  3: '已取消',
}
const STATUS_TONE: Record<number, TagTone> = {
  0: 'amber',
  1: 'sky',
  2: 'emerald',
  3: 'slate',
}

const query = ref('')
const status = ref<number | 'all'>('all')
const page = ref(1)
const loading = ref(false)

const prescriptions = ref<PrescriptionItem[]>([])
const total = ref(0)
const materialOptions = ref<Array<{ value: number; label: string }>>([])

/** 前端仅做体验控制，后端权限中间件仍是最终防线 */
const canManage = computed(() => can('herb:manage'))

const detailVisible = ref(false)
const detail = ref<PrescriptionItem | null>(null)
const detailLoading = ref(false)

const formVisible = ref(false)
const editingId = ref<number | null>(null)
const saving = ref(false)
const form = reactive({
  patient_name: '',
  patient_phone: '',
  doctor_name: '',
  pharmacist_name: '',
  prescribed_at: '',
  remarks: '',
})
const formItems = reactive<
  Array<{
    material_id: number | null
    dosage: number
    unit: string
    unit_price: number
    usage_text: string
  }>
>([])

function newItem() {
  return { material_id: null, dosage: 1, unit: 'g', unit_price: 0, usage_text: '' }
}

const rows = computed(() =>
  prescriptions.value.map((item) => ({
    id: item.prescription_code,
    dbId: item.id,
    patient: item.patient_name,
    phone: item.patient_phone || '-',
    herbs: item.item_count,
    amount: item.total_amount,
    doctor: item.doctor_name || '-',
    pharmacist: item.pharmacist_name || '待分配',
    status: STATUS_LABEL[item.status] ?? '未知',
    tone: STATUS_TONE[item.status] ?? 'slate',
    prescribedAt: item.prescribed_at,
  })),
)

const paged = computed(() => ({ rows: rows.value, total: total.value, current: page.value }))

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

async function loadPrescriptions() {
  loading.value = true
  try {
    const resp: PrescriptionPageResponse = await listPrescriptions({
      page: page.value,
      page_size: PAGE_SIZE,
      keyword: query.value.trim() || undefined,
      status: status.value === 'all' ? undefined : status.value,
    })
    prescriptions.value = resp.list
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
    detail.value = await getPrescription(row.dbId)
  } catch {
    detailVisible.value = false
  } finally {
    detailLoading.value = false
  }
}

function openCreate() {
  editingId.value = null
  form.patient_name = ''
  form.patient_phone = ''
  form.doctor_name = ''
  form.pharmacist_name = ''
  form.prescribed_at = new Date().toISOString().slice(0, 19).replace('T', ' ')
  form.remarks = ''
  formItems.splice(0, formItems.length, newItem())
  formVisible.value = true
}

/** 列表响应已包含明细，编辑时无需再发详情请求 */
function openEdit(row: { dbId: number }) {
  const item = prescriptions.value.find((entry) => entry.id === row.dbId)
  if (!item) return
  editingId.value = item.id
  form.patient_name = item.patient_name
  form.patient_phone = item.patient_phone ?? ''
  form.doctor_name = item.doctor_name ?? ''
  form.pharmacist_name = item.pharmacist_name ?? ''
  form.prescribed_at = item.prescribed_at
  form.remarks = item.remarks ?? ''
  formItems.splice(
    0,
    formItems.length,
    ...item.items.map((row: PrescriptionItemRow) => ({
      material_id: row.material_id,
      dosage: Number(row.dosage),
      unit: row.unit,
      unit_price: Number(row.unit_price),
      usage_text: row.usage_text ?? '',
    })),
  )
  formVisible.value = true
}

async function save() {
  if (!form.patient_name.trim() || formItems.length === 0) {
    ElMessage.warning('请填写患者姓名并至少录入一味药材')
    return
  }
  if (formItems.some((item) => !item.material_id || item.dosage <= 0 || item.unit_price < 0)) {
    ElMessage.warning('请完整填写每条明细的药材、剂量与单价')
    return
  }

  const materials = formItems.map((item) => ({
    material_id: item.material_id as number,
    dosage: item.dosage,
    unit: item.unit,
    unit_price: item.unit_price,
    usage_text: item.usage_text,
  }))
  const payload = {
    patient_name: form.patient_name.trim(),
    patient_phone: form.patient_phone,
    doctor_name: form.doctor_name,
    pharmacist_name: form.pharmacist_name,
    prescribed_at: form.prescribed_at || undefined,
    remarks: form.remarks,
    items: materials,
  }

  saving.value = true
  try {
    if (editingId.value === null) {
      await createPrescription(payload)
      ElMessage.success('处方已创建')
    } else {
      await updatePrescription(editingId.value, payload)
      ElMessage.success('处方已更新')
    }
    formVisible.value = false
    await loadPrescriptions()
  } finally {
    saving.value = false
  }
}

async function startDispensing(row: { dbId: number; id: string; patient: string }) {
  let pharmacist = ''
  try {
    const result = await ElMessageBox.prompt(
      `为处方「${row.id}」（${row.patient}）分配调剂药师`,
      '开始调剂',
      {
        inputPlaceholder: '请输入药师姓名（可留空）',
        inputValidator: (value) => value.length <= 50 || '药师姓名不能超过 50 个字符',
      },
    )
    pharmacist = result.value ?? ''
  } catch {
    return
  }
  await updatePrescriptionStatus(row.dbId, { status: 1, pharmacist_name: pharmacist })
  ElMessage.success('已开始调剂')
  await loadPrescriptions()
}

async function complete(row: { dbId: number; id: string }) {
  try {
    await ElMessageBox.confirm(`确认处方「${row.id}」已调剂完成？`, '完成调剂', { type: 'warning' })
  } catch {
    return
  }
  await updatePrescriptionStatus(row.dbId, { status: 2 })
  ElMessage.success('处方已完成')
  await loadPrescriptions()
}

async function cancel(row: { dbId: number; id: string }) {
  try {
    await ElMessageBox.confirm(`确认取消处方「${row.id}」？`, '取消确认', { type: 'warning' })
  } catch {
    return
  }
  await updatePrescriptionStatus(row.dbId, { status: 3 })
  ElMessage.success('处方已取消')
  await loadPrescriptions()
}

async function remove(row: { dbId: number; id: string }) {
  try {
    await ElMessageBox.confirm(`确认删除处方「${row.id}」？明细将一并删除。`, '删除确认', {
      type: 'warning',
    })
  } catch {
    return
  }
  await deletePrescription(row.dbId)
  ElMessage.success('处方已删除')
  if (prescriptions.value.length === 1 && page.value > 1) page.value -= 1
  else await loadPrescriptions()
}

function reset() {
  query.value = ''
  status.value = 'all'
  page.value = 1
  void loadPrescriptions()
}

onMounted(() => {
  void loadOptions()
  void loadPrescriptions()
})

watch([query, status], () => {
  if (page.value === 1) void loadPrescriptions()
  else page.value = 1
})
watch(page, () => void loadPrescriptions())
</script>

<template>
  <div>
    <PageHeader title="处方调剂管理" description="跟踪处方从开方到调剂完成的处理进度与药师分配。">
      <template #action>
        <el-button v-if="canManage" type="primary" @click="openCreate">
          <Plus class="btn-icon" :size="16" :stroke-width="2.2" />
          新建处方
        </el-button>
      </template>
    </PageHeader>

    <FilterBar>
      <el-input v-model="query" placeholder="搜索处方编号 / 患者姓名" clearable @input="page = 1">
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

    <DataTable :data="paged.rows" row-key="id" :loading="loading" empty-text="未找到匹配的处方">
      <el-table-column label="处方编号" min-width="170">
        <template #default="{ row }">
          <span class="cell-mono">{{ row.id }}</span>
        </template>
      </el-table-column>
      <el-table-column prop="patient" label="患者姓名" min-width="110" />
      <el-table-column label="药味数" min-width="90">
        <template #default="{ row }"><span class="cell-muted">{{ row.herbs }} 味</span></template>
      </el-table-column>
      <el-table-column label="处方金额" min-width="120">
        <template #default="{ row }"><span class="cell-strong">¥{{ row.amount }}</span></template>
      </el-table-column>
      <el-table-column prop="doctor" label="开方医生" min-width="110" />
      <el-table-column prop="pharmacist" label="调剂药师" min-width="110" />
      <el-table-column label="状态" min-width="100">
        <template #default="{ row }">
          <StatusTag :tone="row.tone">{{ row.status }}</StatusTag>
        </template>
      </el-table-column>
      <el-table-column prop="prescribedAt" label="开方时间" min-width="170" />
      <el-table-column label="操作" width="250" fixed="right">
        <template #default="{ row }">
          <div class="row-actions">
            <el-button link type="primary" @click="openDetail(row)">详情</el-button>
            <el-button v-if="canManage && ['待调剂', '调剂中'].includes(row.status)" link type="primary" @click="openEdit(row)">
              编辑
            </el-button>
            <el-button v-if="canManage && row.status === '待调剂'" link type="primary" @click="startDispensing(row)">
              开始调剂
            </el-button>
            <el-button v-if="canManage && row.status === '调剂中'" link type="primary" @click="complete(row)">
              完成
            </el-button>
            <el-button v-if="canManage && ['待调剂', '调剂中'].includes(row.status)" link type="warning" @click="cancel(row)">
              取消
            </el-button>
            <el-button v-if="canManage && row.status !== '已完成'" link class="row-actions__danger" @click="remove(row)">
              删除
            </el-button>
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

    <el-dialog v-model="detailVisible" title="处方详情" width="min(820px, 92vw)" v-loading="detailLoading">
      <template v-if="detail">
        <el-descriptions :column="3" border>
          <el-descriptions-item label="处方编号">{{ detail.prescription_code }}</el-descriptions-item>
          <el-descriptions-item label="患者姓名">{{ detail.patient_name }}</el-descriptions-item>
          <el-descriptions-item label="患者电话">{{ detail.patient_phone || '-' }}</el-descriptions-item>
          <el-descriptions-item label="开方医生">{{ detail.doctor_name || '-' }}</el-descriptions-item>
          <el-descriptions-item label="调剂药师">{{ detail.pharmacist_name || '待分配' }}</el-descriptions-item>
          <el-descriptions-item label="状态">
            <StatusTag :tone="STATUS_TONE[detail.status] ?? 'slate'">{{ detail.status_text }}</StatusTag>
          </el-descriptions-item>
          <el-descriptions-item label="开方时间">{{ detail.prescribed_at }}</el-descriptions-item>
          <el-descriptions-item label="完成时间">{{ detail.completed_at || '-' }}</el-descriptions-item>
          <el-descriptions-item label="处方金额">¥{{ detail.total_amount }}</el-descriptions-item>
          <el-descriptions-item label="备注" :span="3">{{ detail.remarks || '-' }}</el-descriptions-item>
        </el-descriptions>

        <p class="detail-section-title">处方明细（{{ detail.item_count }} 味）</p>
        <el-table :data="detail.items" size="small" border>
          <el-table-column prop="material_name" label="药材名称" min-width="120" />
          <el-table-column prop="dosage" label="剂量" min-width="100" />
          <el-table-column prop="unit" label="单位" min-width="70" />
          <el-table-column prop="unit_price" label="单价" min-width="100" />
          <el-table-column prop="amount" label="小计" min-width="110" />
          <el-table-column prop="usage_text" label="用法" min-width="120">
            <template #default="{ row }">{{ row.usage_text || '-' }}</template>
          </el-table-column>
        </el-table>
      </template>
      <template #footer>
        <el-button @click="detailVisible = false">关闭</el-button>
      </template>
    </el-dialog>

    <el-dialog v-model="formVisible" :title="editingId === null ? '新建处方' : '编辑处方'" width="840px">
      <el-form label-width="90px">
        <div class="form-grid">
          <el-form-item label="患者姓名">
            <el-input v-model="form.patient_name" placeholder="必填" />
          </el-form-item>
          <el-form-item label="患者电话">
            <el-input v-model="form.patient_phone" />
          </el-form-item>
          <el-form-item label="开方医生">
            <el-input v-model="form.doctor_name" />
          </el-form-item>
          <el-form-item label="调剂药师">
            <el-input v-model="form.pharmacist_name" />
          </el-form-item>
          <el-form-item label="开方时间">
            <el-date-picker
              v-model="form.prescribed_at"
              type="datetime"
              value-format="YYYY-MM-DD HH:mm:ss"
              placeholder="选择时间"
            />
          </el-form-item>
        </div>
        <el-form-item label="备注">
          <el-input v-model="form.remarks" />
        </el-form-item>
      </el-form>
      <div class="items-header">
        <span>处方明细（金额自动计算）</span>
        <el-button size="small" @click="formItems.push(newItem())">添加一味</el-button>
      </div>
      <el-table :data="formItems" size="small" border>
        <el-table-column label="药材" min-width="180">
          <template #default="{ row }">
            <el-select v-model="row.material_id" filterable placeholder="选择药材">
              <el-option v-for="option in materialOptions" :key="option.value" :value="option.value" :label="option.label" />
            </el-select>
          </template>
        </el-table-column>
        <el-table-column label="剂量" min-width="110">
          <template #default="{ row }"><el-input-number v-model="row.dosage" :min="0" :precision="3" :controls="false" /></template>
        </el-table-column>
        <el-table-column label="单位" min-width="80">
          <template #default="{ row }"><el-input v-model="row.unit" /></template>
        </el-table-column>
        <el-table-column label="单价" min-width="110">
          <template #default="{ row }"><el-input-number v-model="row.unit_price" :min="0" :precision="4" :controls="false" /></template>
        </el-table-column>
        <el-table-column label="用法" min-width="130">
          <template #default="{ row }"><el-input v-model="row.usage_text" /></template>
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
