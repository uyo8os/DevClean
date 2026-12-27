import ts from 'typescript-eslint'
import vue from 'eslint-plugin-vue'
import js from '@eslint/js'
export default [js.configs.recommended,...ts.configs.recommended,...vue.configs['flat/essential'],{files:['**/*.vue'],languageOptions:{globals:{navigator:"readonly",HTMLElement:"readonly",setTimeout:"readonly",clearTimeout:"readonly"},parserOptions:{parser:ts.parser}}}]
