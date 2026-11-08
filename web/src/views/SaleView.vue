<script setup lang="ts">
import { computed, ref, onMounted, watch } from 'vue'
import { Plus, Search } from '@lucide/vue'
import DataTable from '@/components/DataTable.vue'
import FilterBar from '@/components/FilterBar.vue'
import PageHeader from '@/components/PageHeader.vue'
import PaginationBar from '@/components/PaginationBar.vue'
import StatusTag from '@/components/StatusTag.vue'
import {
  listSaleOrders,
  type SaleOrderItem,
  type SaleOrderPageResponse,
} from '@/api/sale'
import { listCustomerOptions } from '@/api/customer'

const PAGE_SIZE = 10

const query = ref('')
const customer = ref('all')
const status = ref('all')
const page = ref(1)
const loading = ref(false)

const customerOptions = ref<Array<{ value: number | string; label: string }>>([
  { value: 'all', label: '全部客户' },
])

const orders = ref<SaleOrderItem[]>([])
const total = ref(0)

const STATUS_LABEL: Record<number, string> = {
  0: '待出库',
  1: '已出库',
  2: '已取消',
}

const STATUS_TONE: Record<number, 'emerald' | 'amber' | 'rose'> = {
  0: 'amber',
  1: 'emerald',
  2: 'rose',
}

async function loadCustomerOptions() {
  try {
    const opts = await listCustomerOptions()
    customerOptions.value = [
      { value: 'all', label: '全部客户' },
      ...opts.map((o: { id: number; customer_code: string; customer_name: string }) => ({ value: o.id, label: `${o.customer_code} ${o.customer_name}` })),
    ]
  } catch {
    // 选项加载失败不阻断主流程
  }
}

async function loadOrders() {
  loading.value = true
  try {
    const resp: SaleOrderPageResponse = (await listSaleOrders({
      page: page.value,
      page_size: PAGE_SIZE,
      keyword: query.value.trim() || undefined,
      customer_id:
        customer.value === 'all' ? undefined : Number(customer.value),
      status: status.value === 'all' ? undefined : Number(status.value),
    })) as unknown as SaleOrderPageResponse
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
  loadCustomerOptions()
  loadOrders()
})

const rows = computed(() => {
  return orders.value.map((item) => ({
    id: item.order_code,
    customerId: item.customer_id,
    saleDate: item.sale_date,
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
  () => customer.value,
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
  customer.value = 'all'
  status.value = 'all'
  page.value = 1
  loadOrders()
}
</script>

<template>
  <div>
    <PageHeader title="销售订单管理" description="维护中药材销售出库订单及明细信息。">
      <template #action>
        <el-button type="primary">
          <Plus class="btn-icon" :size="16" :stroke-width="2.2" />
          新增销售单
        </el-button>
      </template>
    </PageHeader>

    <FilterBar>
      <el-input
        v-model="query"
        placeholder="搜索销售单号"
        clearable
        @input="page = 1"
      >
        <template #prefix>
          <Search :size="16" />
        </template>
      </el-input>

      <el-select v-model="customer" aria-label="客户筛选" @change="page = 1">
        <el-option
          v-for="option in customerOptions"
          :key="option.value"
          :label="option.label"
          :value="option.value"
        />
      </el-select>

      <el-select v-model="status" aria-label="状态筛选" @change="page = 1">
        <el-option value="all" label="全部状态" />
        <el-option value="0" label="待出库" />
        <el-option value="1" label="已出库" />
        <el-option value="2" label="已取消" />
      </el-select>

      <el-button class="filter-bar__reset" @click="reset">重置</el-button>
    </FilterBar>

    <DataTable :data="paged.rows" row-key="id" :loading="loading" empty-text="未找到匹配的销售单">
      <el-table-column label="销售单号" min-width="160">
        <template #default="{ row }">
          <span class="cell-mono">{{ row.id }}</span>
        </template>
      </el-table-column>

      <el-table-column prop="customerId" label="客户ID" min-width="100" />
      <el-table-column prop="saleDate" label="销售日期" min-width="160" />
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
