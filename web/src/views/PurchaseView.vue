<script setup lang="ts">
import { computed, ref, onMounted, watch } from 'vue'
import { Plus, Search } from '@lucide/vue'
import DataTable from '@/components/DataTable.vue'
import FilterBar from '@/components/FilterBar.vue'
import PageHeader from '@/components/PageHeader.vue'
import PaginationBar from '@/components/PaginationBar.vue'
import StatusTag from '@/components/StatusTag.vue'
import {
  listPurchaseOrders,
  type PurchaseOrderItem,
  type PurchaseOrderPageResponse,
} from '@/api/purchase'
import { listSupplierOptions } from '@/api/supplier'

const PAGE_SIZE = 10

const query = ref('')
const supplier = ref('all')
const status = ref('all')
const page = ref(1)
const loading = ref(false)

const supplierOptions = ref<Array<{ value: number | string; label: string }>>([
  { value: 'all', label: '全部供应商' },
])

const orders = ref<PurchaseOrderItem[]>([])
const total = ref(0)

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

async function loadSupplierOptions() {
  try {
    const opts = await listSupplierOptions()
    supplierOptions.value = [
      { value: 'all', label: '全部供应商' },
      ...opts.map((o: { id: number; supplier_code: string; supplier_name: string }) => ({ value: o.id, label: `${o.supplier_code} ${o.supplier_name}` })),
    ]
  } catch {
    // 选项加载失败不阻断主流程
  }
}

async function loadOrders() {
  loading.value = true
  try {
    const resp: PurchaseOrderPageResponse = (await listPurchaseOrders({
      page: page.value,
      page_size: PAGE_SIZE,
      keyword: query.value.trim() || undefined,
      supplier_id:
        supplier.value === 'all' ? undefined : Number(supplier.value),
      status: status.value === 'all' ? undefined : Number(status.value),
    })) as unknown as PurchaseOrderPageResponse
    orders.value = resp.list
    total.value = resp.total
  } catch {
    orders.value = []
    total.value = 0
  } finally {
    loading.value = false
  }
}

onMounted(() => {
  loadSupplierOptions()
  loadOrders()
})

const rows = computed(() => {
  return orders.value.map((item) => ({
    id: item.order_code,
    supplierId: item.supplier_id,
    purchaseDate: item.purchase_date,
    totalAmount: item.total_amount,
    status: STATUS_LABEL[item.status] ?? '未知',
    statusTone: STATUS_TONE[item.status] ?? 'slate',
    handler: item.handler || '-',
    remarks: item.remarks || '-',
    itemCount: item.items.length,
    createTime: item.create_time,
  }))
})

const paged = computed(() => ({
  rows: rows.value,
  total: total.value,
  current: page.value,
}))

watch(
  () => page.value,
  () => {
    loadOrders()
  },
)

watch(
  () => query.value,
  () => {
    page.value = 1
    loadOrders()
  },
)

watch(
  () => supplier.value,
  () => {
    page.value = 1
    loadOrders()
  },
)

watch(
  () => status.value,
  () => {
    page.value = 1
    loadOrders()
  },
)

function reset() {
  query.value = ''
  supplier.value = 'all'
  status.value = 'all'
  page.value = 1
  loadOrders()
}
</script>

<template>
  <div>
    <PageHeader title="采购订单管理" description="维护中药材采购入库订单及明细信息。">
      <template #action>
        <el-button type="primary">
          <Plus class="btn-icon" :size="16" :stroke-width="2.2" />
          新增采购单
        </el-button>
      </template>
    </PageHeader>

    <FilterBar>
      <el-input
        v-model="query"
        placeholder="搜索采购单号"
        clearable
        @input="page = 1"
      >
        <template #prefix>
          <Search :size="16" />
        </template>
      </el-input>

      <el-select v-model="supplier" aria-label="供应商筛选" @change="page = 1">
        <el-option
          v-for="option in supplierOptions"
          :key="option.value"
          :label="option.label"
          :value="option.value"
        />
      </el-select>

      <el-select v-model="status" aria-label="状态筛选" @change="page = 1">
        <el-option value="all" label="全部状态" />
        <el-option value="0" label="待审核" />
        <el-option value="1" label="已审核" />
        <el-option value="2" label="已入库" />
        <el-option value="3" label="已取消" />
      </el-select>

      <el-button class="filter-bar__reset" @click="reset">重置</el-button>
    </FilterBar>

    <DataTable :data="paged.rows" row-key="id" :loading="loading" empty-text="未找到匹配的采购单">
      <el-table-column label="采购单号" min-width="160">
        <template #default="{ row }">
          <span class="cell-mono">{{ row.id }}</span>
        </template>
      </el-table-column>

      <el-table-column prop="supplierId" label="供应商ID" min-width="100" />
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
        <template #default>
          <div class="row-actions">
            <el-button link type="primary">查看明细</el-button>
            <el-button link class="row-actions__danger">删除</el-button>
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

.row-actions .el-button.is-link:hover {
  opacity: 0.85;
}

.row-actions__danger.el-button.is-link {
  color: #94a3b8;
}

.row-actions__danger.el-button.is-link:hover {
  color: #fb7185;
}
</style>
