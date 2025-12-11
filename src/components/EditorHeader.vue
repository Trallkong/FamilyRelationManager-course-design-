<template>
  <header class="editor-header">
    <h1>家庭关系编辑器</h1>
    <el-input
      v-model="searchQuery"
      placeholder="请输入人名进行搜索"
      clearable
      @keyup.enter="onSearch"
      :prefix-icon="Search"
      style="width: 300px; margin-right: 20px;"
    ></el-input>
  </header>
</template>

<script setup lang="ts">
import { ref } from 'vue';
import { Search } from '@element-plus/icons-vue';

const searchQuery = ref('');
const onSearch = () => {
  console.log('搜索内容:', searchQuery.value);
  // 在这里添加搜索逻辑
};
</script>

<style scoped>
.editor-header {
  display: flex;
  width: 100%;
  height: 60px; /* 或使用 4rem 等相对单位 */
  justify-content: space-between;
  align-items: center;

  background-color: #f8f9fa; /* 浅灰背景，更现代 */
  border-bottom: 1px solid #e0e0e0; /* 底部细线分隔 */
  box-shadow: 0 2px 4px rgba(0, 0, 0, 0.05); /* 轻微阴影提升层次感 */
  font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
}

.editor-header h1 {
  margin-left: 20px;
  margin-bottom: 20px;
  font-size: 1.25rem; /* 约 20px，适合标题 */
  font-weight: 600;
  color: #333;
}
</style>
