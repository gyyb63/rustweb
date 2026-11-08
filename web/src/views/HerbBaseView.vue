<script setup lang="ts">
import { computed, ref, onMounted, watch } from 'vue'
import { Plus, Search } from '@lucide/vue'
import DataTable from '@/components/DataTable.vue'
import FilterBar from '@/components/FilterBar.vue'
import PageHeader from '@/components/PageHeader.vue'
import PaginationBar from '@/components/PaginationBar.vue'
import {
  listHerbBases,
  type HerbBaseItem,
  type HerbBasePageResponse,
} from '@/api/herb_base'

const PAGE_SIZE = 10

const query = ref('')
const page = ref(1)
const loading = ref(false)

const herbBases = ref<HerbBaseItem[]>([])
const total = ref(0)

async function loadHerbBases() {
  loading.value = true
  try {
    const resp: HerbBasePageResponse = (await listHerbBases({
      page: page.value,
      page_size: PAGE_SIZE,
      keyword: query.value.trim() || undefined,
    })) as unknown as HerbBasePageResponse
    herbBases.value = resp.list
    total.value = resp.total
  } catch {
    herbBases.value = []
    total.value = 0
  } finally {
    loading.value = false
  }
}

onMounted(() => {
  loadHerbBases()
})

const rows = computed(() => {
  return herbBases.value.map((item) => ({
    id: item.material_code,
    latinName: item.latin_name || '-',
    sourcePart: item.source_part || '-',
    xing: item.xing || '-',
    wei: item.wei || '-',
    meridian: item.meridian || '-',
    efficacy: item.efficacy || '-',
    indication: item.indication || '-',
    usageDosage: item.usage_dosage || '-',
    contraindication: item.contraindication || '-',
    imageUrl: item.image_url || '-',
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
    loadHerbBases()
  },
)

watch(
  () => query.value,
  () => {
    page.value = 1
    loadHerbBases()
  },
)

function reset() {
  query.value = ''
  page.value = 1
  loadHerbBases()
}
</script>

<template>
  <div>
    <PageHeader title="药材基本信息" description="维护中药材中医特色字段，包括性味归经、功效主治、用法用量等。">
      <template #action>
        <el-button type="primary">
          <Plus class="btn-icon" :size="16" :stroke-width="2.2" />
          新增药材信息
        </el-button>
      </template>
    </PageHeader>

    <FilterBar>
      <el-input
        v-model="query"
        placeholder="搜索药材编码 / 拉丁名"
        clearable
        @input="page = 1"
      >
        <template #prefix>
          <Search :size="16" />
        </template>
      </el-input>

      <el-button class="filter-bar__reset" @click="reset">重置</el-button>
    </FilterBar>

    <DataTable :data="paged.rows" row-key="id" :loading="loading" empty-text="未找到匹配的药材信息">
      <el-table-column label="药材编码" min-width="140">
        <template #default="{ row }">
          <span class="cell-mono">{{ row.id }}</span>
        </template>
      </el-table-column>

      <el-table-column prop="latinName" label="拉丁学名" min-width="140" />
      <el-table-column prop="sourcePart" label="药用部位" min-width="120" />
      <el-table-column prop="xing" label="性" min-width="80" />
      <el-table-column prop="wei" label="味" min-width="80" />
      <el-table-column prop="meridian" label="归经" min-width="140" />
      <el-table-column prop="efficacy" label="功效" min-width="200" />
      <el-table-column prop="indication" label="主治" min-width="200" />
      <el-table-column prop="usageDosage" label="用法用量" min-width="160" />
      <el-table-column prop="contraindication" label="禁忌" min-width="200" />
      <el-table-column prop="imageUrl" label="图片URL" min-width="160" />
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
