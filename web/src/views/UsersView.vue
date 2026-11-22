<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { Plus, Search } from '@lucide/vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import DataTable from '@/components/DataTable.vue'
import FilterBar from '@/components/FilterBar.vue'
import PageHeader from '@/components/PageHeader.vue'
import PaginationBar from '@/components/PaginationBar.vue'
import StatusTag from '@/components/StatusTag.vue'
import CrudDialog, { type CrudField } from '@/components/CrudDialog.vue'
import {
  createUser,
  listRoleOptions,
  listStoreOptions,
  listUsers,
  resetUserPassword,
  updateUser,
  updateUserStatus,
  type RoleOption,
  type StoreOption,
  type UserItem,
} from '@/api/user'
import { isAdminUser } from '@/utils/token'
import type { TagTone } from '@/types'

const PAGE_SIZE = 10
/** 与后端 `validation::PASSWORD_MIN_CHARS` 保持一致 */
const PASSWORD_MIN_CHARS = 6
/** 与后端 `validation::PASSWORD_MAX_BYTES` 保持一致（bcrypt 上限） */
const PASSWORD_MAX_BYTES = 72

/** 仅系统管理员可写，判断口径与路由守卫保持一致 */
const isAdmin = computed(() => isAdminUser())

const STATUS_LABEL: Record<number, string> = { 1: '启用', 0: '停用' }
const STATUS_TONE: Record<number, TagTone> = { 1: 'emerald', 0: 'slate' }

/** 角色名称到标签色调的映射；库中角色名可能与原型文案不同，未命中用 slate */
const ROLE_TONE: Record<string, TagTone> = {
  超级管理员: 'emerald',
  系统管理员: 'emerald',
  中药管理专员: 'teal',
  库存管理员: 'teal',
  调剂药师: 'sky',
  普通用户: 'slate',
}

