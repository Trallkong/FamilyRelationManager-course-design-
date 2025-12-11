<template>
  <aside class="inspector-bar" :class="{ 'inspector-bar--collapsed': isCollapsed }">
    <div class="inspector-header">
      <button @click="toggleSidebar" class="inspector-toggle-btn" aria-label="切换检查器">
        {{ isCollapsed ? '◀' : '▶' }}
      </button>
      <span v-if="!isCollapsed">检查器</span>
    </div>

    <!-- 只有在展开并且有当前选中人物时才渲染检查器内容 -->
    <div v-if="!isCollapsed && globalStore.currentPerson" class="inspector-content">
      <div class="person-avatar">
        <div class="avatar-placeholder">👤</div>
      </div>
      <h3 class="inspector-title">{{ globalStore.currentPerson.name }} (ID: {{ globalStore.currentPerson.id }})</h3>
      <div class="inspector-fields">
        <div class="inspector-field">
          <label class="field-label">年龄：</label>
          <span class="field-value">{{ globalStore.currentPerson.age }}</span>
        </div>
        <div class="inspector-field">
          <label class="field-label">性别：</label>
          <span class="field-value">{{ globalStore.currentPerson.gender }}</span>
        </div>
        <div class="inspector-field">
          <label class="field-label">地址：</label>
          <span class="field-value">{{ globalStore.currentPerson.address }}</span>
        </div>

        <div class="family-member-section">
          <div class="family-member-item">
            <label class="field-label">父亲:</label>
            <span class="field-value">{{ spotPersons.father ? `${spotPersons.father.name} (ID: ${spotPersons.father.id})` : '未设置' }}</span>
          </div>
          
          <div class="family-member-item">
            <label class="field-label">母亲:</label>
            <span class="field-value">{{ spotPersons.mother ? `${spotPersons.mother.name} (ID: ${spotPersons.mother.id})` : '未设置' }}</span>
          </div>
          
          <div class="family-member-item">
            <label class="field-label">配偶:</label>
            <span class="field-value">{{ spotPersons.spouse ? `${spotPersons.spouse.name} (ID: ${spotPersons.spouse.id})` : '未设置' }}</span>
            <template v-if="spotPersons.spouse">
              <button 
                class="remove-btn" 
                @click="removeSpouseRelation">
                删除
              </button>
            </template>
            <template v-else>
              <button 
                class="add-btn" 
                @click="setSpouseRelation">
                设置
              </button>
            </template>
          </div>
          
          <div class="family-member-item">
            <label class="field-label">子女:</label>
            <button 
              class="add-btn" 
              @click="addChildRelation">
              管理
            </button>
          </div>
          
          <div class="family-member-item siblings-container">
            <label class="field-label">兄弟姐妹:</label>
            <div class="siblings-list">
              <div class="sib-show" v-for="person in spotPersons.siblings" :key="person.id"> 
                {{ person.name }}
              </div>
              <div class="sib-show empty" v-if="!spotPersons.siblings || spotPersons.siblings.length === 0">
                无
              </div>
            </div>
          </div>
        </div>
        <!-- 可扩展更多字段或交互控件 -->

      </div>
    </div>
  </aside>

  <!-- 折叠时显示的外显标签（始终可见，点击展开） -->
  <button
    v-if="isCollapsed"
    @click="toggleSidebar"
    class="inspector-tab"
    aria-label="打开检查器"
  >
    ☰
  </button>

  <ChildrenMan ref="ChildrenManRef" />
</template>

<script setup lang="ts">
import { ref, useTemplateRef, watch } from 'vue';
import { GlobalStore } from '../stores'
import ChildrenMan from './ChildrenMan.vue';
import { getPersonRelations } from '../utils';
import { SpotPersons } from '../types';
import { removeSpouse, setSpouse, getPersonById } from '../api';

