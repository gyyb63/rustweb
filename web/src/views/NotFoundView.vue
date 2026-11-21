<script setup lang="ts">
import { useRouter } from 'vue-router'

const router = useRouter()
</script>

<template>
  <div class="not-found">
    <p class="not-found__code">404</p>
    <h1 class="not-found__title">页面不存在</h1>
    <p class="not-found__desc">您访问的页面可能已被移除，或地址输入有误。</p>
    <el-button type="primary" @click="router.push('/dashboard')">返回工作台</el-button>
  </div>
</template>

<style scoped>
.not-found {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  min-height: 60vh;
  text-align: center;
}

.not-found__code {
  margin: 0;
  font-size: 96px;
  font-weight: 700;
  line-height: 1;
  color: var(--bc-brand);
  opacity: 0.35;
}

.not-found__title {
  margin: 12px 0 8px;
  font-size: 24px;
  color: var(--bc-text);
}

.not-found__desc {
  margin: 0 0 24px;
  font-size: 14px;
  color: var(--bc-text-secondary);
}
</style>
