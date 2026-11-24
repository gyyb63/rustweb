<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref } from 'vue'
import { ElMessage } from 'element-plus'
import { RefreshCw, Send, Wifi, WifiOff } from '@lucide/vue'
import PageHeader from '@/components/PageHeader.vue'
import { getMe } from '@/api/auth'
import {
  buildChatWsUrl,
  CHAT_PAGE_SIZE,
  DEFAULT_CHAT_ROOM,
  listChatHistory,
  type ChatErrorFrame,
  type ChatMessage,
} from '@/api/chat'
import { redirectToLogin } from '@/utils/request'
import {
  getAccessToken,
  getClaims,
  getRefreshToken,
  isAccessTokenExpired,
} from '@/utils/token'

/** 连接状态 */
type ConnState = 'connecting' | 'open' | 'closed' | 'error'

/** 当前登录用户 id，用于区分自己与他人消息（仅展示用） */
const currentUserId = getClaims()?.sub ?? 0

const roomInput = ref(DEFAULT_CHAT_ROOM)
const activeRoom = ref(DEFAULT_CHAT_ROOM)
const messages = ref<ChatMessage[]>([])
const page = ref(1)
const total = ref(0)
const loadingHistory = ref(false)
const draft = ref('')
const sending = ref(false)
const connection = ref<ConnState>('closed')
const listEl = ref<HTMLElement | null>(null)

/** 是否还有更早的历史 */
const hasMore = computed(() => page.value * CHAT_PAGE_SIZE < total.value)
/** 连接状态与展示文案的映射 */
const CONNECTION_TEXT: Record<ConnState, string> = {
  connecting: '连接中',
  open: '已连接',
  closed: '已断开',
  error: '连接异常',
}
/** 连接状态文案 */
const connectionText = computed(() => CONNECTION_TEXT[connection.value])
/** 当前可发送（有连接且有内容） */
const canSend = computed(
  () => connection.value === 'open' && draft.value.trim().length > 0,
)
const pageCount = computed(() => Math.max(1, Math.ceil(total.value / CHAT_PAGE_SIZE)))

/** 当前 WebSocket 实例 */
let socket: WebSocket | null = null
/** 重连定时器句柄 */
let reconnectTimer: number | null = null
/** 连续重连次数（指数退避，避免无限重试） */
let reconnectAttempt = 0
/** 组件是否已卸载 */
let destroyed = false
/** 认证是否已失败（失败后不再重连，等待跳转登录页） */
let authFailed = false

/** 把后端时间格式化为本地 HH:mm */
function formatTime(value: string): string {
  const date = new Date(value)
  if (!Number.isNaN(date.getTime())) {
    return date.toLocaleTimeString('zh-CN', {
      hour: '2-digit',
      minute: '2-digit',
      hour12: false,
    })
  }
  return value.slice(11, 16)
}

/** 滚动到底部 */
async function scrollToBottom(smooth = false): Promise<void> {
  await nextTick()
  const el = listEl.value
  if (!el) return
  el.scrollTo({ top: el.scrollHeight, behavior: smooth ? 'smooth' : 'auto' })
}

/** 加载历史：reset=true 替换当前页；false 则把上一页 prepend 到前面 */
async function loadHistory(reset: boolean): Promise<void> {
  if (loadingHistory.value) return
  const targetPage = reset ? 1 : page.value
  const el = listEl.value
  const previousHeight = !reset && el ? el.scrollHeight : 0
  loadingHistory.value = true
  try {
    const resp = await listChatHistory({
      room: activeRoom.value,
      page: targetPage,
      page_size: CHAT_PAGE_SIZE,
    })
    total.value = resp.total
    page.value = resp.page
    if (reset) {
      messages.value = resp.list
      await scrollToBottom()
      return
    }
    if (resp.list.length) {
      const seen = new Set(messages.value.map((item) => item.id))
      const prepend = resp.list.filter((item) => !seen.has(item.id))
      messages.value = [...prepend, ...messages.value].sort((a, b) => a.id - b.id)
      await nextTick()
      // 向下追加旧消息后保持原来的可视位置
      if (el) el.scrollTop += el.scrollHeight - previousHeight
    }
  } catch {
    // 具体提示由请求拦截器统一处理
  } finally {
    loadingHistory.value = false
  }
}

