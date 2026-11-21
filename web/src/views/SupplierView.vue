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
  createSupplier,
  deleteSupplier,
  listSuppliers,
  updateSupplier,
  type SupplierItem,
  type SupplierPageResponse,
} from '@/api/supplier'
import { can } from '@/utils/token'

const PAGE_SIZE = 10

const STATUS_LABEL: Record<number, string> = { 0: '启用', 1: '停用' }
const STATUS_TONE: Record<number, 'emerald' | 'rose'> = { 0: 'emerald', 1: 'rose' }

const query = ref('')
const status = ref<number | 'all'>('all')
const page = ref(1)
const loading = ref(false)

const suppliers = ref<SupplierItem[]>([])
const total = ref(0)

/** 是否拥有写权限（前端仅做体验控制，后端仍会校验） */
const canManage = computed(() => can('herb:manage'))

/** 新增/编辑弹窗 */
const dialogVisible = ref(false)
const editingId = ref<number | null>(null)
const saving = ref(false)
const initial = ref<Record<string, unknown>>({})

const fields: CrudField[] = [
  { key: 'supplier_code', label: '供应商编码', required: true },
  { key: 'supplier_name', label: '供应商名称', required: true },
  { key: 'contact_person', label: '联系人' },
  { key: 'phone', label: '联系电话' },
  { key: 'address', label: '地址' },
  { key: 'qualification', label: '资质证书' },
  {
    key: 'level',
    label: '等级',
    type: 'select',
    precision: 0,
    options: [
      { value: 0, label: '普通' },
      { value: 1, label: '重点' },
      { value: 2, label: '战略' },
    ],
  },
  { key: 'credit_score', label: '信用评分', type: 'number', precision: 0 },
  {
    key: 'status',
    label: '状态',
    type: 'select',
    options: [
      { value: 0, label: '启用' },
      { value: 1, label: '停用' },
    ],
  },
]

const rows = computed(() =>
  suppliers.value.map((item) => ({
    id: item.supplier_code,
    dbId: item.id,
    name: item.supplier_name,
    contact: item.contact_person || '-',
    phone: item.phone || '-',
    address: item.address || '-',
    qualification: item.qualification || '-',
    level: item.level,
    creditScore: item.credit_score,
    status: STATUS_LABEL[item.status] ?? '未知',
    statusTone: STATUS_TONE[item.status] ?? 'slate',
    createTime: item.create_time,
  })),
)

const paged = computed(() => ({ rows: rows.value, total: total.value, current: page.value }))

async function loadSuppliers() {
  loading.value = true
  try {
    const resp: SupplierPageResponse = await listSuppliers({
      page: page.value,
      page_size: PAGE_SIZE,
      keyword: query.value.trim() || undefined,
      status: status.value === 'all' ? undefined : status.value,
    })
    suppliers.value = resp.list
    total.value = resp.total
  } catch {
    // 保留上一次成功的数据，错误提示由请求拦截器统一处理
  } finally {
    loading.value = false
  }
}

function openCreate() {
  editingId.value = null
  initial.value = {
    supplier_code: '',
    supplier_name: '',
    contact_person: '',
    phone: '',
    address: '',
    qualification: '',
    level: 0,
    credit_score: 0,
    status: 0,
  }
  dialogVisible.value = true
}

function openEdit(row: { dbId: number }) {
  const item = suppliers.value.find((entry) => entry.id === row.dbId)
  if (!item) return
  editingId.value = item.id
  initial.value = {
    supplier_code: item.supplier_code,
    supplier_name: item.supplier_name,
    contact_person: item.contact_person ?? '',
    phone: item.phone ?? '',
    address: item.address ?? '',
    qualification: item.qualification ?? '',
    level: item.level,
    credit_score: item.credit_score,
    status: item.status,
  }
  dialogVisible.value = true
}

async function save(value: Record<string, unknown>) {
  saving.value = true
  try {
    const payload = {
      supplier_name: String(value.supplier_name ?? ''),
      contact_person: String(value.contact_person ?? ''),
      phone: String(value.phone ?? ''),
      address: String(value.address ?? ''),
      qualification: String(value.qualification ?? ''),
      level: Number(value.level ?? 0),
      credit_score: Number(value.credit_score ?? 0),
      status: Number(value.status ?? 0),
    }
    if (editingId.value === null) {
      await createSupplier({ supplier_code: String(value.supplier_code ?? ''), ...payload })
      ElMessage.success('供应商已创建')
    } else {
      await updateSupplier(editingId.value, payload)
      ElMessage.success('供应商已更新')
    }
    dialogVisible.value = false
    await loadSuppliers()
  } finally {
    saving.value = false
  }
}

async function remove(row: { dbId: number; name: string }) {
  try {
    await ElMessageBox.confirm(`确认删除供应商「${row.name}」？`, '删除确认', { type: 'warning' })
  } catch {
    return
  }
  await deleteSupplier(row.dbId)
  ElMessage.success('供应商已删除')
  if (suppliers.value.length === 1 && page.value > 1) page.value -= 1
  else await loadSuppliers()
}

function reset() {
  query.value = ''
  status.value = 'all'
  page.value = 1
  void loadSuppliers()
}

onMounted(() => void loadSuppliers())

// 筛选变化只触发一次请求：已在第一页时主动加载，否则交给 page 的 watcher
watch([query, status], () => {
  if (page.value === 1) void loadSuppliers()
  else page.value = 1
})
watch(page, () => void loadSuppliers())
</script>

<template>
  <div>
    <PageHeader title="供应商管理" description="维护中药材采购供应商档案与资质信息。">
      <template #action>
        <el-button v-if="canManage" type="primary" @click="openCreate">
          <Plus class="btn-icon" :size="16" :stroke-width="2.2" />
          新增供应商
        </el-button>
      </template>
    </PageHeader>

    <FilterBar>
      <el-input v-model="query" placeholder="搜索供应商名称 / 编码" clearable>
        <template #prefix>
          <Search :size="16" />
        </template>
      </el-input>
      <el-select v-model="status" aria-label="状态筛选">
        <el-option value="all" label="全部状态" />
        <el-option :value="0" label="启用" />
        <el-option :value="1" label="停用" />
      </el-select>
      <el-button class="filter-bar__reset" @click="reset">重置</el-button>
    </FilterBar>

    <DataTable :data="paged.rows" row-key="id" :loading="loading" empty-text="未找到匹配的供应商">
      <el-table-column label="供应商编码" min-width="140">
        <template #default="{ row }">
          <span class="cell-mono">{{ row.id }}</span>
        </template>
      </el-table-column>
      <el-table-column prop="name" label="供应商名称" min-width="160" />
      <el-table-column prop="contact" label="联系人" min-width="100" />
      <el-table-column prop="phone" label="联系电话" min-width="140" />
      <el-table-column prop="address" label="地址" min-width="200" />
      <el-table-column prop="qualification" label="资质证书" min-width="160" />
      <el-table-column prop="level" label="等级" min-width="80">
        <template #default="{ row }">
          <span>{{ row.level === 2 ? '战略' : row.level === 1 ? '重点' : '普通' }}</span>
        </template>
      </el-table-column>
      <el-table-column prop="creditScore" label="信用评分" min-width="100" />
      <el-table-column label="状态" min-width="100">
        <template #default="{ row }">
          <StatusTag :tone="row.statusTone">{{ row.status }}</StatusTag>
        </template>
      </el-table-column>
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
      :title="editingId === null ? '新增供应商' : '编辑供应商'"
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
