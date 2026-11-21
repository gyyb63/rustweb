<script setup lang="ts">
import { computed, ref } from 'vue'
import { Plus, Search } from '@lucide/vue'
import DataTable from '@/components/DataTable.vue'
import FilterBar from '@/components/FilterBar.vue'
import PageHeader from '@/components/PageHeader.vue'
import PaginationBar from '@/components/PaginationBar.vue'
import StatusTag from '@/components/StatusTag.vue'
import {
  PAGE_SIZE,
  PRESCRIPTION_ROWS,
  PRESCRIPTION_STATUS_OPTIONS,
  PRESCRIPTION_STATUS_TONE,
  TIME_RANGE_OPTIONS,
} from '@/data/prescription'
import type { PrescriptionStatus } from '@/types'
import { paginate } from '@/utils/paginate'

const query = ref('')
const status = ref('all')
const range = ref('all')
const page = ref(1)

const filtered = computed(() => {
  const keyword = query.value.trim().toLowerCase()

  return PRESCRIPTION_ROWS.filter((row) => {
    const matchKeyword =
      !keyword ||
      row.patient.toLowerCase().includes(keyword) ||
      row.id.toLowerCase().includes(keyword)
    const matchStatus = status.value === 'all' || row.status === status.value

    return matchKeyword && matchStatus
  })
})

const paged = computed(() => paginate(filtered.value, page.value, PAGE_SIZE))

function reset() {
  query.value = ''
  status.value = 'all'
  range.value = 'all'
  page.value = 1
}
</script>

<template>
  <div>
    <PageHeader
      title="处方调剂管理"
      description="跟踪处方从开方到调剂完成的处理进度与药师分配。"
    >
      <template #action>
        <el-tag type="warning" effect="plain">演示数据</el-tag>
        <el-button type="primary" disabled>
          <Plus class="btn-icon" :size="16" :stroke-width="2.2" />
          新建调剂单
        </el-button>
      </template>
    </PageHeader>

    <FilterBar>
      <el-input
        v-model="query"
        placeholder="搜索处方编号 / 患者姓名"
        clearable
        @input="page = 1"
      >
        <template #prefix>
          <Search :size="16" />
        </template>
      </el-input>

      <el-select
        v-model="status"
        aria-label="状态筛选"
        @change="page = 1"
      >
        <el-option
          v-for="option in PRESCRIPTION_STATUS_OPTIONS"
          :key="option.value"
          :label="option.label"
          :value="option.value"
        />
      </el-select>

      <el-select
        v-model="range"
        aria-label="时间范围"
        @change="page = 1"
      >
        <el-option
          v-for="option in TIME_RANGE_OPTIONS"
          :key="option.value"
          :label="option.label"
          :value="option.value"
        />
      </el-select>

      <el-button class="filter-bar__reset" @click="reset">重置</el-button>
    </FilterBar>

    <DataTable :data="paged.rows" row-key="id" empty-text="未找到匹配的处方">
      <el-table-column label="处方编号" min-width="150">
        <template #default="{ row }">
          <span class="cell-mono">{{ row.id }}</span>
        </template>
      </el-table-column>

      <el-table-column prop="patient" label="患者姓名" min-width="110" />

      <el-table-column label="药味数" min-width="90">
        <template #default="{ row }">
          <span class="cell-muted">{{ row.herbs }} 味</span>
        </template>
      </el-table-column>

      <el-table-column label="处方金额" min-width="110">
        <template #default="{ row }">
          <span class="cell-strong">¥{{ row.amount.toFixed(2) }}</span>
        </template>
      </el-table-column>

      <el-table-column prop="doctor" label="开方医生" min-width="110" />
      <el-table-column prop="pharmacist" label="调剂药师" min-width="110" />

      <el-table-column label="状态" min-width="100">
        <template #default="{ row }">
          <StatusTag :tone="PRESCRIPTION_STATUS_TONE[row.status as PrescriptionStatus]">
            {{ row.status }}
          </StatusTag>
        </template>
      </el-table-column>

      <el-table-column prop="createdAt" label="开方时间" min-width="140" />

      <el-table-column label="操作" width="160" fixed="right">
        <template #default="{ row }">
          <div class="row-actions">
            <el-button link type="primary" disabled>
              {{ row.status === '待调剂' ? '开始调剂' : '查看详情' }}
            </el-button>
            <el-button link class="row-actions__danger" disabled>打印</el-button>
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
.cell-strong {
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
</style>