/** 收到实时消息：去重后追加，用户正在翻历史时不强制拉到底部 */
function appendMessage(message: ChatMessage): void {
  if (message.room !== activeRoom.value) return
  if (messages.value.some((item) => item.id === message.id)) return

  const el = listEl.value
  const nearBottom =
    !el || el.scrollHeight - el.scrollTop - el.clientHeight < 120
  messages.value.push(message)
  total.value += 1
  if (nearBottom) void scrollToBottom(true)
}

/** 判断是否为服务端错误帧 */
function isErrorFrame(value: unknown): value is ChatErrorFrame {
  return Boolean(
    value &&
      typeof value === 'object' &&
      (value as ChatErrorFrame).type === 'error',
  )
}

/** 处理 WebSocket 消息（正常广播帧或错误帧） */
function handleSocketMessage(event: MessageEvent): void {
  let payload: unknown
  try {
    payload = JSON.parse(String(event.data))
  } catch {
    return
  }

  if (isErrorFrame(payload)) {
    if (payload.code === 401) {
      authFailed = true
      closeSocket()
      redirectToLogin(
        payload.reason === 'session-conflict'
          ? '账号已在其他设备登录，请重新登录'
          : '登录已失效，请重新登录',
      )
      return
    }
    ElMessage.error(payload.msg || '消息发送失败')
    return
  }

  const message = payload as ChatMessage
  if (typeof message.id === 'number' && typeof message.content === 'string') {
    appendMessage(message)
  }
}

/** 主动关闭当前连接（切换房间或卸载时调用） */
function closeSocket(): void {
  const current = socket
  socket = null
  if (current) {
    // 先摘掉回调，避免主动关闭触发重连
    current.onopen = null
    current.onmessage = null
    current.onerror = null
    current.onclose = null
    current.close()
  }
  if (reconnectTimer !== null) {
    window.clearTimeout(reconnectTimer)
    reconnectTimer = null
  }
  connection.value = 'closed'
}

/** 指数退避重连 */
function scheduleReconnect(): void {
  if (destroyed || authFailed || reconnectTimer !== null || reconnectAttempt >= 5) {
    return
  }
  const delay = Math.min(8000, 1000 * 2 ** reconnectAttempt)
  reconnectAttempt += 1
  reconnectTimer = window.setTimeout(() => {
    reconnectTimer = null
    void connect()
  }, delay)
}

/** 建立 WebSocket 连接 */
async function connect(): Promise<void> {
  if (destroyed || authFailed || socket) return

  let token = getAccessToken()
  if (!token) {
    redirectToLogin()
    return
  }
  // access token 过期但仍有 refresh token 时，借 /auth/me 触发拦截器的静默刷新
  if (isAccessTokenExpired() && getRefreshToken()) {
    try {
      await getMe()
    } catch {
      return // 刷新失败或会话冲突时拦截器已跳转登录页
    }
    token = getAccessToken()
    if (!token) return
  }

  connection.value = 'connecting'
  let opened = false
  const ws = new WebSocket(buildChatWsUrl(token, activeRoom.value))
  socket = ws

  ws.onopen = () => {
    if (socket !== ws) return
    opened = true
    reconnectAttempt = 0
    connection.value = 'open'
  }
  ws.onmessage = handleSocketMessage
  ws.onerror = () => {
    if (socket === ws) connection.value = 'error'
  }
  ws.onclose = () => {
    if (socket !== ws || destroyed || authFailed) return
    socket = null
    connection.value = 'closed'
    if (!opened) {
      // 握手失败可能是令牌过期/会话冲突：借 /auth/me 让拦截器刷新或跳转
      void getMe()
        .then(() => scheduleReconnect())
        .catch(() => {})
      return
    }
    scheduleReconnect()
  }
}