const isCollapsed = ref(false);
const globalStore = GlobalStore();
const spotPersons = ref({
  self: null,
  father: null,
  mother: null,
  spouse: null,
  children: [],
  siblings: [],
} as SpotPersons);

const ChildrenManRef = useTemplateRef('ChildrenManRef');

const toggleSidebar = () => {
  isCollapsed.value = !isCollapsed.value;
};

// 为各个关系添加特定的添加函数
const setSpouseRelation = async () => {
  // 浏览器弹窗获取spouseId
  let spouseId = prompt("请输入配偶的ID");
  if (spouseId === null) return;
  // 判断spouseId是否为数字
  if (!Number.isInteger(Number(spouseId))) {
    alert("请输入数字");
    return;
  }
  let personId = globalStore.currentPerson?.id;
  if (!personId) return;
  await setSpouse(personId ,Number(spouseId));
  // 更新UI
  spotPersons.value.spouse = await getPersonById(Number(spouseId));
};

const addChildRelation = () => {
  ChildrenManRef.value?.openDialog();
};

const removeSpouseRelation = () => {
  let id = globalStore.currentPerson?.id;
  if (id === null || id === undefined) return;
  removeSpouse(id).then(() => {
    spotPersons.value.spouse = null;
  });
};

// 监听当前人物变化，更新关系信息
watch(
  () => globalStore.currentPerson,
  async (newPerson) => {
    if (newPerson) {
      const relations = await getPersonRelations(newPerson.id);
      if (relations) {
        // 确保 children 和 siblings 始终是数组，即使 API 返回 null
        spotPersons.value = {
          ...relations,
          children: relations.children || [],
          siblings: relations.siblings || []
        };
      }
    }
  },
  { immediate: true }
);
</script>

<style scoped>
.inspector-bar {
  width: 350px;
  background: linear-gradient(135deg, rgba(44, 62, 80, 0.85) 0%, rgba(26, 37, 48, 0.85) 100%);
  color: white;
  height: calc(100vh - 70px);
  position: fixed;
  top: 70px;
  right: 0;
  transition: all 0.3s ease;
  overflow: hidden;
  z-index: 1000;
  box-shadow: -4px 0 15px rgba(0, 0, 0, 0.4);
  backdrop-filter: blur(15px);
  border-left: 1px solid rgba(255, 255, 255, 0.1);
}

.inspector-bar--collapsed {
  width: 0;
  border-left: none;
}

.inspector-header {
  padding: 16px;
  display: flex;
  justify-content: space-between;
  align-items: center;
  font-weight: bold;
  border-bottom: 1px solid rgba(255, 255, 255, 0.15);
  background: rgba(0, 0, 0, 0.2);
}

