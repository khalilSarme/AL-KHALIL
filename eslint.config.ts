import { globalIgnores } from 'eslint/config'
import { defineConfigWithVueTs, vueTsConfigs } from '@vue/eslint-config-typescript'
import pluginVue from 'eslint-plugin-vue'
import skipFormatting from '@vue/eslint-config-prettier/skip-formatting'

export default defineConfigWithVueTs(
  {
    name: 'app/files-to-lint',
    files: ['**/*.{ts,mts,tsx,vue}'],
  },

  globalIgnores(['**/dist/**', '**/dist-ssr/**', '**/coverage/**']),

  ...pluginVue.configs['flat/essential'],
  vueTsConfigs.recommended,

  {
    name: 'app/ui-primitives',
    // Single-word UI primitives (Reveal, Tag, …) are idiomatic in a ui/ folder.
    files: ['src/components/ui/**/*.vue'],
    rules: {
      'vue/multi-word-component-names': 'off',
    },
  },

  {
    name: 'dashboard/in-place-editors',
    // The dashboard editors intentionally edit the reactive store object
    // passed from their parent views (state.content…): they are local-only
    // form editors for that single object, not reusable components, and
    // the store dirty-checks by comparing JSON snapshots. Emitting an
    // update per field would add boilerplate without changing behaviour.
    files: ['dashboard/src/components/*Editor.vue'],
    rules: {
      'vue/no-mutating-props': 'off',
    },
  },

  skipFormatting,
)
