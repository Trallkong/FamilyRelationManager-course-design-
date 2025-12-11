<template>
  <EditorHeader />

  <section class="editor-main">
    <DrawPanel />
  </section>

  <SideBar />
  <InspectorBar />
</template>

<script setup lang="ts">
import EditorHeader from '../components/EditorHeader.vue';
import SideBar from '../components/SideBar.vue';
import InspectorBar from '../components/InspectorBar.vue';
import DrawPanel from '../components/DrawPanel.vue';
</script>

<style scoped>
.editor-main {
  display: flex;
  width: 100%;
  height: 800px;
}
</style>
