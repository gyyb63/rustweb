<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { Plus, Search } from '@lucide/vue'
import { ElMessage, ElMessageBox, type FormRules } from 'element-plus'
import DataTable from '@/components/DataTable.vue'
import FilterBar from '@/components/FilterBar.vue'
import PageHeader from '@/components/PageHeader.vue'
import PaginationBar from '@/components/PaginationBar.vue'
import StatusTag from '@/components/StatusTag.vue'
import type { TagTone } from '@/types'
import {
  createInventory,
  deleteInventory,
  listInventory,
  updateInventory,
  type InventoryItem,
  type InventoryPageResponse,
} from '@/api/inventory'
import { listMaterials } from '@/api/material'
import { can } from '@/utils/token'

const PAGE_SIZE = 8

/** 库存状态码 → 展示文案与色调 */
const STATUS_LABEL: Record<number, string> = {
  0: '正常',
  1: '预警',
  2: '缺货',
}
const STATUS_TONE: Record<number, TagTone> = {
  0: 'emerald',
  1: 'amber',
  2: 'rose',
}

const query = ref('')
const materialId = ref<number | 'all'>('all')
const status = ref<number | 'all'>('all')
const page = ref(1)
const loading = ref(false)

const materialOptions = ref<Array<{ value: number; label: string }>>([])
const materialMap = new Map<number, string>()
const items = ref<InventoryItem[]>([])
const total = ref(0)

/** 是否拥有写权限（前端仅做体验控制，后端仍会校验） */
const canManage = computed(() => can('herb:manage'))

/** 新增/编辑弹窗状态 */
const dialogVisible = ref(false)
const editingId = ref<number | null>(null)
const formRef = ref<InstanceType<typeof import('element-plus')['ElForm']>>()
const saving = ref(false)
const form = ref<{
  material_id: number | null
  batch_no: string
  quantity: number
  available_quantity: number
  unit: string
  unit_price: number
  in_date: string
  expiry_date: string
  location: string
  status: number
}>({
  material_id: null,
  batch_no: '',
  quantity: 0,
  available_quantity: 0,
  unit: '',
  unit_price: 0,
  in_date: '',
  expiry_date: '',
  location: '',
  status: 0,
})

const rules: FormRules = {
  material_id: [{ required: true, message: '请选择药材品种', trigger: 'change' }],
  batch_no: [{ required: true, message: '请输入批次号', trigger: 'blur' }],
  quantity: [{ required: true, message: '请输入库存数量', trigger: 'blur' }],
  unit: [{ required: true, message: '请输入单位', trigger: 'blur' }],
}

const rows = computed(() =>
  items.value.map((item) => ({
    id: item.id,
    batchNo: item.batch_no,
    material: materialMap.get(item.material_id) ?? `#${item.material_id}`,
    quantity: `${item.quantity}${item.unit}`,
    available: item.available_quantity,
    unitPrice: item.unit_price,
    expiryDate: item.expiry_date || '-',
    location: item.location || '-',
    status: STATUS_LABEL[item.status] ?? '未知',
    tone: STATUS_TONE[item.status] ?? 'slate',
    updateTime: item.update_time,
  })),
)

const paged = computed(() => ({
  rows: rows.value,
  total: total.value,
  current: page.value,
}))

async function loadMaterialOptions() {
  try {
    const resp = await listMaterials({ page: 1, page_size: 100 })
    materialOptions.value = resp.list.map((item) => ({
      value: item.id,
      label: item.material_name,
    }))
    materialMap.clear()
    resp.list.forEach((item) => materialMap.set(item.id, item.material_name))
  } catch {
    // 选项加载失败不阻断库存列表；拦截器已统一提示错误
  }
}

async function loadItems() {
  loading.value = true
  try {
    const resp: InventoryPageResponse = await listInventory({
      page: page.value,
      page_size: PAGE_SIZE,
      batch_no: query.value.trim() || undefined,
      material_id: materialId.value === 'all' ? undefined : materialId.value,
      status: status.value === 'all' ? undefined : status.value,
    })
    items.value = resp.list
    total.value = resp.total
  } catch {
    // 保留上一次成功的数据，避免错误态被误认为空态
  } finally {
    loading.value = false
  }
}

function openCreate() {
  editingId.value = null
  form.value = {
    material_id: materialOptions.value[0]?.value ?? null,
    batch_no: '',
    quantity: 0,
    available_quantity: 0,
    unit: '',
    unit_price: 0,
    in_date: '',
    expiry_date: '',
    location: '',
    status: 0,
  }
  dialogVisible.value = true
}

function openEdit(row: { id: number }) {
  const item = items.value.find((entry) => entry.id === row.id)
  if (!item) return
  editingId.value = item.id
  form.value = {
    material_id: item.material_id,
    batch_no: item.batch_no,
    quantity: Number(item.quantity),
    available_quantity: Number(item.available_quantity),
    unit: item.unit,
    unit_price: Number(item.unit_price),
    in_date: item.in_date ? item.in_date.slice(0, 10) : '',
    expiry_date: item.expiry_date || '',
    location: item.location || '',
    status: item.status,
  }
  dialogVisible.value = true
}

