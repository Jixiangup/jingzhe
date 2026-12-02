import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';

const site = 'https://jingzhe.liujixiang.me';

export default defineConfig({
  site,
  integrations: [
    starlight({
      title: 'Jingzhe',
      description: 'Declarative, async, type-safe Rust Telegram Bot API library.',
      defaultLocale: 'root',
      locales: {
        root: { label: 'English', lang: 'en' },
        'zh-cn': { label: '简体中文', lang: 'zh-CN' },
      },
      favicon: '/favicon.svg',
      head: [
        {
          tag: 'link',
          attrs: { rel: 'icon', type: 'image/x-icon', href: '/favicon.ico' },
        },
        {
          tag: 'link',
          attrs: { rel: 'apple-touch-icon', sizes: '180x180', href: '/apple-touch-icon.png' },
        },
        {
          tag: 'link',
          attrs: { rel: 'manifest', href: '/site.webmanifest' },
        },
        {
          tag: 'meta',
          attrs: { name: 'theme-color', content: '#1F1E1C' },
        },
        {
          tag: 'meta',
          attrs: { property: 'og:image', content: `${site}/icon-512.png` },
        },
        {
          tag: 'meta',
          attrs: { property: 'og:image:alt', content: 'Jingzhe brand mark' },
        },
        {
          tag: 'meta',
          attrs: { name: 'twitter:card', content: 'summary' },
        },
      ],
      social: [
        {
          icon: 'github',
          label: 'GitHub',
          href: 'https://github.com/Jixiangup/jingzhe',
        },
      ],
      editLink: {
        baseUrl: 'https://github.com/Jixiangup/jingzhe/edit/main/website/',
      },
      customCss: ['./src/styles/custom.css'],
      components: {
        Header: './src/components/Header.astro',
        Hero: './src/components/Hero.astro',
        SiteTitle: './src/components/SiteTitle.astro',
      },
      sidebar: [
        {
          label: 'Getting started',
          translations: { 'zh-CN': '开始' },
          items: [
            { label: 'Overview', translations: { 'zh-CN': '概览' }, link: '/' },
            { label: 'Installation', translations: { 'zh-CN': '安装' }, link: '/getting-started/installation/' },
            { label: 'Quick start', translations: { 'zh-CN': '快速开始' }, link: '/getting-started/quick-start/' },
          ],
        },
        {
          label: 'AI skill',
          translations: { 'zh-CN': 'AI Skill' },
          items: [
            { label: 'Overview', translations: { 'zh-CN': '概览' }, link: '/skill/overview/' },
            { label: 'Use the skill', translations: { 'zh-CN': '使用 Skill' }, link: '/skill/quick-start/' },
            { label: 'Context and state', translations: { 'zh-CN': 'Context 与 State' }, link: '/skill/context-state/' },
            { label: 'Development patterns', translations: { 'zh-CN': '开发模式' }, link: '/skill/patterns/' },
            { label: 'Review checklist', translations: { 'zh-CN': '检查清单' }, link: '/skill/checklist/' },
          ],
        },
        {
          label: 'Core features',
          translations: { 'zh-CN': '核心功能' },
          items: [
            { label: 'API requests', translations: { 'zh-CN': 'API 请求' }, link: '/guide/api-requests/' },
            { label: 'Commands and state', translations: { 'zh-CN': '命令与状态' }, link: '/guide/commands/' },
            { label: 'Typed events', translations: { 'zh-CN': '类型化事件' }, link: '/guide/events/' },
            { label: 'Keyboards and callbacks', translations: { 'zh-CN': '键盘与回调' }, link: '/guide/keyboards/' },
            { label: 'Files and Mini Apps', translations: { 'zh-CN': '文件与 Mini App' }, link: '/guide/files/' },
          ],
        },
        {
          label: 'Runtime and deployment',
          translations: { 'zh-CN': '运行与部署' },
          items: [
            { label: 'Long polling', translations: { 'zh-CN': '长轮询' }, link: '/guide/polling/' },
            { label: 'Webhook', translations: { 'zh-CN': 'Webhook' }, link: '/guide/webhook/' },
            { label: 'Custom Bot API server', translations: { 'zh-CN': '自定义 Bot API 服务器' }, link: '/guide/custom-api-server/' },
            { label: 'HTTP backends and TLS', translations: { 'zh-CN': 'HTTP 后端与 TLS' }, link: '/guide/http/' },
            { label: 'Configuration and logging', translations: { 'zh-CN': '配置与日志' }, link: '/guide/configuration/' },
          ],
        },
        {
          label: 'Resources',
          translations: { 'zh-CN': '资源' },
          items: [
            { label: 'Examples', translations: { 'zh-CN': '示例' }, link: '/reference/examples/' },
            { label: 'Contributing', translations: { 'zh-CN': '参与贡献' }, link: '/contributing/' },
            {
              label: 'Rust API reference',
              translations: { 'zh-CN': 'Rust API 参考' },
              link: 'https://docs.rs/jingzhe/0.2.0/jingzhe/',
              attrs: { target: '_blank', rel: 'noreferrer' },
            },
            {
              label: 'Telegram Bot API',
              translations: { 'zh-CN': 'Telegram Bot API' },
              link: 'https://core.telegram.org/bots/api',
              attrs: { target: '_blank', rel: 'noreferrer' },
            },
          ],
        },
      ],
    }),
  ],
});
