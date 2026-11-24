import { http } from '@/utils/request'

/** 默认房间名（与后端 `default_room()` 保持一致） */
export const DEFAULT_CHAT_ROOM = 'default'

/** 单页历史条数上限（后端收敛到 100） */
export const CHAT_PAGE_SIZE = 30

/** 聊天消息（同时是 WebSocket 广播帧的形状） */
export interface ChatMessage {
  id: number
  room: string
  user_id: number
  username: string
  content: string
  /** RFC3339 时间字符串 */
  create_time: string
}

/** 历史查询参数：分页字段平铺，后端不接受 flatten */
export interface ChatHistoryQuery {
  room: string
  page: number
  page_size: number
}

/** 统一分页响应 */
export interface ChatHistoryPage {
  list: ChatMessage[]
  total: number
  page: number
  page_size: number
}

/** WebSocket 错误帧 */
export interface ChatErrorFrame {
  type: 'error'
  code: number
  msg: string
  /** 仅会话冲突时为 'session-conflict' */
  reason?: string
}

/** 查询聊天历史（需登录，token 由请求拦截器注入） */
export function listChatHistory(query: ChatHistoryQuery): Promise<ChatHistoryPage> {
  return http.get<ChatHistoryPage>('/chat/history', {
    params: {
      room: query.room,
      page: query.page,
      page_size: query.page_size,
    },
  })
}

/**
 * 构造 WebSocket 地址
 *
 * 浏览器 WebSocket 不能设置 Authorization 头，access token 走 query 参数；
 * 使用相对地址让 Vite / nginx 的 /chat 代理同时覆盖 http 与 WebSocket 升级。
 */
export function buildChatWsUrl(token: string, room: string): string {
  const protocol = window.location.protocol === 'https:' ? 'wss:' : 'ws:'
  const base = import.meta.env.BASE_URL || '/'
  const path = base.endsWith('/') ? `${base}chat/ws` : `${base}/chat/ws`
  const url = new URL(path, window.location.origin)
  url.protocol = protocol
  url.searchParams.set('token', token)
  url.searchParams.set('room', room)
  return url.toString()
}
