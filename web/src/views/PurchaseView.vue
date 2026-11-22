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
  createPurchaseOrder,
  deletePurchaseOrder,
  listPurchaseOrders,
  type PurchaseOrderItem,
  type PurchaseOrderPageResponse,
} from '@/api/purchase'
import { listSupplierOptions } from '@/api/supplier'
import { listMaterialOptions } from '@/api/material'
import { can } from '@/utils/token'

const PAGE_SIZE = 10

const STATUS_LABEL: Record<number, string> = {
  0: '待审核',
  1: '已审核',
  2: '已入库',
  3: '已取消',
}
const STATUS_TONE: Record<number, 'emerald' | 'amber' | 'rose' | 'slate'> = {
  0: 'slate',
  1: 'amber',
  2: 'emerald',
  3: 'rose',
}

const query = ref('')
const supplier = ref<number | 'all'>('all')
const status = ref<number | 'all'>('all')
const page = ref(1)
const loading = ref(false)

const orders = ref<PurchaseOrderItem[]>([])
const total = ref(0)

/** 前端仅做体验控制，后端权限中间件仍是最终防线 */
const canManage = computed(() => can('herb:manage'))

const supplierOptions = ref<Array<{ value: number; label: string }>>([])
const materialOptions = ref<Array<{ value: number; label: string }>>([])

/** 明细弹窗 */
const detailVisible = ref(false)
const detailOrder = ref<PurchaseOrderItem | null>(null)

/** 新增弹窗 */
const createVisible = ref(false)
const saving = ref(false)
const form = reactive({
  supplier_id: 0,
  purchase_date: '',
  status: 0,
  handler: '',
  remarks: '',
})
const items = reactive<
  Array<{
    material_id: number
    quantity: number
    unit: string
    unit_price: number
    batch_no: string
    production_date: string
    expiry_date: string
  }>
>([])

function newItem() {
  return {
    material_id: 0,
    quantity: 1,
    unit: 'kg',
    unit_price: 0,
    batch_no: '',
    production_date: '',
    expiry_date: '',
  }
}

async function loadOptions() {
  try {
    const [suppliers, materials] = await Promise.all([
      listSupplierOptions(),
      listMaterialOptions(),
    ])
    supplierOptions.value = suppliers.map((o) => ({
      value: o.id,
      label: `${o.supplier_code} ${o.supplier_name}`,
    }))
    materialOptions.value = materials.map((o) => ({
      value: o.id,
      label: `${o.material_code} ${o.material_name}`,
    }))
  } catch {
    // 选项加载失败不阻断主流程
  }
}

async function loadOrders() {
  loading.value = true
  try {
    const resp: PurchaseOrderPageResponse = await listPurchaseOrders({
      page: page.value,
      page_size: PAGE_SIZE,
      keyword: query.value.trim() || undefined,
      supplier_id: supplier.value === 'all' ? undefined : supplier.value,
      status: status.value === 'all' ? undefined : status.value,
    })
    orders.value = resp.list
    total.value = resp.total
  } catch {
    // 保留上一次成功的数据，错误提示由请求拦截器统一处理
  } finally {
    loading.value = false
  }
}

const rows = computed(() =>
  orders.value.map((item) => ({
    id: item.order_code,
    dbId: item.id,
    supplierId: item.supplier_name ?? `#${item.supplier_id}`,
    purchaseDate: item.purchase_date,
    totalAmount: item.total_amount,
    status: STATUS_LABEL[item.status] ?? '未知',
    statusTone: STATUS_TONE[item.status] ?? 'slate',
    handler: item.handler || '-',
    itemCount: item.items.length,
    createTime: item.create_time,
  })),
)

const paged = computed(() => ({ rows: rows.value, total: total.value, current: page.value }))

function openDetail(row: { dbId: number }) {
  detailOrder.value = orders.value.find((item) => item.id === row.dbId) ?? null
  detailVisible.value = true
}

function openCreate() {
  form.supplier_id = supplierOptions.value[0]?.value ?? 0
  form.purchase_date = new Date().toISOString().slice(0, 10)
  form.status = 0
  form.handler = ''
  form.remarks = ''
  items.splice(0, items.length, newItem())
  createVisible.value = true
}

