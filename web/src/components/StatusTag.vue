<script setup lang="ts">
import type { TagTone } from '@/types'

defineProps<{
  /** 语义色调 */
  tone: TagTone
}>()
</script>

<template>
  <el-tag class="status-tag" :class="`status-tag--${tone}`" size="small" round disable-transitions>
    <span class="status-tag__dot" aria-hidden="true" />
    <slot />
  </el-tag>
</template>

<style scoped>
.status-tag {
  gap: 6px;
  border-width: 1px;
  background-color: var(--tag-bg);
  color: var(--tag-fg);
  border-color: var(--tag-border);
}

.status-tag__dot {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background-color: currentColor;
}

.status-tag--emerald {
  --tag-bg: rgba(16, 185, 129, 0.1);
  --tag-fg: #34d399;
  --tag-border: rgba(16, 185, 129, 0.2);
}

.status-tag--teal {
  --tag-bg: rgba(20, 184, 166, 0.1);
  --tag-fg: #5eead4;
  --tag-border: rgba(20, 184, 166, 0.2);
}

.status-tag--amber {
  --tag-bg: rgba(245, 158, 11, 0.1);
  --tag-fg: #fbbf24;
  --tag-border: rgba(245, 158, 11, 0.2);
}

.status-tag--rose {
  --tag-bg: rgba(244, 63, 94, 0.1);
  --tag-fg: #fb7185;
  --tag-border: rgba(244, 63, 94, 0.2);
}

.status-tag--sky {
  --tag-bg: rgba(14, 165, 233, 0.1);
  --tag-fg: #7dd3fc;
  --tag-border: rgba(14, 165, 233, 0.2);
}

.status-tag--slate {
  --tag-bg: rgba(100, 116, 139, 0.1);
  --tag-fg: #cbd5e1;
  --tag-border: rgba(100, 116, 139, 0.2);
}
</style>