<template>
  <div v-if="isOpen" class="dialog-overlay" @click="closeDialog">
    <div class="dialog" @click.stop> 
      <div class="dialog__header">
        <h2>孩子关系管理</h2>
        <button @click="closeDialog" class="dialog__close-btn">✕</button>
      </div>
      <div class="dialog__body">
        <input v-model="tChildId" type="text" placeholder="请输入要添加的孩子的ID" class="dialog__input" />
      </div>
      <div class="children-section">
        <div class="children-label" v-if="children && children.length > 0">你有以下孩子:</div>
        <div class="children-list">
          <button 
            v-for="child in children" 
            :key="child.id"
            class="child-btn" 
            @click="selectChild(child)" 
            :class="{ 'child-btn-selected' : selectedChildren.includes(child)} "
          >
            {{ child.name }} (ID: {{ child.id }})
          </button>
        </div>
        <div class="no-children" v-if="!children || children.length === 0">
          暂无孩子记录
        </div>
      </div>
      <div class="dialog__footer">
        <button @click="closeDialog" class="dialog__btn dialog__btn--cancel">取消</button>
        <button @click="remSelChildren" class="dialog__btn dialog__btn--danger">删除选中孩子</button>
        <button @click="addChildHandle" class="dialog__btn dialog__btn--submit">添加孩子</button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue';
import { 
  addChild, 
  removeChild,
  getChildrenById,
  getPersonById
} from '../api/index.ts';
import { GlobalStore } from '../stores/index.ts';
import { Person } from '../types/index.ts';

const globalStore = GlobalStore();

const isOpen = ref(false);

const tChildId = ref("");

const children = ref<Person[]>([]);
const selectedChildren = ref<Person[]>([]);

// 修改openDialog函数，接受人物ID和关系类型
async function openDialog() {
  isOpen.value = true;

  let personId = globalStore.currentPerson?.id;
  if (!personId) {
    return;
  }
  let c = await getChildrenById(personId);
  if (c) {
    children.value = c;
  } else {
    children.value = [];
  }
}

async function addChildHandle() {
  let id = globalStore.currentPerson?.id;
  let gender = globalStore.currentPerson?.gender;
  let identity = gender == "男" ? "father" : "mother";
  if (id && tChildId.value.trim()) {
    await addChild(id, Number(tChildId.value), identity);
    let c = await getPersonById(Number(tChildId));
    if (c) {
      children.value.push(c);
    }
  }
  closeDialog();
}

function closeDialog() {
  isOpen.value = false;
}

function selectChild(child: Person) { 
  if (!selectedChildren.value.includes(child)) { 
    selectedChildren.value.push(child);
  } else {
    selectedChildren.value = selectedChildren.value.filter(c => c.id !== child.id);
  }
}

async function remSelChildren() {
  let id = globalStore.currentPerson?.id;
  if (!id) return;

  if (selectedChildren.value.length > 0) {
    for (const child of selectedChildren.value) {
      await removeChild(id, child.id);
    }
    selectedChildren.value = [];
  }
}

defineExpose({
  openDialog,
  closeDialog
})
</script>

<style scoped>
.dialog-overlay {
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background: rgba(0, 0, 0, 0.7);
  display: flex;
  justify-content: center;
  align-items: center;
  z-index: 1000;
  backdrop-filter: blur(5px);
}

.dialog {
  position: relative;
  padding: 24px;
  width: 450px;
  background: linear-gradient(135deg, rgba(44, 62, 80, 0.95) 0%, rgba(26, 37, 48, 0.95) 100%);
  border-radius: 12px;
  box-shadow: 0 10px 30px rgba(0, 0, 0, 0.5);
  color: white;
  border: 1px solid rgba(255, 255, 255, 0.1);
}

.dialog__header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 24px;
  padding-bottom: 16px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.15);
}

.dialog__header h2 {
  margin: 0;
  font-size: 22px;
  font-weight: 600;
}

.dialog__close-btn {
  background: none;
  border: none;
  font-size: 20px;
  cursor: pointer;
  color: #aaa;
  width: 32px;
  height: 32px;
  border-radius: 50%;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: all 0.2s;
}

.dialog__close-btn:hover {
  background-color: rgba(255, 255, 255, 0.1);
  color: white;
}

.dialog__body {
  margin-bottom: 24px;
}

.dialog__input {
  width: 100%;
  padding: 12px 16px;
  margin-bottom: 10px;
  border: 1px solid rgba(255, 255, 255, 0.1);
  border-radius: 8px;
  box-sizing: border-box;
  background: rgba(0, 0, 0, 0.2);
  color: white;
  font-size: 15px;
  transition: all 0.3s;
}

.dialog__input:focus {
  outline: none;
  border-color: rgba(100, 150, 255, 0.6);
  box-shadow: 0 0 0 2px rgba(100, 150, 255, 0.3);
}

.dialog__input::placeholder {
  color: #aaa;
}

.children-section {
  margin-bottom: 24px;
}

.children-label {
  font-size: 16px;
  margin-bottom: 16px;
  color: #ddd;
  font-weight: 500;
}

.children-list {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
  margin-bottom: 10px;
}

.child-btn {
  padding: 8px 16px;
  border: none;
  border-radius: 20px;
  cursor: pointer;
  background: rgba(255, 255, 255, 0.08);
  color: #eee;
  display: inline-block;
  text-align: center;
  vertical-align: middle;
  line-height: 1.5;
  font-size: 14px;
  font-weight: 500;
  transition: all 0.3s;
  border: 1px solid rgba(255, 255, 255, 0.05);
}

.child-btn:hover {
  background: rgba(255, 255, 255, 0.15);
  transform: translateY(-2px);
  box-shadow: 0 4px 8px rgba(0, 0, 0, 0.15);
}

.child-btn-selected {
  background: rgba(100, 150, 255, 0.6) !important;
}

.no-children {
  text-align: center;
  color: #aaa;
  font-style: italic;
  padding: 20px;
}

.dialog__footer {
  display: flex;
  justify-content: flex-end;
  gap: 12px;
}

.dialog__btn {
  padding: 10px 20px;
  border: none;
  border-radius: 8px;
  cursor: pointer;
  font-size: 14px;
  font-weight: 500;
  transition: all 0.3s;
}

.dialog__btn--cancel {
  background: rgba(255, 255, 255, 0.08);
  color: #ddd;
  border: 1px solid rgba(255, 255, 255, 0.05);
}

.dialog__btn--cancel:hover {
  background: rgba(255, 255, 255, 0.15);
  transform: translateY(-2px);
}

.dialog__btn--submit {
  background: rgba(46, 213, 115, 0.25);
  color: white;
  border: 1px solid rgba(46, 213, 115, 0.4);
}

.dialog__btn--submit:hover {
  background: rgba(46, 213, 115, 0.4);
  transform: translateY(-2px);
  box-shadow: 0 4px 8px rgba(0, 0, 0, 0.15);
}

.dialog__btn--danger {
  background: rgba(255, 71, 87, 0.25);
  color: white;
  border: 1px solid rgba(255, 71, 87, 0.4);
}

.dialog__btn--danger:hover {
  background: rgba(255, 71, 87, 0.4);
  transform: translateY(-2px);
  box-shadow: 0 4px 8px rgba(0, 0, 0, 0.15);
}
</style>