/** 把 RFC3339 UTC 时间格式化为本地 YYYY-MM-DD HH:mm */
function formatTime(value: string | null): string {
  if (!value) return '—'
  const date = new Date(value)
  if (Number.isNaN(date.getTime())) return value
  const pad = (n: number) => String(n).padStart(2, '0')
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())} ${pad(date.getHours())}:${pad(date.getMinutes())}`
}

const query = ref('')
const roleId = ref<number | 'all'>('all')
const storeId = ref<number | 'all'>('all')
const status = ref<number | 'all'>('all')
const page = ref(1)
const loading = ref(false)

const users = ref<UserItem[]>([])
const total = ref(0)
const stores = ref<StoreOption[]>([])
const roles = ref<RoleOption[]>([])

/** 弹窗模式：新增 / 编辑 / 重置密码 */
type DialogMode = 'create' | 'edit' | 'reset'
const dialogMode = ref<DialogMode>('create')
const dialogVisible = ref(false)
const editingId = ref<number | null>(null)
const saving = ref(false)
const initial = ref<Record<string, unknown>>({})

const roleOptions = computed(() =>
  roles.value.map((role) => ({ value: role.id, label: role.role_name })),
)
const storeOptions = computed(() => [
  { value: null, label: '未分配' },
  ...stores.value.map((store) => ({ value: store.id, label: store.store_name })),
])

/** 新增表单：账号与初始密码仅新增时可填 */
const createFields = computed<CrudField[]>(() => [
  { key: 'username', label: '登录账号', required: true, placeholder: '唯一账号' },
  {
    key: 'password',
    label: '初始密码',
    type: 'password',
    required: true,
    minLength: PASSWORD_MIN_CHARS,
    maxBytes: PASSWORD_MAX_BYTES,
    placeholder: '至少 6 位，最多 72 字节',
  },
  { key: 'name', label: '真实姓名', required: true },
  { key: 'phone', label: '手机号' },
  { key: 'email', label: '邮箱' },
  { key: 'role_id', label: '角色', type: 'select', required: true, options: roleOptions.value },
  { key: 'store_id', label: '所属门店', type: 'select', options: storeOptions.value },
])

/** 编辑表单：登录账号不可修改 */
const editFields = computed<CrudField[]>(() => [
  { key: 'name', label: '真实姓名', required: true },
  { key: 'phone', label: '手机号' },
  { key: 'email', label: '邮箱' },
  { key: 'role_id', label: '角色', type: 'select', required: true, options: roleOptions.value },
  { key: 'store_id', label: '所属门店', type: 'select', options: storeOptions.value },
])

const resetFields: CrudField[] = [
  {
    key: 'password',
    label: '新密码',
    type: 'password',
    required: true,
    minLength: PASSWORD_MIN_CHARS,
    maxBytes: PASSWORD_MAX_BYTES,
    placeholder: '至少 6 位，最多 72 字节',
  },
]

const activeFields = computed<CrudField[]>(() =>
  dialogMode.value === 'reset'
    ? resetFields
    : dialogMode.value === 'create'
      ? createFields.value
      : editFields.value,
)
const dialogTitle = computed(() => {
  if (dialogMode.value === 'reset') return '重置密码'
  return dialogMode.value === 'create' ? '新增用户' : '编辑用户'
})

const rows = computed(() =>
  users.value.map((item) => ({
    id: item.id,
    name: item.name || '未填写',
    account: item.username,
    phone: item.phone || '—',
    role: item.role_name || '未分配角色',
    roleTone: ROLE_TONE[item.role_name] ?? 'slate',
    store: item.store_name || '未分配',
    currentStatus: item.status,
    status: STATUS_LABEL[item.status] ?? '未知',
    statusTone: STATUS_TONE[item.status] ?? 'slate',
    lastLogin: formatTime(item.last_login),
  })),
)
const paged = computed(() => ({ rows: rows.value, total: total.value, current: page.value }))

/** 请求序号：只采纳最后一次响应，避免慢请求覆盖新结果 */
let loadSeq = 0
/** 关键词输入防抖定时器 */
let keywordTimer: ReturnType<typeof setTimeout> | undefined

async function loadUsers() {
  const seq = ++loadSeq
  loading.value = true
  try {
    const resp = await listUsers({
      page: page.value,
      page_size: PAGE_SIZE,
      keyword: query.value.trim() || undefined,
      role_id: roleId.value === 'all' ? undefined : roleId.value,
      store_id: storeId.value === 'all' ? undefined : storeId.value,
      status: status.value === 'all' ? undefined : status.value,
    })
    if (seq !== loadSeq) return
    users.value = resp.list
    total.value = resp.total

    // 筛选后总数变小时，把停留在越界页的用户拉回最后一页
    const maxPage = Math.max(1, Math.ceil(resp.total / PAGE_SIZE))
    if (page.value > maxPage) {
      page.value = maxPage
      void loadUsers()
    }
  } catch {
    // 保留上一次成功的数据，错误提示由请求拦截器统一处理
  } finally {
    if (seq === loadSeq) loading.value = false
  }
}

/** 取消尚未触发的关键词防抖请求 */
function cancelKeywordTimer() {
  if (keywordTimer) {
    clearTimeout(keywordTimer)
    keywordTimer = undefined
  }
}

/** 关键词输入：防抖后回到第一页查询 */
function onKeywordInput() {
  page.value = 1
  cancelKeywordTimer()
  keywordTimer = setTimeout(() => {
    keywordTimer = undefined
    void loadUsers()
  }, 300)
}

/** 下拉筛选变化：立即回到第一页查询 */
function onFilterChange() {
  cancelKeywordTimer()
  page.value = 1
  void loadUsers()
}

/** 翻页：只由分页组件触发，避免筛选时重复请求 */
function onPageChange(next: number) {
  if (next === page.value) return
  cancelKeywordTimer()
  page.value = next
  void loadUsers()
}

async function loadOptions() {
  try {
    const [storeList, roleList] = await Promise.all([listStoreOptions(), listRoleOptions()])
    stores.value = storeList
    roles.value = roleList
  } catch {
    // 下拉为空时仍可查看列表；错误提示由请求拦截器统一处理
  }
}

function openCreate() {
  dialogMode.value = 'create'
  editingId.value = null
  initial.value = {
    username: '',
    password: '',
    name: '',
    phone: '',
    email: '',
    role_id: roles.value[0]?.id ?? null,
    store_id: null,
  }
  dialogVisible.value = true
}

function openEdit(row: { id: number }) {
  const item = users.value.find((entry) => entry.id === row.id)
  if (!item) return
  dialogMode.value = 'edit'
  editingId.value = item.id
  initial.value = {
    name: item.name,
    phone: item.phone,
    email: item.email,
    // 后端对无角色用户返回 0；回填为 null，强制管理员重新选择有效角色
    role_id: item.role_id > 0 ? item.role_id : null,
    store_id: item.store_id,
  }
  dialogVisible.value = true
}

function openReset(row: { id: number; account: string }) {
  dialogMode.value = 'reset'
  editingId.value = row.id
  initial.value = { password: '' }
  dialogVisible.value = true
}

async function save(value: Record<string, unknown>) {
  saving.value = true
  try {
    if (dialogMode.value === 'reset') {
      if (editingId.value === null) return
      await resetUserPassword(editingId.value, { password: String(value.password ?? '') })
      ElMessage.success('密码已重置')
    } else if (dialogMode.value === 'create') {
      await createUser({
        username: String(value.username ?? ''),
        password: String(value.password ?? ''),
        name: String(value.name ?? ''),
        phone: String(value.phone ?? '') || undefined,
        email: String(value.email ?? '') || undefined,
        role_id: Number(value.role_id),
        store_id:
          value.store_id === null || value.store_id === undefined
            ? null
            : Number(value.store_id),
      })
      ElMessage.success('用户已创建')
    } else {
      if (editingId.value === null) return
      await updateUser(editingId.value, {
        name: String(value.name ?? ''),
        phone: String(value.phone ?? '') || undefined,
        email: String(value.email ?? '') || undefined,
        role_id: Number(value.role_id),
        store_id:
          value.store_id === null || value.store_id === undefined
            ? null
            : Number(value.store_id),
      })
      ElMessage.success('用户已更新')
    }
    dialogVisible.value = false
    cancelKeywordTimer()
    await loadUsers()
  } catch {
    // 失败时保持弹窗打开，错误提示由请求拦截器统一处理
  } finally {
    saving.value = false
  }
}

async function toggleStatus(row: { id: number; name: string; currentStatus: number }) {
  const next = row.currentStatus === 1 ? 0 : 1
  const action = next === 1 ? '启用' : '停用'
  try {
    await ElMessageBox.confirm(`确认${action}用户「${row.name}」？`, `${action}确认`, {
      type: 'warning',
    })
  } catch {
    return
  }
  try {
    await updateUserStatus(row.id, { status: next })
    ElMessage.success(`用户已${action}`)
    cancelKeywordTimer()
    await loadUsers()
  } catch {
    // 错误提示由请求拦截器统一处理
  }
}

function reset() {
  cancelKeywordTimer()
  query.value = ''
  roleId.value = 'all'
  storeId.value = 'all'
  status.value = 'all'
  page.value = 1
  // 重置由点击事件直接触发，只发一次请求
  void loadUsers()
}

onMounted(() => {
  void loadOptions()
  void loadUsers()
})

onBeforeUnmount(() => {
  cancelKeywordTimer()
  // 让尚未返回的请求失效，避免卸载后写状态
  loadSeq += 1
})
</script>

<template>
  <div>
    <PageHeader title="用户管理" description="管理后台账号、角色权限与启用状态。">
      <template #action>
        <el-button v-if="isAdmin" type="primary" @click="openCreate">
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
        @input="onKeywordInput"
      >
        <template #prefix>
          <Search :size="16" />
        </template>
      </el-input>

      <el-select
        v-model="roleId"
        aria-label="角色筛选"
        placeholder="全部角色"
        @change="onFilterChange"
      >
        <el-option value="all" label="全部角色" />
        <el-option v-for="role in roles" :key="role.id" :value="role.id" :label="role.role_name" />
      </el-select>

      <el-select
        v-model="storeId"
        aria-label="门店筛选"
        placeholder="全部门店"
        @change="onFilterChange"
      >
        <el-option value="all" label="全部门店" />
        <el-option
          v-for="store in stores"
          :key="store.id"
          :value="store.id"
          :label="store.store_name"
        />
      </el-select>

      <el-select
        v-model="status"
        aria-label="状态筛选"
        placeholder="全部状态"
        @change="onFilterChange"
      >
        <el-option value="all" label="全部状态" />
        <el-option :value="1" label="启用" />
        <el-option :value="0" label="停用" />
      </el-select>

      <el-button class="filter-bar__reset" @click="reset">重置</el-button>
    </FilterBar>

    <DataTable
      :data="paged.rows"
      row-key="id"
      :loading="loading"
      empty-text="未找到匹配的用户"
    >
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

      <el-table-column prop="phone" label="手机号" min-width="130" />

      <el-table-column label="角色" min-width="120">
        <template #default="{ row }">
          <StatusTag :tone="row.roleTone">{{ row.role }}</StatusTag>
        </template>
      </el-table-column>

      <el-table-column prop="store" label="所属门店" min-width="110" />

      <el-table-column label="状态" min-width="100">
        <template #default="{ row }">
          <StatusTag :tone="row.statusTone">{{ row.status }}</StatusTag>
        </template>
      </el-table-column>

      <el-table-column prop="lastLogin" label="最近登录" min-width="150" />

      <el-table-column v-if="isAdmin" label="操作" width="230" fixed="right">
        <template #default="{ row }">
          <div class="row-actions">
            <el-button link type="primary" @click="openEdit(row)">编辑</el-button>
            <el-button link type="primary" @click="openReset(row)">重置密码</el-button>
            <el-button link class="row-actions__danger" @click="toggleStatus(row)">
              {{ row.currentStatus === 1 ? '停用' : '启用' }}
            </el-button>
          </div>
        </template>
      </el-table-column>
      <template #footer>
        <PaginationBar
          :total="paged.total"
          :page="paged.current"
          :page-size="PAGE_SIZE"
          @update:page="onPageChange"
        />
      </template>
    </DataTable>

    <CrudDialog
      v-model="dialogVisible"
      :title="dialogTitle"
      :fields="activeFields"
      :initial="initial"
      :saving="saving"
      @submit="save"
    />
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
