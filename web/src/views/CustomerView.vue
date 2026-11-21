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
  createCustomer,
  deleteCustomer,
  listCustomers,
  updateCustomer,
  type CustomerItem,
  type CustomerPageResponse,
} from '@/api/customer'
import { can } from '@/utils/token'

const PAGE_SIZE = 10

const STATUS_LABEL: Record<number, string> = { 0: '启用', 1: '停用' }
const STATUS_TONE: Record<number, 'emerald' | 'rose'> = { 0: 'emerald', 1: 'rose' }

const query = ref('')
const status = ref<number | 'all'>('all')
const page = ref(1)
const loading = ref(false)

const customers = ref<CustomerItem[]>([])
const total = ref(0)

const canManage = computed(() => can('herb:manage'))

const dialogVisible = ref(false)
const editingId = ref<number | null>(null)
const saving = ref(false)
const initial = ref<Record<string, unknown>>({})

const fields: CrudField[] = [
  { key: 'customer_code', label: '客户编码', required: true },
  { key: 'customer_name', label: '客户名称', required: true },
  { key: 'contact_person', label: '联系人' },
  { key: 'phone', label: '联系电话' },
  { key: 'address', label: '地址' },
  {
    key: 'level',
    label: '等级',
    type: 'select',
    precision: 0,
    options: [
      { value: 0, label: '普通' },
      { value: 1, label: 'VIP' },
      { value: 2, label: '合作' },
    ],
  },
  { key: 'credit_limit', label: '信用额度', type: 'number' },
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
  customers.value.map((item) => ({
    id: item.customer_code,
    dbId: item.id,
    name: item.customer_name,
    contact: item.contact_person || '-',
    phone: item.phone || '-',
    address: item.address || '-',
    level: item.level,
    creditLimit: item.credit_limit,
    status: STATUS_LABEL[item.status] ?? '未知',
    statusTone: STATUS_TONE[item.status] ?? 'slate',
    createTime: item.create_time,
  })),
)

const paged = computed(() => ({ rows: rows.value, total: total.value, current: page.value }))

async function loadCustomers() {
  loading.value = true
  try {
    const resp: CustomerPageResponse = await listCustomers({
      page: page.value,
      page_size: PAGE_SIZE,
      keyword: query.value.trim() || undefined,
      status: status.value === 'all' ? undefined : status.value,
    })
    customers.value = resp.list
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
    customer_code: '',
    customer_name: '',
    contact_person: '',
    phone: '',
    address: '',
    level: 0,
    credit_limit: 0,
    status: 0,
  }
  dialogVisible.value = true
}

function openEdit(row: { dbId: number }) {
  const item = customers.value.find((entry) => entry.id === row.dbId)
  if (!item) return
  editingId.value = item.id
  initial.value = {
    customer_code: item.customer_code,
    customer_name: item.customer_name,
    contact_person: item.contact_person ?? '',
    phone: item.phone ?? '',
    address: item.address ?? '',
    level: item.level,
    credit_limit: Number(item.credit_limit),
    status: item.status,
  }
  dialogVisible.value = true
}

async function save(value: Record<string, unknown>) {
  saving.value = true
  try {
    const payload = {
      customer_name: String(value.customer_name ?? ''),
      contact_person: String(value.contact_person ?? ''),
      phone: String(value.phone ?? ''),
      address: String(value.address ?? ''),
      level: Number(value.level ?? 0),
      credit_limit: Number(value.credit_limit ?? 0),
      status: Number(value.status ?? 0),
    }
    if (editingId.value === null) {
      await createCustomer({ customer_code: String(value.customer_code ?? ''), ...payload })
      ElMessage.success('客户已创建')
    } else {
      await updateCustomer(editingId.value, payload)
      ElMessage.success('客户已更新')
    }
    dialogVisible.value = false
    await loadCustomers()
  } finally {
    saving.value = false
  }
}

async function remove(row: { dbId: number; name: string }) {
  try {
    await ElMessageBox.confirm(`确认删除客户「${row.name}」？`, '删除确认', { type: 'warning' })
  } catch {
    return
  }
  await deleteCustomer(row.dbId)
  ElMessage.success('客户已删除')
  if (customers.value.length === 1 && page.value > 1) page.value -= 1
  else await loadCustomers()
}

function reset() {
  query.value = ''
  status.value = 'all'
  page.value = 1
  void loadCustomers()
}

onMounted(() => void loadCustomers())

watch([query, status], () => {
  if (page.value === 1) void loadCustomers()
  else page.value = 1
})
watch(page, () => void loadCustomers())
</script>

<template>
  <div>
    <PageHeader title="客户管理" description="维护中药材销售客户档案与信用额度信息。">
      <template #action>
        <el-button v-if="canManage" type="primary" @click="openCreate">
          <Plus class="btn-icon" :size="16" :stroke-width="2.2" />
          新增客户
        </el-button>
      </template>
    </PageHeader>

    <FilterBar>
      <el-input v-model="query" placeholder="搜索客户名称 / 编码" clearable>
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

    <DataTable :data="paged.rows" row-key="id" :loading="loading" empty-text="未找到匹配的客户">
      <el-table-column label="客户编码" min-width="140">
        <template #default="{ row }">
          <span class="cell-mono">{{ row.id }}</span>
        </template>
      </el-table-column>
      <el-table-column prop="name" label="客户名称" min-width="160" />
      <el-table-column prop="contact" label="联系人" min-width="100" />
      <el-table-column prop="phone" label="联系电话" min-width="140" />
      <el-table-column prop="address" label="地址" min-width="200" />
      <el-table-column prop="level" label="等级" min-width="80">
        <template #default="{ row }">
          <span>{{ row.level === 2 ? '合作' : row.level === 1 ? 'VIP' : '普通' }}</span>
        </template>
      </el-table-column>
      <el-table-column prop="creditLimit" label="信用额度" min-width="120">
        <template #default="{ row }">¥{{ row.creditLimit }}</template>
      </el-table-column>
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
      :title="editingId === null ? '新增客户' : '编辑客户'"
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
