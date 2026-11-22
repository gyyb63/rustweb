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
  createUnitConversion,
  deleteUnitConversion,
  listUnitConversions,
  updateUnitConversion,
  type UnitConversionItem,
  type UnitConversionPageResponse,
} from '@/api/unitConversion'
import { listMaterialOptions } from '@/api/material'
import { can } from '@/utils/token'

const PAGE_SIZE = 10

const query = ref('')
const materialFilter = ref<number | 'all'>('all')
const page = ref(1)
const loading = ref(false)

const rules = ref<UnitConversionItem[]>([])
const total = ref(0)
const materialOptions = ref<Array<{ value: number; label: string }>>([])

/** 前端仅做体验控制，后端权限中间件仍是最终防线 */
const canManage = computed(() => can('herb:manage'))

const formVisible = ref(false)
const editingId = ref<number | null>(null)
const saving = ref(false)
const form = reactive({
  material_id: 0 as number,
  from_unit: '',
  to_unit: '',
  factor: 1 as number,
  remarks: '',
})

const rows = computed(() =>
  rules.value.map((item) => ({
    id: item.id,
    scope: item.material_id === 0 ? '全局规则' : item.material_name,
    materialId: item.material_id,
    from: item.from_unit,
    to: item.to_unit,
    factor: item.factor,
    remarks: item.remarks || '-',
    updateTime: item.update_time.slice(0, 19).replace('T', ' '),
  })),
)

async function loadOptions() {
  try {
    const options = await listMaterialOptions()
    materialOptions.value = options.map((item) => ({
      value: item.id,
      label: item.material_name,
    }))
  } catch {
    // 选项加载失败不阻断主流程
  }
}

async function loadRules() {
  loading.value = true
  try {
    const resp: UnitConversionPageResponse = await listUnitConversions({
      page: page.value,
      page_size: PAGE_SIZE,
      keyword: query.value.trim() || undefined,
      material_id: materialFilter.value === 'all' ? undefined : materialFilter.value,
    })
    rules.value = resp.list
    total.value = resp.total
  } catch {
    // 保留上一次成功的数据，错误提示由请求拦截器统一处理
  } finally {
    loading.value = false
  }
}

function openCreate() {
  editingId.value = null
  form.material_id = 0
  form.from_unit = ''
  form.to_unit = ''
  form.factor = 1
  form.remarks = ''
  formVisible.value = true
}

function openEdit(row: { id: number }) {
  const item = rules.value.find((entry) => entry.id === row.id)
  if (!item) return
  editingId.value = item.id
  form.material_id = item.material_id
  form.from_unit = item.from_unit
  form.to_unit = item.to_unit
  form.factor = Number(item.factor)
  form.remarks = item.remarks ?? ''
  formVisible.value = true
}

async function save() {
  if (!form.from_unit.trim() || !form.to_unit.trim()) {
    ElMessage.warning('请填写来源单位与目标单位')
    return
  }
  if (form.factor <= 0) {
    ElMessage.warning('换算系数必须大于 0')
    return
  }

  const payload = {
    material_id: form.material_id,
    from_unit: form.from_unit.trim(),
    to_unit: form.to_unit.trim(),
    factor: form.factor,
    remarks: form.remarks,
  }

  saving.value = true
  try {
    if (editingId.value === null) {
      await createUnitConversion(payload)
      ElMessage.success('换算规则已创建')
    } else {
      await updateUnitConversion(editingId.value, payload)
      ElMessage.success('换算规则已更新')
    }
    formVisible.value = false
    await loadRules()
  } finally {
    saving.value = false
  }
}

async function remove(row: { id: number; from: string; to: string }) {
  try {
    await ElMessageBox.confirm(
      `确认删除换算规则「${row.from} → ${row.to}」？删除后相关药方可能无法换算扣库。`,
      '删除确认',
      { type: 'warning' },
    )
  } catch {
    return
  }
  await deleteUnitConversion(row.id)
  ElMessage.success('换算规则已删除')
  if (rules.value.length === 1 && page.value > 1) page.value -= 1
  else await loadRules()
}

function reset() {
  query.value = ''
  materialFilter.value = 'all'
  page.value = 1
  void loadRules()
}

onMounted(() => {
  void loadOptions()
  void loadRules()
})

