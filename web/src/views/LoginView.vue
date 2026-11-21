<template>
  <div class="login-page">
    <div class="login-bg">
      <div class="login-glow login-glow--a" aria-hidden="true" />
      <div class="login-glow login-glow--b" aria-hidden="true" />
      <div class="login-glow login-glow--c" aria-hidden="true" />
    </div>

    <div class="login-card">
      <button
        type="button"
        class="theme-toggle"
        :aria-label="theme === 'dark' ? '切换浅色主题' : '切换深色主题'"
        @click="toggleTheme"
      >
        <Sun v-if="theme === 'dark'" :size="18" />
        <Moon v-else :size="18" />
      </button>

      <div class="login-card__header">
        <div class="login-card__brand">
          <LeafIcon :size="24" :stroke-width="2.2" />
          <div>
            <p class="brand__name">本草云</p>
            <p class="brand__slogan">中药全流程管理平台</p>
          </div>
        </div>
        <div class="login-card__title">管理后台登录</div>
        <p class="login-card__subtitle">请输入您的账号和密码</p>
      </div>

      <el-form
        ref="formRef"
        :model="form"
        :rules="rules"
        label-position="top"
        label-width="auto"
        class="login-form"
        @keyup.enter="handleLogin"
      >
        <el-form-item label="账号" prop="username">
          <el-input
            v-model="form.username"
            placeholder="请输入账号"
            prefix-icon="user"
            clearable
          />
        </el-form-item>

        <el-form-item label="密码" prop="password">
          <el-input
            v-model="form.password"
            placeholder="请输入密码"
            show-password
            prefix-icon="lock"
            clearable
            type="password"
          />
        </el-form-item>

        <el-form-item>
          <el-button
            type="primary"
            :loading="loading"
            @click="handleLogin"
            class="login-btn"
          >
            登录
          </el-button>
        </el-form-item>
      </el-form>

      <div class="login-card__footer">
        <p class="hint">示例账号：admin / 123456</p>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { Leaf, Moon, Sun } from '@lucide/vue'
import { ElMessage } from 'element-plus'
import type { FormRules } from 'element-plus'
import { login } from '@/api/auth'
import { setTokens } from '@/utils/token'
import { useTheme } from '@/composables/useTheme'

const LeafIcon = Leaf
const { theme, toggleTheme } = useTheme()
const router = useRouter()
const route = useRoute()
const formRef = ref<InstanceType<typeof import('element-plus')['ElForm']>>()

const loading = ref(false)
const form = ref({
  username: '',
  password: '',
})

/** 表单校验规则：账号与密码必填 */
const rules: FormRules = {
  username: [{ required: true, message: '请输入账号', trigger: 'blur' }],
  password: [{ required: true, message: '请输入密码', trigger: 'blur' }],
}

/** 只允许站内路径，避免 redirect 参数被用于开放重定向 */
function resolveRedirect(): string {
  const target = route.query.redirect
  if (typeof target !== 'string') return '/dashboard'
  if (!target.startsWith('/') || target.startsWith('//') || target.startsWith('/login')) {
    return '/dashboard'
  }
  return target
}

async function handleLogin() {
  await formRef.value?.validate(async (valid) => {
    if (!valid) return

    loading.value = true
    try {
      const res = await login(form.value)
      setTokens(res.access_token, res.refresh_token)
      ElMessage.success(`欢迎，${res.user.username}`)
      void router.push(resolveRedirect())
    } catch (err: any) {
      ElMessage.error(err?.message || '登录失败')
    } finally {
      loading.value = false
    }
  })
}
</script>

<style scoped>
.login-page {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: center;
  min-height: 100vh;
  background: var(--bc-page);
  overflow: hidden;
}

/* 背景装饰光晕 */
.login-bg {
  position: absolute;
  inset: 0;
  z-index: 0;
  overflow: hidden;
}

.login-glow {
  position: absolute;
  border-radius: 50%;
  filter: blur(80px);
  opacity: 0.35;
  animation: login-glow-pulse 8s ease-in-out infinite;
}

.login-glow--a {
  top: -10%;
  left: -10%;
  width: 400px;
  height: 400px;
  background: var(--bc-brand-gradient);
  animation-delay: 0s;
}

.login-glow--b {
  bottom: -10%;
  right: -10%;
  width: 500px;
  height: 500px;
  background: linear-gradient(135deg, #14b8a6 0%, #0ea5e9 100%);
  animation-delay: -2s;
}

.login-glow--c {
  top: 30%;
  left: 40%;
  width: 300px;
  height: 300px;
  background: linear-gradient(135deg, #fbbf24 0%, #fb7185 100%);
  animation-delay: -4s;
}

@keyframes login-glow-pulse {
  0%, 100% {
    transform: translate(0, 0) scale(1);
    opacity: 0.35;
  }
  50% {
    transform: translate(20px, -30px) scale(1.1);
    opacity: 0.5;
  }
}

.login-card {
  position: relative;
  z-index: 1;
  width: 100%;
  max-width: 420px;
  padding: 40px 32px;
  border: 1px solid var(--bc-border);
  border-radius: var(--bc-radius);
  background: var(--bc-surface);
  box-shadow: 0 20px 40px rgba(2, 6, 23, 0.6);
}

[data-theme="light"] .login-card {
  box-shadow: 0 20px 40px rgba(2, 6, 23, 0.1);
}

/* 登录页也要能切换主题，位置与登录卡片右上角对齐 */
.theme-toggle {
  position: absolute;
  top: 16px;
  right: 16px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 36px;
  height: 36px;
  border: 0;
  border-radius: 8px;
  background: transparent;
  color: var(--bc-text-muted);
  cursor: pointer;
  transition: background-color 0.2s, color 0.2s;
}

.theme-toggle:hover {
  background-color: var(--bc-surface-hover);
  color: var(--bc-text);
}

.login-card__header {
  text-align: center;
  margin-bottom: 32px;
}

.login-card__brand {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 10px;
  margin-bottom: 16px;
}

.brand__name {
  margin: 0;
  font-size: 18px;
  font-weight: 700;
  color: var(--bc-text);
  letter-spacing: -0.01em;
}

.brand__slogan {
  margin: 2px 0 0;
  font-size: 11px;
  color: var(--bc-text-muted);
}

.login-card__title {
  margin: 0 0 6px;
  font-size: 20px;
  font-weight: 600;
  letter-spacing: -0.01em;
  color: var(--bc-text);
}

.login-card__subtitle {
  margin: 0;
  font-size: 13px;
  color: var(--bc-text-secondary);
}

.login-form {
  margin-bottom: 24px;
}

.login-btn {
  width: 100%;
  height: 48px;
  font-size: 15px;
  font-weight: 600;
}

.login-card__footer {
  margin-top: 28px;
  text-align: center;
}

.hint {
  font-size: 12px;
  color: var(--bc-text-muted);
}
</style>
