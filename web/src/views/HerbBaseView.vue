<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { Plus, Search } from '@lucide/vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import DataTable from '@/components/DataTable.vue'
import FilterBar from '@/components/FilterBar.vue'
import PageHeader from '@/components/PageHeader.vue'
import PaginationBar from '@/components/PaginationBar.vue'
import CrudDialog, { type CrudField } from '@/components/CrudDialog.vue'
import {
  createHerbBase,
  deleteHerbBase,
  listHerbBases,
  updateHerbBase,
  type HerbBaseItem,
  type HerbBasePageResponse,
} from '@/api/herb_base'
import { can } from '@/utils/token'

const PAGE_SIZE = 10

const query = ref('')
const page = ref(1)
const loading = ref(false)

const herbBases = ref<HerbBaseItem[]>([])
const total = ref(0)

/** 前端仅做体验控制，后端权限中间件仍是最终防线 */
const canManage = computed(() => can('herb:manage'))

const dialogVisible = ref(false)
const editingId = ref<number | null>(null)
const saving = ref(false)
const initial = ref<Record<string, unknown>>({})

/** 药材编码创建后不可修改，编辑时从字段列表中移除 */
const fields = computed<CrudField[]>(() => {
  const base: CrudField[] = [
    { key: 'latin_name', label: '拉丁学名' },
    { key: 'source_part', label: '药用部位' },
    { key: 'xing', label: '性' },
    { key: 'wei', label: '味' },
    { key: 'meridian', label: '归经' },
    { key: 'efficacy', label: '功效' },
    { key: 'indication', label: '主治' },
    { key: 'usage_dosage', label: '用法用量' },
    { key: 'contraindication', label: '禁忌' },
    { key: 'image_url', label: '图片URL' },
  ]
  if (editingId.value === null) {
    return [{ key: 'material_code', label: '药材编码', required: true }, ...base]
  }
  return base
})

async function loadHerbBases() {
  loading.value = true
  try {
    const resp: HerbBasePageResponse = await listHerbBases({
      page: page.value,
      page_size: PAGE_SIZE,
      keyword: query.value.trim() || undefined,
    })
    herbBases.value = resp.list
    total.value = resp.total
  } catch {
    // 保留上一次成功的数据，错误提示由请求拦截器统一处理
  } finally {
    loading.value = false
  }
}

const rows = computed(() =>
  herbBases.value.map((item) => ({
    id: item.material_code,
    dbId: item.id,
    materialName: item.material_name || '-',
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
  })),
)

const paged = computed(() => ({ rows: rows.value, total: total.value, current: page.value }))

function openCreate() {
  editingId.value = null
  initial.value = {
    material_code: '',
    latin_name: '',
    source_part: '',
    xing: '',
    wei: '',
    meridian: '',
    efficacy: '',
    indication: '',
    usage_dosage: '',
    contraindication: '',
    image_url: '',
  }
  dialogVisible.value = true
}

function openEdit(row: { dbId: number }) {
  const item = herbBases.value.find((entry) => entry.id === row.dbId)
  if (!item) return
  editingId.value = item.id
  initial.value = {
    latin_name: item.latin_name ?? '',
    source_part: item.source_part ?? '',
    xing: item.xing ?? '',
    wei: item.wei ?? '',
    meridian: item.meridian ?? '',
    efficacy: item.efficacy ?? '',
    indication: item.indication ?? '',
    usage_dosage: item.usage_dosage ?? '',
    contraindication: item.contraindication ?? '',
    image_url: item.image_url ?? '',
  }
  dialogVisible.value = true
}

async function save(value: Record<string, unknown>) {
  const payload = {
    latin_name: String(value.latin_name ?? ''),
    source_part: String(value.source_part ?? ''),
    xing: String(value.xing ?? ''),
    wei: String(value.wei ?? ''),
    meridian: String(value.meridian ?? ''),
    efficacy: String(value.efficacy ?? ''),
    indication: String(value.indication ?? ''),
    usage_dosage: String(value.usage_dosage ?? ''),
    contraindication: String(value.contraindication ?? ''),
    image_url: String(value.image_url ?? ''),
  }
  saving.value = true
  try {
    if (editingId.value === null) {
      await createHerbBase({ material_code: String(value.material_code ?? ''), ...payload })
      ElMessage.success('药材信息已创建')
    } else {
      await updateHerbBase(editingId.value, payload)
      ElMessage.success('药材信息已更新')
    }
    dialogVisible.value = false
    await loadHerbBases()
  } finally {
    saving.value = false
  }
}

async function remove(row: { dbId: number; id: string }) {
  try {
    await ElMessageBox.confirm(`确认删除药材信息「${row.id}」？`, '删除确认', { type: 'warning' })
  } catch {
    return
  }
  await deleteHerbBase(row.dbId)
  ElMessage.success('药材信息已删除')
  if (herbBases.value.length === 1 && page.value > 1) page.value -= 1
  else await loadHerbBases()
}

function reset() {
  query.value = ''
  page.value = 1
  void loadHerbBases()
}

onMounted(() => void loadHerbBases())

watch([query], () => {
  if (page.value === 1) void loadHerbBases()
  else page.value = 1
})
watch(page, () => void loadHerbBases())
</script>

<template>
  <div>
    <PageHeader title="药材基本信息" description="维护中药材中医特色字段，包括性味归经、功效主治、用法用量等。">
      <template #action>
        <el-button v-if="canManage" type="primary" @click="openCreate">
          <Plus class="btn-icon" :size="16" :stroke-width="2.2" />
          新增药材信息
        </el-button>
      </template>
    </PageHeader>

    <FilterBar>
      <el-input v-model="query" placeholder="搜索药材编码 / 拉丁名" clearable>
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
      <el-table-column prop="materialName" label="药材名称" min-width="120" />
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
      :title="editingId === null ? '新增药材信息' : '编辑药材信息'"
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
