import axios, { type AxiosInstance, type AxiosRequestConfig, type AxiosResponse } from 'axios'

const API_BASE = import.meta.env.VITE_API_BASE ?? ''

const request: AxiosInstance = axios.create({
  baseURL: API_BASE,
  timeout: 10000,
  headers: {
    'Content-Type': 'application/json',
  },
})

// 请求拦截器：自动注入 access token
request.interceptors.request.use(
  (config) => {
    const token = localStorage.getItem('access_token')
    if (token) {
      config.headers.Authorization = `Bearer ${token}`
    }
    return config
  },
  (error) => Promise.reject(error),
)

// 响应拦截器：统一处理 401（token 过期/无效）并返回业务数据
request.interceptors.response.use(
  (response: AxiosResponse) => {
    const { data } = response

    // 后端统一信封：{ code, msg, data }
    if (data && typeof data === 'object' && 'code' in data) {
      if (data.code === 200) {
        return data.data
      }
      // 业务错误：抛出，由调用方或统一错误处理捕获
      const err: any = new Error(data.msg ?? '请求失败')
      err.code = data.code
      err.response = response
      return Promise.reject(err)
    }

    return data
  },
  (error) => {
    const { response } = error

    // 401 未登录/token 过期：清理本地 token 并跳转登录页
    if (response && response.status === 401) {
      localStorage.removeItem('access_token')
      localStorage.removeItem('refresh_token')
      if (window.location.pathname !== '/login') {
        window.location.href = '/login'
      }
    }

    return Promise.reject(error)
  },
)

export { request }
export type { AxiosRequestConfig }
