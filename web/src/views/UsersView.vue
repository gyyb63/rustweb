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
  ROLE_OPTIONS,
  ROLE_TONE,
  USER_ROWS,
  USER_STATUS_OPTIONS,
  USER_STATUS_TONE,
} from '@/data/users'
import type { UserRole, UserStatus } from '@/types'
import { paginate } from '@/utils/paginate'

const query = ref('')
const role = ref('all')
const status = ref('all')
const page = ref(1)

const filtered = computed(() => {
  const keyword = query.value.trim().toLowerCase()

  return USER_ROWS.filter((row) => {
    const matchKeyword =
      !keyword ||
      row.name.toLowerCase().includes(keyword) ||
      row.account.toLowerCase().includes(keyword) ||
      row.phone.includes(keyword)
    const matchRole = role.value === 'all' || row.role === role.value
    const matchStatus = status.value === 'all' || row.status === status.value

    return matchKeyword && matchRole && matchStatus
  })
})

const paged = computed(() => paginate(filtered.value, page.value, PAGE_SIZE))

function reset() {
  query.value = ''
  role.value = 'all'
  status.value = 'all'
  page.value = 1
}
</script>

<template>
  <div>
    <PageHeader title="用户管理" description="管理后台账号、角色权限与启用状态。">
      <template #action>
        <el-tag type="warning" effect="plain">演示数据</el-tag>
        <el-button type="primary" disabled>
          <Plus class="btn-icon" :size="16" :stroke-width="2.2" />
          新增用户
        </el-button>
      </template>
    </PageHeader>

    <FilterBar>
      <el-input
        v-model="query"
        placeholder="搜索姓名 / 账号 / 手机号"
        clearable
        @input="page = 1"
      >
        <template #prefix>
          <Search :size="16" />
        </template>
      </el-input>

      <el-select v-model="role" aria-label="角色筛选" @change="page = 1">
        <el-option
          v-for="option in ROLE_OPTIONS"
          :key="option.value"
          :label="option.label"
          :value="option.value"
        />
      </el-select>

      <el-select v-model="status" aria-label="状态筛选" @change="page = 1">
        <el-option
          v-for="option in USER_STATUS_OPTIONS"
          :key="option.value"
          :label="option.label"
          :value="option.value"
        />
      </el-select>

      <el-button class="filter-bar__reset" @click="reset">重置</el-button>
    </FilterBar>

    <DataTable :data="paged.rows" row-key="account" empty-text="未找到匹配的用户">
      <el-table-column label="用户" min-width="150">
        <template #default="{ row }">
          <div class="user-cell">
            <span class="user-cell__avatar">{{ row.name.slice(0, 1) }}</span>
            <span class="user-cell__name">{{ row.name }}</span>
          </div>
        </template>
      </el-table-column>

      <el-table-column label="账号" min-width="120">
        <template #default="{ row }">
          <span class="cell-mono">{{ row.account }}</span>
        </template>
      </el-table-column>

      <el-table-column prop="phone" label="手机号" min-width="120" />

      <el-table-column label="角色" min-width="110">
        <template #default="{ row }">
          <StatusTag :tone="ROLE_TONE[row.role as UserRole]">{{ row.role }}</StatusTag>
        </template>
      </el-table-column>

      <el-table-column prop="store" label="所属门店" min-width="110" />

      <el-table-column label="状态" min-width="100">
        <template #default="{ row }">
          <StatusTag :tone="USER_STATUS_TONE[row.status as UserStatus]">{{ row.status }}</StatusTag>
        </template>
      </el-table-column>

      <el-table-column prop="lastLogin" label="最近登录" min-width="140" />

      <el-table-column label="操作" width="200" fixed="right">
        <template #default="{ row }">
          <div class="row-actions">
            <el-button link type="primary" disabled>编辑</el-button>
            <el-button link type="primary" disabled>重置密码</el-button>
            <el-button link class="row-actions__danger" disabled>
              {{ row.status === '启用' ? '停用' : '启用' }}
            </el-button>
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
.user-cell {
  display: flex;
  align-items: center;
  gap: 12px;
}

.user-cell__avatar {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 32px;
  height: 32px;
  border-radius: 50%;
  background: var(--bc-brand-gradient);
  font-size: 12px;
  font-weight: 600;
  color: #ffffff;
}

.user-cell__name {
  font-weight: 500;
  color: var(--bc-text);
}

.btn-icon {
  width: 16px;
  height: 16px;
  margin-right: 8px;
}
</style>