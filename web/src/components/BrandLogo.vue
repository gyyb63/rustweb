<script setup lang="ts">
import { Leaf } from '@lucide/vue'
</script>

<template>
  <div class="brand">
    <span class="brand__mark">
      <Leaf :size="20" :stroke-width="2.2" />
    </span>
    <div class="brand__text">
      <p class="brand__name">本草云</p>
      <p class="brand__slogan">中药全流程管理平台</p>
    </div>
    <slot />
  </div>
</template>

<style scoped>
.brand {
  display: flex;
  align-items: center;
  gap: 12px;
  height: 64px;
  padding: 0 20px;
  border-bottom: 1px solid var(--bc-border);
}

.brand__mark {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 40px;
  height: 40px;
  border-radius: 12px;
  background: var(--bc-brand-gradient);
  box-shadow: 0 10px 15px -3px rgba(6, 95, 70, 0.4);
  color: #ffffff;
}

.brand__name {
  margin: 0;
  font-size: 16px;
  font-weight: 600;
  letter-spacing: -0.01em;
  line-height: 1.25;
}

.brand__slogan {
  margin: 0;
  font-size: 11px;
  line-height: 1.4;
  color: var(--bc-text-secondary);
}
</style>