async function save() {
  if (!form.supplier_id || !form.purchase_date || items.length === 0) {
    ElMessage.warning('请填写供应商、采购日期并至少录入一条明细')
    return
  }
  if (items.some((item) => !item.material_id || item.quantity <= 0 || item.unit_price <= 0)) {
    ElMessage.warning('请完整填写每条明细的药材、数量与单价')
    return
  }
  saving.value = true
  try {
    await createPurchaseOrder({
      supplier_id: form.supplier_id,
      purchase_date: form.purchase_date,
      status: form.status,
      handler: form.handler,
      remarks: form.remarks,
      items: items.map((item) => ({ ...item })),
    })
    ElMessage.success('采购单已创建')
    createVisible.value = false
    await loadOrders()
  } finally {
    saving.value = false
  }
}

async function remove(row: { dbId: number; id: string }) {
  try {
    await ElMessageBox.confirm(`确认删除采购单「${row.id}」？明细将一并删除。`, '删除确认', {
      type: 'warning',
    })
  } catch {
    return
  }
  await deletePurchaseOrder(row.dbId)
  ElMessage.success('采购单已删除')
  if (orders.value.length === 1 && page.value > 1) page.value -= 1
  else await loadOrders()
}

function reset() {
  query.value = ''
  supplier.value = 'all'
  status.value = 'all'
  page.value = 1
  void loadOrders()
}

onMounted(() => {
  void loadOptions()
  void loadOrders()
})

watch([query, supplier, status], () => {
  if (page.value === 1) void loadOrders()
  else page.value = 1
})
watch(page, () => void loadOrders())
</script>

