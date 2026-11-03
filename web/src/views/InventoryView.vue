<script setup lang="ts">
import { computed, ref, onMounted, watch } from 'vue'
import { Plus, Search } from '@lucide/vue'
import DataTable from '@/components/DataTable.vue'
import FilterBar from '@/components/FilterBar.vue'
import PageHeader from '@/components/PageHeader.vue'
import PaginationBar from '@/components/PaginationBar.vue'
import StatusTag from '@/components/StatusTag.vue'
import type { StockStatus, TagTone } from '@/types'
import {
  listMaterials,
  listCategoryOptions,
  type MaterialItem,
  type MaterialPageResponse,
} from '@/api/material'

const PAGE_SIZE = 8

const query = ref('')
const category = ref('all')
const status = ref('all')
const page = ref(1)
const loading = ref(false)

const categoryOptions = ref<Array<{ value: number | string; label: string }>>([
  { value: 'all', label: '全部分类' },
])

const categoryMap = new Map<number, string>()

const materials = ref<MaterialItem[]>([])
const total = ref(0)

const STOCK_STATUS_TONE: Record<StockStatus, TagTone> = {
  正常: 'emerald',
  预警: 'amber',
  缺货: 'rose',
}

/** 根据后端状态码映射为库存状态标签 */
function mapStockStatus(status: number): StockStatus {
  // 后端 material.status: 0=启用/正常, 1=停用/预警
  return status === 0 ? '正常' : '预警'
}

async function loadCategoryOptions() {
  try {
    const opts = await listCategoryOptions()
    categoryOptions.value = [
      { value: 'all', label: '全部分类' },
      ...opts.map((o) => ({ value: o.id, label: o.category_name })),
    ]
    opts.forEach((o) => {
      categoryMap.set(o.id, o.category_name)
    })
  } catch {
    // 分类加载失败不阻断主流程
  }
}

async function loadMaterials() {
  loading.value = true
  try {
    const resp: MaterialPageResponse = (await listMaterials({
      page: page.value,
      page_size: PAGE_SIZE,
      keyword: query.value.trim() || undefined,
      category_id:
        category.value === 'all' ? undefined : Number(category.value),
      status: status.value === 'all' ? undefined : Number(status.value),
    })) as unknown as MaterialPageResponse
    materials.value = resp.list
    total.value = resp.total
  } catch {
    materials.value = []
    total.value = 0
  } finally {
    loading.value = false
  }
}

onMounted(() => {
  loadCategoryOptions()
  loadMaterials()
})

const rows = computed(() => {
  return materials.value.map((item) => {
    const categoryName = categoryMap.get(item.category_id) || '未分类'
    const stockStatus: StockStatus = mapStockStatus(item.status)

    return {
      id: item.material_code,
      name: item.material_name,
      category: categoryName,
      spec: item.description || '-',
      stock: item.status === 0 ? '已入库' : '已停用',
      unit: '条',
      safety: '-',
      status: stockStatus,
      lastIn: item.update_time,
    }
  })
})

const paged = computed(() => {
  return {
    rows: rows.value,
    total: total.value,
    current: page.value,
  }
})

watch(
  () => page.value,
  () => {
    loadMaterials()
  },
)

watch(
  () => query.value,
  () => {
    page.value = 1
    loadMaterials()
  },
)

watch(
  () => category.value,
  () => {
    page.value = 1
    loadMaterials()
  },
)

watch(
  () => status.value,
  () => {
    page.value = 1
    loadMaterials()
  },
)

function reset() {
  query.value = ''
  category.value = 'all'
  status.value = 'all'
  page.value = 1
  loadMaterials()
}
</script>

<template>
  <div>
    <PageHeader
      title="药材库存管理"
      description="查看并维护各药材的上架状态与分类归属。"
    >
      <template #action>
        <el-button type="primary">
          <Plus class="btn-icon" :size="16" :stroke-width="2.2" />
          新增药材
        </el-button>
      </template>
    </PageHeader>

    <FilterBar>
      <el-input
        v-model="query"
        placeholder="搜索药材名称 / 编码"
        clearable
        @input="page = 1"
      >
        <template #prefix>
          <Search :size="16" />
        </template>
      </el-input>

      <el-select
        v-model="category"
        aria-label="分类筛选"
        @change="page = 1"
      >
        <el-option
          v-for="option in categoryOptions"
          :key="option.value"
          :label="option.label"
          :value="option.value"
        />
      </el-select>

      <el-select
        v-model="status"
        aria-label="状态筛选"
        @change="page = 1"
      >
        <el-option value="all" label="全部状态" />
        <el-option value="0" label="正常" />
        <el-option value="1" label="预警" />
      </el-select>

      <el-button class="filter-bar__reset" @click="reset">重置</el-button>
    </FilterBar>

    <DataTable
      :data="paged.rows"
      row-key="id"
      :loading="loading"
      empty-text="未找到匹配的药材"
    >
      <el-table-column label="药材编码" min-width="140">
        <template #default="{ row }">
          <span class="cell-mono">{{ row.id }}</span>
        </template>
      </el-table-column>

      <el-table-column prop="name" label="药材名称" min-width="140" />
      <el-table-column prop="category" label="分类" min-width="140" />
      <el-table-column prop="spec" label="规格 / 描述" min-width="160" />

      <el-table-column label="上架状态" min-width="110">
        <template #default="{ row }">
          <span class="cell-mono">{{ row.stock }}</span>
        </template>
      </el-table-column>

      <el-table-column label="状态" min-width="100">
        <template #default="{ row }">
          <StatusTag :tone="STOCK_STATUS_TONE[row.status as StockStatus]">{{ row.status }}</StatusTag>
        </template>
      </el-table-column>

      <el-table-column prop="lastIn" label="更新时间" min-width="160" />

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
