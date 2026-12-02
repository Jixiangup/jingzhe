import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { defineEcConfig } from '@astrojs/starlight/expressive-code';

const loadTheme = (filename) =>
  JSON.parse(readFileSync(resolve(process.cwd(), 'src/styles', filename), 'utf8'));

export default defineEcConfig({
  themes: [loadTheme('graphite-dark.json'), loadTheme('graphite-light.json')],
  styleOverrides: {
    borderRadius: '0px',
    borderWidth: '1px',
    borderColor: ['#3B3A38', '#D9D7D4'],
    codeFontFamily:
      'ui-monospace, "SFMono-Regular", "Cascadia Code", "Roboto Mono", Menlo, monospace',
    codeFontSize: '0.875rem',
    codeLineHeight: '1.75',
    codePaddingBlock: '1.15rem',
    codePaddingInline: '1.25rem',
    codeBackground: ['#1B1A18', '#ECEBE8'],
    codeForeground: ['#ECEBE8', '#1F1E1C'],
    uiFontFamily:
      '"Avenir Next", "Helvetica Neue", "PingFang SC", "Hiragino Sans GB", "Noto Sans SC", sans-serif',
  },
});