/** 发送消息 */
function sendMessage(): void {
  const content = draft.value.trim()
  if (!content) return
  if (!socket || socket.readyState !== WebSocket.OPEN) {
    ElMessage.warning('连接尚未建立，请稍后再试')
    return
  }
  if (content.length > 2000) {
    ElMessage.warning('消息不能超过 2000 个字符')
    return
  }
  sending.value = true
  try {
    socket.send(JSON.stringify({ content }))
    draft.value = ''
  } catch {
    ElMessage.error('消息发送失败')
  } finally {
    sending.value = false
  }
}

/** Ctrl / Cmd + Enter 快捷发送 */
function handleKeydown(event: KeyboardEvent): void {
  if (event.key === 'Enter' && (event.ctrlKey || event.metaKey)) {
    event.preventDefault()
    sendMessage()
  }
}

/** 切换房间：换连接、清空当前会话消息并重新拉历史 */
async function switchRoom(): Promise<void> {
  const next = roomInput.value.trim()
  if (!next) {
    ElMessage.warning('房间名不能为空')
    return
  }
  if (next.length > 32) {
    ElMessage.warning('房间名不能超过 32 个字符')
    return
  }
  closeSocket()
  activeRoom.value = next
  roomInput.value = next
  page.value = 1
  total.value = 0
  messages.value = []
  reconnectAttempt = 0
  await loadHistory(true)
  await connect()
}

/** 加载更早一页 */
function loadOlder(): void {
  if (!hasMore.value || loadingHistory.value) return
  page.value += 1
  void loadHistory(false)
}

onMounted(() => {
  void loadHistory(true)
  void connect()
})

onUnmounted(() => {
  destroyed = true
  closeSocket()
})
</script>

<template>
  <div class="chat-page">
    <PageHeader
      title="团队聊天室"
      description="与在线同事实时沟通，消息自动保存，可随时查看历史记录。"
    >
      <template #action>
        <div class="chat-status" :class="`chat-status--${connection}`">
          <component :is="connection === 'open' ? Wifi : WifiOff" :size="16" />
          <span>{{ connectionText }}</span>
        </div>
        <el-button :icon="RefreshCw" :loading="loadingHistory" @click="loadHistory(true)">
          刷新
        </el-button>
      </template>
    </PageHeader>

    <section class="chat-panel">
      <div class="chat-panel__toolbar">
        <label class="chat-room">
          <span class="chat-room__label">房间</span>
          <el-input
            v-model="roomInput"
            maxlength="32"
            placeholder="默认 default"
            @keyup.enter="switchRoom"
          />
        </label>
        <el-button type="primary" plain @click="switchRoom">切换房间</el-button>
        <span class="chat-panel__summary">
          共 {{ total }} 条 · 第 {{ page }}/{{ pageCount }} 页
        </span>
      </div>

      <div ref="listEl" class="chat-messages">
        <div v-if="hasMore" class="chat-messages__more">
          <el-button link :loading="loadingHistory" @click="loadOlder">
            加载更早消息
          </el-button>
        </div>
        <p v-if="!messages.length && !loadingHistory" class="chat-messages__empty">
          暂无消息，发送第一条消息开始聊天吧
        </p>

        <div
          v-for="message in messages"
          :key="message.id"
          class="chat-message"
          :class="{ 'chat-message--mine': message.user_id === currentUserId }"
        >
          <div class="chat-message__avatar">
            {{ message.username.slice(0, 1).toUpperCase() }}
          </div>
          <div class="chat-message__body">
            <div class="chat-message__meta">
              <strong>{{ message.username }}</strong>
              <time :datetime="message.create_time">{{ formatTime(message.create_time) }}</time>
            </div>
            <div class="chat-message__bubble">{{ message.content }}</div>
          </div>
        </div>
      </div>

      <div class="chat-composer">
        <el-input
          v-model="draft"
          type="textarea"
          :rows="3"
          maxlength="2000"
          show-word-limit
          resize="none"
          placeholder="输入消息，Ctrl + Enter 发送"
          @keydown="handleKeydown"
        />
        <div class="chat-composer__footer">
          <span class="chat-composer__hint">消息保存在服务端，刷新后可在历史中查看</span>
          <el-button
            type="primary"
            :icon="Send"
            :disabled="!canSend"
            :loading="sending"
            @click="sendMessage"
          >
            发送
          </el-button>
        </div>
      </div>
    </section>
  </div>
