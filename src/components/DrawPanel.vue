<template>
  <div class="tree-view">
    <relation-graph ref="graph" :options="options">
      <template #node="{ node }">
        <div class="node-content">
          <div class="node-text-horizontal">{{ (node as any).text }}</div>
        </div>
      </template>
    </relation-graph>
  </div>
</template>

<script setup lang="ts">
import RelationGraph from 'relation-graph-vue3';
import { onMounted, ref, watch } from 'vue';
import { getPersonRelations, getRelationGraphJson } from '../utils';
import { GlobalStore } from '../stores';

const globalStore = GlobalStore();

const graph = ref<InstanceType<typeof RelationGraph>>();
const options = {
  defaultExpandHolderPosition: "bottom" as const,
  layouts: [
    {
      layoutName: 'tree',
      from: 'top',
      label: 'Tree'
    }
  ],
  miniToolbarPosition: 'bottom' as const,
  defaultNodeWidth: 120,
  defaultNodeHeight: 60
}

// 监听当前选中人物的变化
watch(() => globalStore.currentPerson, async (newPerson) => {
  console.log('currentPerson changed:', newPerson);

  if (newPerson && graph.value) {
    const packedPersons = await getPersonRelations(newPerson.id)
    if (packedPersons) {
      const jsonData = await getRelationGraphJson(packedPersons)
      graph.value.setJsonData(jsonData);
    }
  } else if (!newPerson && graph.value) {
    // 当前选中人物为 null 时，清空画布
    graph.value.setJsonData({
      rootId: '',
      nodes: [],
      lines: []
    });
  }
})

onMounted(async () => {
  if (globalStore.currentPerson) {
    const packedPersons = await getPersonRelations(globalStore.currentPerson.id)
    if (packedPersons) {
      const jsonData = await getRelationGraphJson(packedPersons)
      graph.value?.setJsonData(jsonData);
    }
  } else if (graph.value) {
    // 初始化时如果没有选中人物，清空画布
    graph.value.setJsonData({
      rootId: '',
      nodes: [],
      lines: []
    });
  }
});
</script>

<style scoped>
.tree-view {
  width: 100%;
  height: calc(100vh - 100px);
  border: 1px solid #ccc;
}

.node-content {
  width: 120px;
  height: 60px;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 5px;
  box-sizing: border-box;
}

.node-text-horizontal {
  writing-mode: horizontal-tb;
  text-orientation: mixed;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  text-align: center;
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
}
</style>