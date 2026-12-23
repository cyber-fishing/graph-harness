<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'

const props = defineProps<{
  code: string
}>()

const svg = ref('')
const error = ref('')
const raw = ref('')
let observer: MutationObserver | null = null
let seq = 0

async function renderDiagram() {
  if (typeof window === 'undefined') return
  const source = decodeURIComponent(props.code)
  raw.value = source

  try {
    const { default: mermaid } = await import('mermaid')
    const isDark = document.documentElement.classList.contains('dark')
    mermaid.initialize({
      startOnLoad: false,
      securityLevel: 'loose',
      theme: 'base',
      fontFamily:
        '-apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC", "Hiragino Sans GB", "Noto Sans CJK SC", sans-serif',
      themeVariables: isDark
        ? {
            darkMode: true,
            background: '#181a20',
            primaryColor: '#232730',
            primaryTextColor: '#e4e7ef',
            primaryBorderColor: '#4a5570',
            lineColor: '#8b9ee0',
            secondaryColor: '#1e2128',
            tertiaryColor: '#16181d',
            edgeLabelBackground: '#181a20',
            clusterBkg: '#16181d',
            clusterBorder: '#323745',
          }
        : {
            darkMode: false,
            background: '#f6f7f9',
            primaryColor: '#ffffff',
            primaryTextColor: '#1f2430',
            primaryBorderColor: '#8b98b8',
            lineColor: '#475896',
            secondaryColor: '#f2f4f7',
            tertiaryColor: '#ffffff',
            edgeLabelBackground: '#f6f7f9',
            clusterBkg: '#f2f4f7',
            clusterBorder: '#dce0e9',
          },
    })

    seq += 1
    const id = `gh-mermaid-${Math.random().toString(36).slice(2, 9)}-${seq}`
    const rendered = await mermaid.render(id, source)
    svg.value = rendered.svg
    error.value = ''
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
  }
}

onMounted(() => {
  void renderDiagram()
  observer = new MutationObserver(() => {
    void renderDiagram()
  })
  observer.observe(document.documentElement, {
    attributes: true,
    attributeFilter: ['class'],
  })
})

onBeforeUnmount(() => {
  observer?.disconnect()
  observer = null
})

watch(
  () => props.code,
  () => {
    void renderDiagram()
  },
)
</script>

<template>
  <div class="gh-mermaid-frame">
    <div v-if="svg" class="gh-mermaid-svg" v-html="svg" />
    <pre v-else-if="error" class="gh-mermaid-fallback"><code>{{ raw }}</code></pre>
    <div v-else class="gh-mermaid-loading">图表渲染中…</div>
  </div>
</template>