.inspector-toggle-btn {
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

.inspector-toggle-btn:hover {
  background-color: rgba(255, 255, 255, 0.15);
  transform: scale(1.05);
}

/* 外显标签：折叠时显示在侧边栏外侧（竖排文本效果） */
.inspector-tab {
  position: fixed;
  top: 120px;
  right: 0;
  width: 30px;
  height: 100px;
  display: flex;
  align-items: center;
  justify-content: center;
  writing-mode: vertical-rl;
  text-orientation: mixed;
  transform: rotate(180deg);
  background: linear-gradient(to left, rgba(140, 194, 101, 0.9), rgba(140, 194, 101, 0.7));
  color: white;
  border: none;
  cursor: pointer;
  padding: 4px;
  border-radius: 6px 0 0 6px;
  z-index: 1200;
  box-shadow: -2px 0 8px rgba(0, 0, 0, 0.3);
  font-weight: 600;
  transition: all 0.2s;
}

.inspector-tab:hover {
  background: linear-gradient(to left, rgba(140, 194, 101, 1), rgba(140, 194, 101, 0.8));
  right: 2px;
}

.inspector-content {
  padding: 24px 20px;
  display: flex;
  flex-direction: column;
  align-items: center;
  height: calc(100% - 60px);
  overflow-y: auto;
}

.person-avatar {
  margin-bottom: 20px;
}

.avatar-placeholder {
  width: 90px;
  height: 90px;
  border-radius: 50%;
  background: linear-gradient(135deg, rgba(140, 194, 101, 0.3) 0%, rgba(140, 194, 101, 0.1) 100%);
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 45px;
  margin: 0 auto 15px;
  border: 2px solid rgba(255, 255, 255, 0.1);
  box-shadow: 0 4px 10px rgba(0, 0, 0, 0.2);
}

.inspector-title {
  font-size: 22px;
  margin-bottom: 25px;
  text-align: center;
  color: #fff;
  border-bottom: 1px solid rgba(255, 255, 255, 0.2);
  padding-bottom: 15px;
  width: 100%;
  font-weight: 600;
}

.inspector-fields {
  width: 100%;
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.inspector-field {
  display: flex;
  padding: 14px 16px;
  background: rgba(255, 255, 255, 0.08);
  border-radius: 10px;
  transition: all 0.3s;
  border: 1px solid rgba(255, 255, 255, 0.05);
}

.inspector-field:hover {
  background: rgba(255, 255, 255, 0.15);
  transform: translateY(-2px);
  box-shadow: 0 4px 8px rgba(0, 0, 0, 0.15);
}

.field-label {
  font-weight: 600;
  min-width: 60px;
  color: #bbc;
  margin-right: 10px;
}

.field-value {
  flex: 1;
  color: #fff;
  font-weight: 500;
}

.family-member-section {
  margin-top: 25px;
  width: 100%;
  padding-top: 20px;
  border-top: 1px solid rgba(255, 255, 255, 0.15);
}

.family-member-item {
  display: flex;
  padding: 12px 16px;
  background: rgba(255, 255, 255, 0.08);
  border-radius: 10px;
  align-items: center;
  margin-bottom: 12px;
  transition: all 0.3s;
  border: 1px solid rgba(255, 255, 255, 0.05);
}

.family-member-item:hover {
  background: rgba(255, 255, 255, 0.15);
  transform: translateY(-2px);
  box-shadow: 0 4px 8px rgba(0, 0, 0, 0.15);
}

.family-member-item:last-child {
  margin-bottom: 0;
}

.family-member-item .field-label {
  min-width: 80px;
  color: #aac;
  font-weight: 600;
  margin-right: 10px;
}

.family-member-item .field-value {
  flex: 1;
  color: #eee;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  font-weight: 500;
}

.siblings-container {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
}

.siblings-list {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-top: 8px;
  width: 100%;
}

.sib-show {
  background: rgba(140, 194, 101, 0.25);
  padding: 6px 12px;
  border-radius: 20px;
  font-size: 13px;
  font-weight: 500;
}

.sib-show.empty {
  background: transparent;
  color: #aaa;
  font-style: italic;
  padding: 0;
}

.remove-btn {
  background-color: #ff4757;
  color: white;
  border: none;
  padding: 6px 12px;
  text-align: center;
  text-decoration: none;
  display: inline-block;
  font-size: 13px;
  margin: 0 5px;
  cursor: pointer;
  border-radius: 6px;
  flex-shrink: 0;
  transition: all 0.2s;
  font-weight: 500;
}

.remove-btn:hover {
  background-color: #ff2e43;
  transform: translateY(-2px);
  box-shadow: 0 3px 6px rgba(0, 0, 0, 0.2);
}

.add-btn {
  background-color: #2ed573;
  color: white;
  border: none;
  padding: 6px 12px;
  text-align: center;
  text-decoration: none;
  display: inline-block;
  font-size: 13px;
  margin: 0 5px;
  cursor: pointer;
  border-radius: 6px;
  flex-shrink: 0;
  transition: all 0.2s;
  font-weight: 500;
}

.add-btn:hover {
  background-color: #26d467;
  transform: translateY(-2px);
  box-shadow: 0 3px 6px rgba(0, 0, 0, 0.2);
}
</style>