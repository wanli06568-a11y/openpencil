import { defineConfig } from 'vitest/config';
import vue from '@vitejs/plugin-vue';
import { fileURLToPath } from 'node:url';
import { resolve } from 'node:path';
const here = fileURLToPath(new URL('.', import.meta.url));
export default defineConfig({
  plugins: [vue()],
  test: { environment: 'jsdom', globals: true },
  resolve: { alias: {
    '@zseven-w/op-studio-web-sdk': resolve(here, '../op-studio-web-sdk/src/index.ts'),
    'virtual:op_web_sdk_wasm': resolve(here, '../op-studio-web-sdk/test/wasm-stub.ts'),
  } },
});
