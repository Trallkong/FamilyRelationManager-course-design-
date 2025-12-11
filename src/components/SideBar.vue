<!-- src/components/Sidebar.vue -->
<template>
  <aside class="sidebar" :class="{ 'sidebar--collapsed': isCollapsed }">
    <div class="sidebar__header">
      <button @click="toggleSidebar" class="sidebar__toggle-btn" aria-label="切换侧边栏">
        {{ isCollapsed ? '▶' : '◀' }}
      </button>
      <span v-if="!isCollapsed">人物管理</span>
    </div>
    <div class="sidebar-content" v-if="!isCollapsed">
      <div class="edit-btns">
        <button @click="addPerson" class="action-button">
          <span class="button-icon">+</span>
          添加人物
        </button>
        <button @click="deletePerson" class="action-button">
          <span class="button-icon">-</span>
          删除人物
        </button>
      </div>
      <div class="person-list-container">
        <ul class="person-list">
          <li v-for="person in globalStore.persons" :key="person.id" class="person-item">
            <button 
              @click="personChoose(person)"
              :class="{ 'person-list__btn--selected': selectedPerson?.id === person.id }"
              class="person-button"
            >
              <span class="person-avatar-placeholder">👤</span>
              <span class="person-name">{{ person.name }}</span>
            </button>
          </li>
        </ul>
      </div>
    </div>
  </aside>
  <AddPersonDialog ref="addPersonDialog" />
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useTemplateRef } from 'vue'
import type { Person } from '../types'
import AddPersonDialog from './AddPersonDialog.vue'
import { GlobalStore } from '../stores'
import { fetchPersons } from '../api'
import { invoke } from '@tauri-apps/api/core'

// 全局状态管理
const globalStore = GlobalStore();

// 响应式状态：是否折叠
const isCollapsed = ref(false)

const selectedPerson = ref<Person | null>(null)

// 切换侧边栏状态
const toggleSidebar = () => {
  isCollapsed.value = !isCollapsed.value
}

// 选择人物
const personChoose = (person: Person) => {
  console.log('选择了人物ID:', person.id)
  // 更新本地选中和全局当前人物，供检查器使用
  selectedPerson.value = person
  globalStore.currentPerson = person
}

const dialogRef = useTemplateRef('addPersonDialog')

// 添加人物
const addPerson = () => {
  dialogRef.value?.openDialog()
}

// 删除人物
const deletePerson = async () => { // 添加 async 关键字
  console.log('删除人物')
  // 在这里添加删除人物的逻辑
  if (selectedPerson.value?.id) {
    try {
      await invoke('remove_person_by_id', {
        id: selectedPerson.value.id
      });
      selectedPerson.value = null;
      globalStore.currentPerson = null;
      // 刷新人物列表
      await fetchPersons();
    } catch (err) {
      console.log('删除人物出错:', err);
    }
  }
}

onMounted(() => {
  console.log('侧边栏已挂载')
  fetchPersons();

  console.log('当前人物列表:', globalStore.persons);
})
</script>

<style scoped>
.sidebar {
  width: 350px;
  background: linear-gradient(135deg, rgba(44, 62, 80, 0.85) 0%, rgba(26, 37, 48, 0.85) 100%);
  color: white;
  height: calc(100vh - 70px);
  position: fixed;
  top: 70px;
  left: 0;
  transition: all 0.3s ease;
  overflow: hidden;
  z-index: 1000;
  box-shadow: 2px 0 15px rgba(0, 0, 0, 0.4);
  backdrop-filter: blur(15px);
  border-right: 1px solid rgba(255, 255, 255, 0.1);
}

.sidebar--collapsed {
  width: 60px;
}

.sidebar__header {
  padding: 16px;
  display: flex;
  justify-content: space-between;
  align-items: center;
  font-weight: bold;
  border-bottom: 1px solid rgba(255, 255, 255, 0.15);
  background: rgba(0, 0, 0, 0.2);
}

.sidebar__toggle-btn {
  position: relative;
  background: none;
  border: none;
  color: white;
  cursor: pointer;
  font-size: 14px;
  width: 28px;
  height: 28px;
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: 6px;
  transition: all 0.2s;
}

.sidebar__toggle-btn:hover {
  background-color: rgba(255, 255, 255, 0.15);
  transform: scale(1.05);
}

.sidebar-content {
  padding: 24px 20px;
  height: calc(100% - 60px);
  display: flex;
  flex-direction: column;
}

.edit-btns {
  display: flex;
  gap: 10px;
  margin-bottom: 25px;
}

.action-button {
  flex: 1;
  background: rgba(255, 255, 255, 0.08);
  border: 1px solid rgba(255, 255, 255, 0.05);
  color: white;
  padding: 12px 16px;
  cursor: pointer;
  font-size: 14px;
  border-radius: 10px;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 5px;
  transition: all 0.3s;
  font-weight: 500;
}

.action-button:hover {
  background: rgba(255, 255, 255, 0.15);
  transform: translateY(-2px);
  box-shadow: 0 4px 8px rgba(0, 0, 0, 0.15);
}

.button-icon {
  font-weight: bold;
}

.person-list-container {
  flex: 1;
  overflow-y: auto;
}

.person-list {
  list-style: none;
  padding: 0;
  margin: 0;
}

.person-item {
  margin-bottom: 12px;
}

.person-button {
  width: 100%;
  background: rgba(255, 255, 255, 0.08);
  border: 1px solid rgba(255, 255, 255, 0.05);
  color: white;
  text-align: left;
  cursor: pointer;
  font-size: 14px;
  border-radius: 10px;
  padding: 12px 16px;
  display: flex;
  align-items: center;
  transition: all 0.3s;
}

.person-button:hover {
  background: rgba(255, 255, 255, 0.15);
  transform: translateY(-2px);
  box-shadow: 0 4px 8px rgba(0, 0, 0, 0.15);
}

.person-list__btn--selected {
  background: rgba(100, 150, 255, 0.6) !important;
}

.person-avatar-placeholder {
  margin-right: 10px;
  font-size: 20px;
}

.person-name {
  flex: 1;
}
</style>