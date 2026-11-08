<script setup lang="ts">
import { computed, ref, onMounted, watch } from 'vue'
import { Plus, Search } from '@lucide/vue'
import DataTable from '@/components/DataTable.vue'
import FilterBar from '@/components/FilterBar.vue'
import PageHeader from '@/components/PageHeader.vue'
import PaginationBar from '@/components/PaginationBar.vue'
import StatusTag from '@/components/StatusTag.vue'
import {
  listQualityInspections,
  type QualityInspectionItem,
  type QualityInspectionPageResponse,
} from '@/api/quality'

const PAGE_SIZE = 10

const query = ref('')
const qualified = ref('all')
const page = ref(1)
const loading = ref(false)

const inspections = ref<QualityInspectionItem[]>([])
const total = ref(0)

const QUALIFIED_LABEL: Record<number, string> = {
  0: '不合格',
  1: '合格',
}

const QUALIFIED_TONE: Record<number, 'rose' | 'emerald'> = {
  0: 'rose',
  1: 'emerald',
}

async function loadInspections() {
  loading.value = true
  try {
    const resp: QualityInspectionPageResponse = (await listQualityInspections({
      page: page.value,
      page_size: PAGE_SIZE,
      batch_no: query.value.trim() || undefined,
      qualified: qualified.value === 'all' ? undefined : Number(qualified.value),
    })) as unknown as QualityInspectionPageResponse
    inspections.value = resp.list
    total.value = resp.total
  } catch {
    inspections.value = []
    total.value = 0
  } finally {
    loading.value = false
  }
}

onMounted(() => {
  loadInspections()
})

const rows = computed(() => {
  return inspections.value.map((item) => ({
    id: item.inspection_code,
    materialId: item.material_id,
    batchNo: item.batch_no,
    inspectionItem: item.inspection_item,
    result: item.result || '-',
    qualified: QUALIFIED_LABEL[item.qualified] ?? '未知',
    qualifiedTone: QUALIFIED_TONE[item.qualified] ?? 'slate',
    inspector: item.inspector || '-',
    inspectionDate: item.inspection_date || '-',
    certificateNo: item.certificate_no || '-',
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
    loadInspections()
  },
)

watch(
  () => query.value,
  () => {
    page.value = 1
    loadInspections()
  },
)

watch(
  () => qualified.value,
  () => {
    page.value = 1
    loadInspections()
  },
)

function reset() {
  query.value = ''
  qualified.value = 'all'
  page.value = 1
  loadInspections()
}
</script>

<template>
  <div>
    <PageHeader title="质量检验管理" description="维护中药材质量检验记录，包括农残、重金属、硫磺等检验项目。">
      <template #action>
        <el-button type="primary">
          <Plus class="btn-icon" :size="16" :stroke-width="2.2" />
          新增检验记录
        </el-button>
      </template>
    </PageHeader>

    <FilterBar>
      <el-input
        v-model="query"
        placeholder="搜索检验单号 / 批次号"
        clearable
        @input="page = 1"
      >
        <template #prefix>
          <Search :size="16" />
        </template>
      </el-input>

      <el-select v-model="qualified" aria-label="是否合格筛选" @change="page = 1">
        <el-option value="all" label="全部结果" />
        <el-option value="0" label="不合格" />
        <el-option value="1" label="合格" />
      </el-select>

      <el-button class="filter-bar__reset" @click="reset">重置</el-button>
    </FilterBar>

    <DataTable :data="paged.rows" row-key="id" :loading="loading" empty-text="未找到匹配的检验记录">
      <el-table-column label="检验单号" min-width="160">
        <template #default="{ row }">
          <span class="cell-mono">{{ row.id }}</span>
        </template>
      </el-table-column>

      <el-table-column prop="materialId" label="药材ID" min-width="100" />
      <el-table-column prop="batchNo" label="批次号" min-width="140" />
      <el-table-column prop="inspectionItem" label="检验项目" min-width="140" />
      <el-table-column prop="result" label="检验结果" min-width="200" />
      <el-table-column label="是否合格" min-width="100">
        <template #default="{ row }">
          <StatusTag :tone="row.qualifiedTone">{{ row.qualified }}</StatusTag>
        </template>
      </el-table-column>
      <el-table-column prop="inspector" label="检验人" min-width="100" />
      <el-table-column prop="inspectionDate" label="检验日期" min-width="160" />
      <el-table-column prop="certificateNo" label="证书编号" min-width="140" />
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
