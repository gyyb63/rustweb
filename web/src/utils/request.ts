import axios, { type AxiosInstance, type AxiosRequestConfig } from 'axios'
import { ElMessage } from 'element-plus'
import { clearTokens, getAccessToken, getRefreshToken, setTokens } from './token'

const API_BASE = import.meta.env.VITE_API_BASE ?? ''

/** 后端统一响应信封 */
interface ApiEnvelope<T> {
  code: number
  msg?: string
  data: T
}

/** 刷新接口返回的令牌对 */
interface TokenPair {
  access_token: string
  refresh_token: string
  token_type?: string
  expires_in?: number
}

/** 请求配置：`silent` 抑制全局错误提示，`_retry` 标记已重放一次 */
export interface RequestConfig extends AxiosRequestConfig {
  /** 是否抑制全局错误提示（交给页面自行处理） */
  silent?: boolean
  /** 内部标记：当前请求是否已因 401 重放过一次 */
  _retry?: boolean
}

/** 带业务语义的客户端错误 */
export interface ClientError extends Error {
  /** 后端业务码 */
  code?: number
  /** HTTP 状态码 */
  status?: number
  response?: unknown
  config?: RequestConfig
}

const request: AxiosInstance = axios.create({
  baseURL: API_BASE,
  timeout: 10000,
  headers: {
    'Content-Type': 'application/json',
  },
})

/** 刷新结果：令牌 + 是否因会话冲突失败（用于给出准确的提示文案） */
interface RefreshResult {
  accessToken: string | null
  sessionConflict: boolean
}

/** 同一时刻只允许一个 refresh 请求，其余请求复用同一 Promise */
let refreshPromise: Promise<RefreshResult> | null = null

/** 是否正在跳转登录页，避免并发 401 重复提示 */
let redirecting = false

/** 跳转到登录页并带上原始目标地址 */
export function redirectToLogin(message = '登录已过期，请重新登录'): void {
  clearTokens()
  if (redirecting || window.location.pathname === '/login') return
  redirecting = true

  ElMessage.warning(message)
  const current = window.location.pathname + window.location.search
  const base = import.meta.env.BASE_URL || '/'
  const loginPath = base.endsWith('/') ? `${base}login` : `${base}/login`
  window.location.assign(`${loginPath}?redirect=${encodeURIComponent(current)}`)
}

/**
 * 用 refresh token 换取新令牌对
 *
 * 使用裸 axios，避免再次进入本文件的拦截器造成递归；
 * accessToken 为 null 表示刷新失败，sessionConflict 标识是否因被顶下线而失败。
 */
async function refreshAccessToken(): Promise<RefreshResult> {
  const refreshToken = getRefreshToken()
  if (!refreshToken) return { accessToken: null, sessionConflict: false }

  try {
    const { data } = await axios.post<ApiEnvelope<TokenPair>>(
      `${API_BASE}/auth/refresh`,
      { token: refreshToken },
      { headers: { 'Content-Type': 'application/json' }, timeout: 10000 },
    )
    if (data?.code !== 200 || !data.data?.access_token) {
      return { accessToken: null, sessionConflict: false }
    }
    setTokens(data.data.access_token, data.data.refresh_token)
    return { accessToken: data.data.access_token, sessionConflict: false }
  } catch (error: any) {
    return {
      accessToken: null,
      sessionConflict: error?.response?.headers?.['x-auth-reason'] === 'session-conflict',
    }
  }
}

/** 把 axios / 业务错误统一成带 msg、code、status 的 Error */
function normalizeError(error: any): ClientError {
  const response = error?.response
  const payload = response?.data
  const message = payload?.msg ?? error?.msg ?? error?.message ?? '请求失败'
  const result = new Error(message) as ClientError
  result.code = payload?.code ?? error?.code
  result.status = response?.status
  result.response = response
  result.config = error?.config
  return result
}

// 请求拦截器：自动注入 access token
request.interceptors.request.use(
  (config) => {
    const token = getAccessToken()
    if (token) {
      config.headers.Authorization = `Bearer ${token}`
    }
    return config
  },
  (error) => Promise.reject(error),
)

// 响应拦截器：解包统一信封；401 时静默刷新并重放原请求
request.interceptors.response.use(
  (response) => {
    const { data } = response

    // 后端统一信封：{ code, msg, data }
    if (data && typeof data === 'object' && 'code' in data) {
      if (data.code === 200) {
        return data.data
      }
      return Promise.reject(
        normalizeError({
          msg: data.msg,
          code: data.code,
          response,
          config: response.config,
        }),
      )
    }

    return data
  },
  async (error) => {
    const config = error?.config as RequestConfig | undefined
    const status = error?.response?.status
    const url = config?.url ?? ''
    // 登录/刷新/登出不参与自动刷新，避免递归
    const isAuthCall = url.startsWith('/auth/') || url.startsWith('auth/')

    // 会话冲突（账号在其他设备登录）：旧 refresh 必然也会被拒绝，
    // 跳过自动刷新，直接提示并跳转登录页。
    // 登出请求除外：前端并发注销 access/refresh，先到的请求会清理会话，
    // 后到的请求可能收到会话冲突，此时属于正常登出流程，不应误报"被挤下线"。
    const authReason = error?.response?.headers?.['x-auth-reason']
    const isLogoutCall = url.startsWith('/auth/logout')
    if (status === 401 && authReason === 'session-conflict' && !isLogoutCall) {
      redirectToLogin('账号已在其他设备登录，请重新登录')
      return Promise.reject(normalizeError(error))
    }

    if (status === 401 && config && !config._retry && !isAuthCall) {
      config._retry = true
      refreshPromise ??= refreshAccessToken().finally(() => {
        refreshPromise = null
      })
      const refreshed = await refreshPromise
      if (refreshed?.accessToken) {
        config.headers = {
          ...(config.headers as Record<string, string>),
          Authorization: `Bearer ${refreshed.accessToken}`,
        }
        return request(config)
      }
      redirectToLogin(
        refreshed?.sessionConflict
          ? '账号已在其他设备登录，请重新登录'
          : undefined,
      )
      return Promise.reject(normalizeError(error))
    }

    const normalized = normalizeError(error)
    // 登录等认证接口由页面自行提示；其余请求统一在这里反馈错误
    if (!isAuthCall && !config?.silent) {
      ElMessage.error(normalized.message)
    }
    return Promise.reject(normalized)
  },
)

/**
 * 类型化 HTTP 客户端
 *
 * 响应拦截器已把 AxiosResponse 解包为 data.data，
 * 这里用一层薄封装把返回类型收敛成 Promise<T>，避免各 API 文件重复强转。
 */
export const http = {
  get<T>(url: string, config?: RequestConfig): Promise<T> {
    return request.get(url, config) as unknown as Promise<T>
  },
  post<T>(url: string, data?: unknown, config?: RequestConfig): Promise<T> {
    return request.post(url, data, config) as unknown as Promise<T>
  },
  put<T>(url: string, data?: unknown, config?: RequestConfig): Promise<T> {
    return request.put(url, data, config) as unknown as Promise<T>
  },
  delete<T>(url: string, config?: RequestConfig): Promise<T> {
    return request.delete(url, config) as unknown as Promise<T>
  },
}

export { request }
