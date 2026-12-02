# Jingzhe documentation

Official documentation for Jingzhe, built with Astro and Starlight. Bun manages dependencies and project scripts.

## Languages

- English: `/`
- Simplified Chinese: `/zh-cn/`

The default locale is English. Chinese pages live under `src/content/docs/zh-cn/`; English pages live directly under `src/content/docs/`.

## Local development

```sh
bun install
bun run dev
```

Astro prints the local development URL. The browser reloads when content changes.

## Check and build

```sh
bun run check
bun run build
```

Static output is written to `dist/`. The production site URL is configured as `https://jingzhe.liujixiang.me` in `astro.config.mjs`.

## Content structure

- `src/content/docs/`: English Markdown and MDX pages.
- `src/content/docs/zh-cn/`: Simplified Chinese translations.
- `src/components/Hero.astro`: localized homepage hero, quick-start code, and Graphite scale.
- `src/styles/custom.css`: Starlight theme overrides and Graphite colors.
- `src/styles/graphite-*.json`: dark and light syntax-highlighting themes.
- `astro.config.mjs`: locales, navigation, and Starlight integration.
- `ec.config.mjs`: Expressive Code configuration.
- `../examples/`: runnable examples linked from the documentation.

When adding a page, create the English file and the matching Chinese file under `zh-cn/`. Add the navigation entry to `astro.config.mjs` with a `translations` value for `zh-CN`.

## GitHub Pages deployment

`.github/workflows/deploy-website.yml` builds the site with Bun and deploys `website/dist/` through GitHub Pages whenever `main` changes under `website/`.

The repository must use **GitHub Actions** as the Pages source. The custom domain is stored in `public/CNAME` as `jingzhe.liujixiang.me`.

DNS should contain a CNAME record:

```text
jingzhe.liujixiang.me -> jixiangup.github.io
```

If Bun is not on `PATH`, add its install directory to the shell configuration:

```sh
export PATH="$HOME/.bun/bin:$PATH"
```
