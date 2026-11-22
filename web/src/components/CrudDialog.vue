<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import type { FormItemRule, FormRules } from 'element-plus'

/** 表单字段定义 */
export interface CrudField {
  /** 对应提交数据的 key */
  key: string
  /** 表单标签 */
  label: string
  /** 控件类型，默认 text */
  type?: 'text' | 'password' | 'number' | 'select'
  /** 是否必填 */
  required?: boolean
  /** select 的选项；value 为 null 表示"未分配/清空" */
  options?: Array<{ value: string | number | null; label: string }>
  /** 输入提示 */
  placeholder?: string
  /** 数字精度，默认 2 */
  precision?: number
  /** 文本最小字符数（如密码最小长度） */
  minLength?: number
  /** 文本最大字节数（按 UTF-8 计算，如 bcrypt 的 72 字节上限） */
  maxBytes?: number
}

const props = defineProps<{
  /** 弹窗是否可见 */
  modelValue: boolean
  /** 弹窗标题 */
  title: string
  /** 字段定义 */
  fields: CrudField[]
  /** 编辑时回填的数据 */
  initial: Record<string, unknown>
  /** 保存中 */
  saving?: boolean
}>()

const emit = defineEmits<{
  'update:modelValue': [value: boolean]
  /** 点击保存，抛出当前表单值 */
  submit: [value: Record<string, unknown>]
}>()

const formRef = ref<InstanceType<typeof import('element-plus')['ElForm']>>()
const form = ref<Record<string, unknown>>({})

/** 由字段定义生成校验规则 */
const rules = computed<FormRules>(() => {
  const result: FormRules = {}
  props.fields.forEach((field) => {
    const fieldRules: FormItemRule[] = []

    if (field.required) {
      fieldRules.push({
        required: true,
        message: `请输入${field.label}`,
        trigger: field.type === 'select' ? 'change' : 'blur',
      })
    }

    // 长度/字节限制统一用自定义校验：空值交给 required 规则，避免重复提示
    if (field.minLength || field.maxBytes) {
      fieldRules.push({
        validator: (_rule, value, callback) => {
          const text = String(value ?? '')
          if (!text) {
            callback()
            return
          }
          if (field.minLength && [...text].length < field.minLength) {
            callback(new Error(`${field.label}不能少于 ${field.minLength} 个字符`))
            return
          }
          const bytes = new TextEncoder().encode(text).length
          if (field.maxBytes && bytes > field.maxBytes) {
            callback(new Error(`${field.label}不能超过 ${field.maxBytes} 字节（约 24 个汉字）`))
            return
          }
          callback()
        },
        trigger: 'blur',
      })
    }

    if (fieldRules.length > 0) {
      result[field.key] = fieldRules
    }
  })
  return result
})

// 每次打开时重新回填，避免残留上一次编辑的数据
watch(
  () => props.modelValue,
  (visible) => {
    if (!visible) return
    form.value = { ...props.initial }
    formRef.value?.clearValidate()
  },
)

async function handleSubmit() {
  const valid = await formRef.value?.validate().catch(() => false)
  if (!valid) return
  emit('submit', { ...form.value })
}

function close() {
  emit('update:modelValue', false)
}
</script>

<template>
  <el-dialog
    :model-value="modelValue"
    :title="title"
    width="520px"
    @update:model-value="emit('update:modelValue', $event)"
  >
    <el-form ref="formRef" :model="form" :rules="rules" label-width="100px">
      <el-form-item
        v-for="field in fields"
        :key="field.key"
        :label="field.label"
        :prop="field.key"
      >
        <el-select
          v-if="field.type === 'select'"
          v-model="form[field.key]"
          :placeholder="field.placeholder"
        >
          <el-option
            v-for="option in field.options"
            :key="option.value"
            :value="option.value"
            :label="option.label"
          />
        </el-select>
        <el-input-number
          v-else-if="field.type === 'number'"
          v-model="form[field.key] as number"
          :min="0"
          :precision="field.precision ?? 2"
        />
        <el-input
          v-else-if="field.type === 'password'"
          v-model="form[field.key] as string"
          type="password"
          show-password
          autocomplete="new-password"
          :placeholder="field.placeholder"
        />
        <el-input v-else v-model="form[field.key] as string" :placeholder="field.placeholder" />
      </el-form-item>
    </el-form>
    <template #footer>
      <el-button @click="close">取消</el-button>
      <el-button type="primary" :loading="saving" @click="handleSubmit">保存</el-button>
    </template>
  </el-dialog>
</template>