<template>
  <div>
    <PageHeader title="采购订单管理" description="维护中药材采购入库订单及明细信息。">
      <template #action>
        <el-button v-if="canManage" type="primary" @click="openCreate">
          <Plus class="btn-icon" :size="16" :stroke-width="2.2" />
          新增采购单
        </el-button>
      </template>
    </PageHeader>

    <FilterBar>
      <el-input v-model="query" placeholder="搜索采购单号" clearable>
        <template #prefix>
          <Search :size="16" />
        </template>
      </el-input>
      <el-select v-model="supplier" aria-label="供应商筛选">
        <el-option value="all" label="全部供应商" />
        <el-option v-for="option in supplierOptions" :key="option.value" :value="option.value" :label="option.label" />
      </el-select>
      <el-select v-model="status" aria-label="状态筛选">
        <el-option value="all" label="全部状态" />
        <el-option :value="0" label="待审核" />
        <el-option :value="1" label="已审核" />
        <el-option :value="2" label="已入库" />
        <el-option :value="3" label="已取消" />
      </el-select>
      <el-button class="filter-bar__reset" @click="reset">重置</el-button>
    </FilterBar>

    <DataTable :data="paged.rows" row-key="id" :loading="loading" empty-text="未找到匹配的采购单">
      <el-table-column label="采购单号" min-width="160">
        <template #default="{ row }">
          <span class="cell-mono">{{ row.id }}</span>
        </template>
      </el-table-column>
      <el-table-column prop="supplierId" label="供应商" min-width="150" show-overflow-tooltip />
      <el-table-column prop="purchaseDate" label="采购日期" min-width="160" />
      <el-table-column prop="totalAmount" label="总金额" min-width="120">
        <template #default="{ row }">¥{{ row.totalAmount }}</template>
      </el-table-column>
      <el-table-column prop="itemCount" label="明细行数" min-width="100" />
      <el-table-column label="状态" min-width="100">
        <template #default="{ row }">
          <StatusTag :tone="row.statusTone">{{ row.status }}</StatusTag>
        </template>
      </el-table-column>
      <el-table-column prop="handler" label="经手人" min-width="100" />
      <el-table-column prop="createTime" label="创建时间" min-width="160" />
      <el-table-column label="操作" width="170" fixed="right">
        <template #default="{ row }">
          <div class="row-actions">
            <el-button link type="primary" @click="openDetail(row)">查看明细</el-button>
            <el-button v-if="canManage" link class="row-actions__danger" @click="remove(row)">删除</el-button>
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

    <el-dialog v-model="detailVisible" title="采购单明细" width="760px">
      <template v-if="detailOrder">
        <div class="detail-meta">
          <span>单号：<b>{{ detailOrder.order_code }}</b></span>
          <span>供应商：{{ detailOrder.supplier_name ?? `#${detailOrder.supplier_id}` }}</span>
          <span>采购日期：{{ detailOrder.purchase_date }}</span>
          <span>总金额：<b>¥{{ detailOrder.total_amount }}</b></span>
          <span>状态：{{ STATUS_LABEL[detailOrder.status] ?? '未知' }}</span>
        </div>
        <el-table :data="detailOrder.items" size="small" border>
          <el-table-column prop="material_name" label="药材名称" min-width="110" />
          <el-table-column prop="quantity" label="数量" min-width="100" />
          <el-table-column prop="unit" label="单位" min-width="80" />
          <el-table-column prop="unit_price" label="单价" min-width="100" />
          <el-table-column prop="total_price" label="小计" min-width="110" />
          <el-table-column prop="batch_no" label="批次号" min-width="120" />
          <el-table-column prop="expiry_date" label="有效期" min-width="120" />
        </el-table>
      </template>
      <template #footer>
        <el-button @click="detailVisible = false">关闭</el-button>
      </template>
    </el-dialog>

    <el-dialog v-model="createVisible" title="新增采购单" width="800px">
      <el-form label-width="90px">
        <div class="form-grid">
          <el-form-item label="供应商">
            <el-select v-model="form.supplier_id" placeholder="请选择供应商">
              <el-option v-for="option in supplierOptions" :key="option.value" :value="option.value" :label="option.label" />
            </el-select>
          </el-form-item>
          <el-form-item label="采购日期">
            <el-date-picker v-model="form.purchase_date" type="date" value-format="YYYY-MM-DD" placeholder="选择日期" />
          </el-form-item>
          <el-form-item label="经手人">
            <el-input v-model="form.handler" />
          </el-form-item>
          <el-form-item label="状态">
            <el-select v-model="form.status">
              <el-option :value="0" label="待审核" />
              <el-option :value="1" label="已审核" />
              <el-option :value="2" label="已入库" />
              <el-option :value="3" label="已取消" />
            </el-select>
          </el-form-item>
        </div>
        <el-form-item label="备注">
          <el-input v-model="form.remarks" />
        </el-form-item>
      </el-form>
      <div class="items-header">
        <span>采购明细</span>
        <el-button size="small" @click="items.push(newItem())">添加一行</el-button>
      </div>
      <el-table :data="items" size="small" border>
        <el-table-column label="药材" min-width="180">
          <template #default="{ row }">
            <el-select v-model="row.material_id" filterable placeholder="选择药材">
              <el-option v-for="option in materialOptions" :key="option.value" :value="option.value" :label="option.label" />
            </el-select>
          </template>
        </el-table-column>
        <el-table-column label="数量" min-width="110">
          <template #default="{ row }"><el-input-number v-model="row.quantity" :min="0" :precision="2" :controls="false" /></template>
        </el-table-column>
        <el-table-column label="单位" min-width="80">
          <template #default="{ row }"><el-input v-model="row.unit" /></template>
        </el-table-column>
        <el-table-column label="单价" min-width="110">
          <template #default="{ row }"><el-input-number v-model="row.unit_price" :min="0" :precision="2" :controls="false" /></template>
        </el-table-column>
        <el-table-column label="批次号" min-width="120">
          <template #default="{ row }"><el-input v-model="row.batch_no" /></template>
        </el-table-column>
        <el-table-column label="操作" width="70">
          <template #default="{ $index }">
            <el-button link class="row-actions__danger" :disabled="items.length === 1" @click="items.splice($index, 1)">移除</el-button>
          </template>
        </el-table-column>
      </el-table>
      <template #footer>
        <el-button @click="createVisible = false">取消</el-button>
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

.detail-meta {
  display: flex;
  flex-wrap: wrap;
  gap: 8px 24px;
  margin-bottom: 16px;
  font-size: 13px;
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