async function save() {
  const valid = await formRef.value?.validate().catch(() => false)
  if (!valid) return

  saving.value = true
  try {
    const payload = {
      material_id: form.value.material_id as number,
      batch_no: form.value.batch_no,
      quantity: form.value.quantity,
      available_quantity: form.value.available_quantity,
      unit: form.value.unit,
      unit_price: form.value.unit_price,
      in_date: form.value.in_date || undefined,
      expiry_date: form.value.expiry_date || undefined,
      location: form.value.location || undefined,
      status: form.value.status,
    }
    if (editingId.value === null) {
      await createInventory(payload)
      ElMessage.success('库存记录已创建')
    } else {
      await updateInventory(editingId.value, payload)
      ElMessage.success('库存记录已更新')
    }
    dialogVisible.value = false
    await loadItems()
  } finally {
    saving.value = false
  }
}

async function remove(row: { id: number; batchNo: string }) {
  try {
    await ElMessageBox.confirm(`确认删除批次「${row.batchNo}」的库存记录？`, '删除确认', {
      type: 'warning',
    })
  } catch {
    return
  }
  await deleteInventory(row.id)
  ElMessage.success('库存记录已删除')
  // 删除末页最后一条时回退一页，避免出现空页
  if (items.value.length === 1 && page.value > 1) page.value -= 1
  else await loadItems()
}

function reset() {
  query.value = ''
  materialId.value = 'all'
  status.value = 'all'
  page.value = 1
  void loadItems()
}

onMounted(() => {
  void loadMaterialOptions()
  void loadItems()
})

// 筛选条件变化时回到第一页并只发一次请求：
// 已在第一页时主动加载，否则交给 page 的 watcher 加载，避免重复请求。
watch([query, materialId, status], () => {
  if (page.value === 1) void loadItems()
  else page.value = 1
})
watch(page, () => void loadItems())
</script>

<template>
  <div>
    <PageHeader
      title="药材库存管理"
      description="按批次维护真实库存数量、库位与有效期。"
    >
      <template #action>
        <el-button v-if="canManage" type="primary" @click="openCreate">
          <Plus class="btn-icon" :size="16" :stroke-width="2.2" />
          新增库存
        </el-button>
      </template>
    </PageHeader>

    <FilterBar>
      <el-input v-model="query" placeholder="搜索批次号" clearable>
        <template #prefix>
          <Search :size="16" />
        </template>
      </el-input>

      <el-select v-model="materialId" aria-label="药材筛选">
        <el-option value="all" label="全部药材" />
        <el-option
          v-for="option in materialOptions"
          :key="option.value"
          :value="option.value"
          :label="option.label"
        />
      </el-select>

      <el-select v-model="status" aria-label="状态筛选">
        <el-option value="all" label="全部状态" />
        <el-option :value="0" label="正常" />
        <el-option :value="1" label="预警" />
        <el-option :value="2" label="缺货" />
      </el-select>

      <el-button class="filter-bar__reset" @click="reset">重置</el-button>
    </FilterBar>

    <DataTable
      :data="paged.rows"
      row-key="id"
      :loading="loading"
      empty-text="未找到匹配的库存记录"
    >
      <el-table-column label="批次号" min-width="150">
        <template #default="{ row }">
          <span class="cell-mono">{{ row.batchNo }}</span>
        </template>
      </el-table-column>
      <el-table-column prop="material" label="药材品种" min-width="150" />
      <el-table-column prop="quantity" label="库存数量" min-width="130" />
      <el-table-column prop="available" label="可用数量" min-width="110" />
      <el-table-column prop="unitPrice" label="单价" min-width="100" />
      <el-table-column prop="expiryDate" label="有效期至" min-width="130" />
      <el-table-column prop="location" label="库位" min-width="120" />
      <el-table-column label="状态" min-width="100">
        <template #default="{ row }">
          <StatusTag :tone="row.tone">{{ row.status }}</StatusTag>
        </template>
      </el-table-column>
      <el-table-column prop="updateTime" label="更新时间" min-width="160" />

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

    <el-dialog
      v-model="dialogVisible"
      :title="editingId === null ? '新增库存记录' : '编辑库存记录'"
      width="560px"
    >
      <el-form ref="formRef" :model="form" :rules="rules" label-width="100px">
        <el-form-item label="药材品种" prop="material_id">
          <el-select v-model="form.material_id" placeholder="请选择">
            <el-option
              v-for="option in materialOptions"
              :key="option.value"
              :value="option.value"
              :label="option.label"
            />
          </el-select>
        </el-form-item>
        <el-form-item label="批次号" prop="batch_no">
          <el-input v-model="form.batch_no" />
        </el-form-item>
        <el-form-item label="库存数量" prop="quantity">
          <el-input-number v-model="form.quantity" :min="0" :precision="2" />
        </el-form-item>
        <el-form-item label="可用数量">
          <el-input-number v-model="form.available_quantity" :min="0" :precision="2" />
        </el-form-item>
        <el-form-item label="单位" prop="unit">
          <el-input v-model="form.unit" placeholder="如：kg / 条 / 件" />
        </el-form-item>
        <el-form-item label="单价">
          <el-input-number v-model="form.unit_price" :min="0" :precision="2" />
        </el-form-item>
        <el-form-item label="入库日期">
          <el-date-picker v-model="form.in_date" type="date" value-format="YYYY-MM-DD" />
        </el-form-item>
        <el-form-item label="有效期至">
          <el-date-picker v-model="form.expiry_date" type="date" value-format="YYYY-MM-DD" />
        </el-form-item>
        <el-form-item label="库位">
          <el-input v-model="form.location" />
        </el-form-item>
        <el-form-item label="状态">
          <el-select v-model="form.status">
            <el-option :value="0" label="正常" />
            <el-option :value="1" label="预警" />
            <el-option :value="2" label="缺货" />
          </el-select>
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="dialogVisible = false">取消</el-button>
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
