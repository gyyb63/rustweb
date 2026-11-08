<script setup lang="ts">
import { computed, ref, onMounted, watch } from 'vue'
import { Plus, Search } from '@lucide/vue'
import DataTable from '@/components/DataTable.vue'
import FilterBar from '@/components/FilterBar.vue'
import PageHeader from '@/components/PageHeader.vue'
import PaginationBar from '@/components/PaginationBar.vue'
import StatusTag from '@/components/StatusTag.vue'
import {
  listSuppliers,
  type SupplierItem,
  type SupplierPageResponse,
} from '@/api/supplier'

const PAGE_SIZE = 10

const query = ref('')
const status = ref('all')
const page = ref(1)
const loading = ref(false)

const suppliers = ref<SupplierItem[]>([])
const total = ref(0)

const STATUS_LABEL: Record<number, string> = {
  0: '启用',
  1: '停用',
}

const STATUS_TONE: Record<number, 'emerald' | 'rose'> = {
  0: 'emerald',
  1: 'rose',
}

async function loadSuppliers() {
  loading.value = true
  try {
    const resp: SupplierPageResponse = (await listSuppliers({
      page: page.value,
      page_size: PAGE_SIZE,
      keyword: query.value.trim() || undefined,
      status: status.value === 'all' ? undefined : Number(status.value),
    })) as unknown as SupplierPageResponse
    suppliers.value = resp.list
    total.value = resp.total
  } catch {
    suppliers.value = []
    total.value = 0
  } finally {
    loading.value = false
  }
}

onMounted(() => {
  loadSuppliers()
})

const rows = computed(() => {
  return suppliers.value.map((item) => ({
    id: item.supplier_code,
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
    loadSuppliers()
  },
)

watch(
  () => query.value,
  () => {
    page.value = 1
    loadSuppliers()
  },
)

watch(
  () => status.value,
  () => {
    page.value = 1
    loadSuppliers()
  },
)

function reset() {
  query.value = ''
  status.value = 'all'
  page.value = 1
  loadSuppliers()
}
</script>

<template>
  <div>
    <PageHeader title="供应商管理" description="维护中药材采购供应商档案与资质信息。">
      <template #action>
        <el-button type="primary">
          <Plus class="btn-icon" :size="16" :stroke-width="2.2" />
          新增供应商
        </el-button>
      </template>
    </PageHeader>

    <FilterBar>
      <el-input
        v-model="query"
        placeholder="搜索供应商名称 / 编码"
        clearable
        @input="page = 1"
      >
        <template #prefix>
          <Search :size="16" />
        </template>
      </el-input>

      <el-select v-model="status" aria-label="状态筛选" @change="page = 1">
        <el-option value="all" label="全部状态" />
        <el-option value="0" label="启用" />
        <el-option value="1" label="停用" />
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

      <el-table-column label="操作" width="170" fixed="right">
        <template #default>
          <div class="row-actions">
            <el-button link type="primary">编辑</el-button>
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
