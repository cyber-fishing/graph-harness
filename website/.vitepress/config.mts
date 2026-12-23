import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { defineConfig } from 'vitepress'

const websiteDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')

export default defineConfig({
  srcDir: '../docs',
  base: '/graph-harness/',
  lang: 'zh-CN',
  title: 'graph-harness',
  description:
    'AI 时代语言无关的全栈架构边界、反水测试体系、Playwright 五维 UI 审计、LLM Agent 评测可观测与多平台发布原则。',
  cleanUrls: true,
  lastUpdated: true,

  vite: {
    resolve: {
      alias: [
        {
          find: /^vue\/server-renderer$/,
          replacement: path.resolve(websiteDir, 'node_modules/vue/server-renderer/index.mjs'),
        },
        { find: /^vue$/, replacement: path.resolve(websiteDir, 'node_modules/vue') },
      ],
      dedupe: ['vue'],
    },
    server: {
      fs: {
        allow: [websiteDir, path.resolve(websiteDir, '../docs')],
      },
    },
  },

  head: [
    ['link', { rel: 'icon', type: 'image/svg+xml', href: '/graph-harness/graph-harness.svg' }],
    ['meta', { name: 'theme-color', content: '#475896' }],
  ],

  markdown: {
    math: true,
    config(md) {
      const defaultFence = md.renderer.rules.fence
      md.renderer.rules.fence = (tokens, idx, options, env, self) => {
        const token = tokens[idx]
        if (token.info.trim() === 'mermaid') {
          const encoded = encodeURIComponent(token.content)
          return `<MermaidDiagram code="${encoded}" />\n`
        }
        return defaultFence
          ? defaultFence(tokens, idx, options, env, self)
          : self.renderToken(tokens, idx, options)
      }
    },
  },

  themeConfig: {
    logo: '/graph-harness.svg',
    siteTitle: 'graph-harness',

    nav: [
      { text: '核心逻辑与上手', link: '/getting-started' },
      { text: 'Part I · 架构与图化', link: '/01-immutability-first' },
      { text: 'Part II · 测试引擎', link: '/03-random-walk-and-invariants' },
      { text: 'Part III · 全栈防线', link: '/06-ui-audit-and-playwright-refactoring' },
      { text: 'Part IV · Agent 与运维', link: '/12-llm-agent-evals-and-observability' },
      {
        text: '直接可用资产',
        items: [
          {
            text: 'AI 原生 Skill (SKILL.md)',
            link: 'https://github.com/cyber-fishing/graph-harness/blob/main/skills/graph-harness/SKILL.md',
          },
          {
            text: '项目红线模板 (AGENTS.md)',
            link: 'https://github.com/cyber-fishing/graph-harness/blob/main/templates/AGENTS.md',
          },
        ],
      },
    ],

    sidebar: [
      {
        text: '快速理解与落地',
        items: [
          { text: '逻辑总览与 3 分钟上手', link: '/getting-started' },
        ],
      },
      {
        text: 'Part I · 架构底座与程序图化',
        items: [
          { text: '01 · 先把“不变的”和“会变的”切开', link: '/01-immutability-first' },
          { text: '02 · 怎么把程序画成图', link: '/02-program-as-graph' },
        ],
      },
      {
        text: 'Part II · 核心测试引擎与反水测试',
        items: [
          { text: '03 · 图上随机行走与反水测试铁律', link: '/03-random-walk-and-invariants' },
          { text: '04 · 双覆盖率、种 Bug 自证与防共谋', link: '/04-coverage-and-mutation' },
          { text: '05 · 分级落地：保住速度与表现力', link: '/05-progressive-adoption' },
        ],
      },
      {
        text: 'Part III · 全栈质量防线',
        items: [
          { text: '06 · Playwright 与五维 UI 审计改造', link: '/06-ui-audit-and-playwright-refactoring' },
          { text: '07 · 真实猎虫账本与业界顶尖经验', link: '/07-real-bugs-and-industry-playbook' },
          { text: '09 · 机械架构治理、契约与反 Flaky', link: '/09-governance-contracts-and-hygiene' },
          { text: '10 · CI 分层、字节 Fuzz、性能与安全', link: '/10-deep-testing-perf-and-security' },
          { text: '11 · 升级迁移、真机接缝与 UX 减法', link: '/11-upgrades-migrations-seams-and-ux' },
        ],
      },
      {
        text: 'Part IV · AI Agent 与发版运维',
        items: [
          { text: '08 · macOS 交叉编译、上游追踪与 Dependabot', link: '/08-living-project-ci-and-deps' },
          { text: '12 · LLM Agent 工具调用、Evals 与可观测性', link: '/12-llm-agent-evals-and-observability' },
          { text: '13 · 多平台打包、签名公证与防劫持更新', link: '/13-multiplatform-packaging-signing-and-release' },
          { text: '14 · 超大规模仓库的 PR、CI 与 DevOps', link: '/14-hyperscale-repo-ci-and-devops' },
        ],
      },
    ],

    search: {
      provider: 'local',
      options: {
        translations: {
          button: {
            buttonText: '搜索原则与案例',
            buttonAriaLabel: '搜索原则与案例',
          },
          modal: {
            noResultsText: '未找到相关内容',
            resetButtonTitle: '清除查询条件',
            footer: {
              selectText: '选择',
              navigateText: '切换',
              closeText: '关闭',
            },
          },
        },
      },
    },

    socialLinks: [
      { icon: 'github', link: 'https://github.com/cyber-fishing/graph-harness' },
    ],

    editLink: {
      pattern: 'https://github.com/cyber-fishing/graph-harness/edit/main/docs/:path',
      text: '在 GitHub 上编辑此页',
    },

    outline: { label: '本页目录', level: [2, 3] },
    docFooter: { prev: '上一篇', next: '下一篇' },
    lastUpdated: { text: '最后更新' },
    returnToTopLabel: '回到顶部',
    sidebarMenuLabel: '目录',
    darkModeSwitchLabel: '外观',
    footer: {
      message: '纯原则 · 语言无关 · 从真实大型项目提炼的 AI 时代工程与测试体系',
      copyright: 'Copyright © cyber-fishing/graph-harness',
    },
  },
})