watch([query, materialFilter], () => {
  if (page.value === 1) void loadRules()
  else page.value = 1
})
watch(page, () => void loadRules())
</script>

<template>
  <div>
    <PageHeader title="单位换算" description="配置药方剂量单位到库存单位的换算规则；药材专用规则优先于全局规则。">
      <template #action>
        <el-button v-if="canManage" type="primary" @click="openCreate">
          <Plus class="btn-icon" :size="16" :stroke-width="2.2" />
          新建规则
        </el-button>
      </template>
    </PageHeader>

    <FilterBar>
      <el-input v-model="query" placeholder="搜索来源单位 / 目标单位" clearable @input="page = 1">
        <template #prefix>
          <Search :size="16" />
        </template>
      </el-input>
      <el-select v-model="materialFilter" aria-label="适用范围筛选" @change="page = 1">
        <el-option value="all" label="全部范围" />
        <el-option :value="0" label="仅全局规则" />
        <el-option v-for="option in materialOptions" :key="option.value" :value="option.value" :label="option.label" />
      </el-select>
      <el-button class="filter-bar__reset" @click="reset">重置</el-button>
    </FilterBar>

    <DataTable :data="rows" row-key="id" :loading="loading" empty-text="未找到匹配的换算规则">
      <el-table-column label="ID" width="80">
        <template #default="{ row }"><span class="cell-mono">{{ row.id }}</span></template>
      </el-table-column>
      <el-table-column label="适用范围" min-width="140">
        <template #default="{ row }">
          <StatusTag :tone="row.materialId === 0 ? 'sky' : 'teal'">{{ row.scope }}</StatusTag>
        </template>
      </el-table-column>
      <el-table-column prop="from" label="来源单位" min-width="110" />
      <el-table-column prop="to" label="目标单位" min-width="110" />
      <el-table-column label="换算系数" min-width="140">
        <template #default="{ row }"><span class="cell-strong">1 {{ row.from }} = {{ row.factor }} {{ row.to }}</span></template>
      </el-table-column>
      <el-table-column prop="remarks" label="备注" min-width="180" />
      <el-table-column prop="updateTime" label="更新时间" min-width="170" />
      <el-table-column label="操作" width="150" fixed="right">
        <template #default="{ row }">
          <div class="row-actions">
            <el-button v-if="canManage" link type="primary" @click="openEdit(row)">编辑</el-button>
            <el-button v-if="canManage" link class="row-actions__danger" @click="remove(row)">删除</el-button>
          </div>
        </template>
      </el-table-column>
      <template #footer>
        <PaginationBar
          :total="total"
          :page="page"
          :page-size="PAGE_SIZE"
          @update:page="page = $event"
        />
      </template>
    </DataTable>

    <el-dialog v-model="formVisible" :title="editingId === null ? '新建换算规则' : '编辑换算规则'" width="560px">
      <el-form label-width="110px">
        <el-form-item label="适用范围">
          <el-select v-model="form.material_id" filterable>
            <el-option :value="0" label="全局规则（对所有药材生效）" />
            <el-option v-for="option in materialOptions" :key="option.value" :value="option.value" :label="`仅 ${option.label}`" />
          </el-select>
        </el-form-item>
        <el-form-item label="来源单位">
          <el-input v-model="form.from_unit" placeholder="例如：钱、片、g" />
        </el-form-item>
        <el-form-item label="目标单位">
          <el-input v-model="form.to_unit" placeholder="例如：g、kg" />
        </el-form-item>
        <el-form-item label="换算系数">
          <el-input-number v-model="form.factor" :min="0" :precision="10" :controls="false" />
          <span class="factor-hint">1 来源单位 = 系数 × 目标单位</span>
        </el-form-item>
        <el-form-item label="备注">
          <el-input v-model="form.remarks" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="formVisible = false">取消</el-button>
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

.cell-strong {
  font-weight: 500;
  color: var(--bc-text);
}

.btn-icon {
  width: 16px;
  height: 16px;
  margin-right: 8px;
}

.row-actions {
  display: flex;
  align-items: center;
  gap: 10px;
  flex-wrap: wrap;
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

.factor-hint {
  margin-left: 10px;
  font-size: 12px;
  color: var(--bc-text-secondary);
}
</style>