</template>

<style scoped>
.chat-page {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.chat-status {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 5px 10px;
  border-radius: 999px;
  font-size: 12px;
  color: var(--bc-text-secondary);
  background: var(--bc-surface-hover);
}

.chat-status--open {
  color: #059669;
  background: var(--bc-brand-soft);
}

.chat-status--error,
.chat-status--closed {
  color: #e11d48;
}

.chat-panel {
  display: flex;
  flex-direction: column;
  overflow: hidden;
  border: 1px solid var(--bc-border);
  border-radius: var(--bc-radius);
  background: var(--bc-surface);
}

.chat-panel__toolbar {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 14px 18px;
  border-bottom: 1px solid var(--bc-border);
}

.chat-room {
  display: flex;
  align-items: center;
  gap: 8px;
}

.chat-room__label {
  flex-shrink: 0;
  font-size: 13px;
  color: var(--bc-text-secondary);
}

.chat-room :deep(.el-input) {
  width: 180px;
}

.chat-panel__summary {
  margin-left: auto;
  font-size: 12px;
  color: var(--bc-text-muted);
}

.chat-messages {
  height: min(56vh, 520px);
  overflow-y: auto;
  padding: 18px;
  display: flex;
  flex-direction: column;
  gap: 16px;
  background: var(--bc-page);
}

.chat-messages__more {
  display: flex;
  justify-content: center;
}

.chat-messages__empty {
  margin: auto;
  font-size: 13px;
  color: var(--bc-text-muted);
}

.chat-message {
  display: flex;
  align-items: flex-start;
  gap: 10px;
}

.chat-message--mine {
  flex-direction: row-reverse;
}

.chat-message__avatar {
  flex-shrink: 0;
  width: 34px;
  height: 34px;
  border-radius: 50%;
  display: grid;
  place-items: center;
  font-size: 13px;
  font-weight: 600;
  color: #ffffff;
  background: var(--bc-brand-gradient);
}

.chat-message__body {
  max-width: min(75%, 640px);
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.chat-message--mine .chat-message__body {
  align-items: flex-end;
}

.chat-message__meta {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 12px;
  color: var(--bc-text-muted);
}

.chat-message__meta strong {
  color: var(--bc-text-secondary);
  font-weight: 600;
}

.chat-message__bubble {
  padding: 10px 14px;
  border: 1px solid var(--bc-border);
  border-radius: 4px var(--bc-radius-sm) var(--bc-radius-sm) var(--bc-radius-sm);
  background: var(--bc-surface);
  color: var(--bc-text);
  line-height: 1.6;
  /* 用户输入按纯文本渲染（Vue 插值天然转义），保留换行并允许长串折行 */
  white-space: pre-wrap;
  word-break: break-word;
}

.chat-message--mine .chat-message__bubble {
  border-color: transparent;
  border-radius: var(--bc-radius-sm) 4px var(--bc-radius-sm) var(--bc-radius-sm);
  background: var(--bc-brand);
  color: #ffffff;
}

.chat-composer {
  padding: 16px 18px;
  border-top: 1px solid var(--bc-border);
}

.chat-composer__footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin-top: 10px;
}

.chat-composer__hint {
  font-size: 12px;
  color: var(--bc-text-muted);
}

@media (max-width: 640px) {
  .chat-panel__toolbar {
    flex-wrap: wrap;
  }

  .chat-panel__summary {
    margin-left: 0;
    width: 100%;
  }

  .chat-message__body {
    max-width: 82%;
  }
}
</style>
