<template>
  <div v-if="isOpen" class="dialog-overlay" @click="closeDialog">
    <div class="dialog" @click.stop>
      <div class="dialog__header">
        <h2>添加人物</h2>
        <button @click="closeDialog" class="dialog__close-btn">✕</button>
      </div>
      <div class="dialog__body">
        <input v-model="formData.name" type="text" placeholder="请输入人物名称" class="dialog__input" />
        <input v-model="formData.age" type="text" placeholder="请输入人物年龄" class="dialog__input" />
        <input v-model="formData.address" type="text" placeholder="请输入人物地址" class="dialog__input" />
        <input v-model="formData.gender" type="text" placeholder="请输入人物性别" class="dialog__input" />
      </div>
      <div class="dialog__footer">
        <button @click="closeDialog" class="dialog__btn dialog__btn--cancel">取消</button>
        <button @click="handleSubmit" class="dialog__btn dialog__btn--submit">添加</button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive } from 'vue'
import { addPerson } from '../api'

const isOpen = ref(false)
const formData = reactive({
  name: '',
  age: '',
  address: '',
  gender: '',
})

// 定义 emits 用于通知父组件刷新人物列表
const emit = defineEmits(['personAdded'])

const openDialog = () => {
  isOpen.value = true
  formData.name = ''
  formData.age = ''
  formData.address = ''
  formData.gender = ''
}

const closeDialog = () => {
  isOpen.value = false
  formData.name = ''
  formData.age = ''
  formData.address = ''
  formData.gender = '' // 修复：也应该清空 gender 字段
}

const handleSubmit = async () => { // 添加 async 关键字
  if (formData.name.trim() == '' || 
  formData.age.trim() == '' || 
  formData.address.trim() == '' || 
  formData.gender.trim() == '') {
    return
  }
  // 在这里添加提交逻辑
  if (!(formData.gender == '男' || formData.gender == '女')) {
    alert('请输入正确的性别')
    return
  }

  console.log('提交数据', formData)

  // 等待添加人物完成后再关闭对话框
  await addPerson(formData.name, Number(formData.age), formData.address, formData.gender);
  
  closeDialog();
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
  background: rgba(0, 0, 0, 0.5);
  display: flex;
  justify-content: center;
  align-items: center;
  z-index: 1000;
}

.dialog {
  background: white;
  border-radius: 8px;
  width: 400px;
  box-shadow: 0 2px 12px rgba(0, 0, 0, 0.15);
}

.dialog__header {
  padding: 16px;
  border-bottom: 1px solid #e0e0e0;
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.dialog__header h2 {
  margin: 0;
  font-size: 16px;
  color: #333;
}

.dialog__close-btn {
  background: none;
  border: none;
  font-size: 20px;
  cursor: pointer;
  color: #999;
}

.dialog__body {
  padding: 16px;
}

.dialog__input {
  width: 100%;
  padding: 8px 12px;
  border: 1px solid #d9d9d9;
  border-radius: 4px;
  font-size: 14px;
  box-sizing: border-box;
  margin-top: 20px;
}

.dialog__input:focus {
  outline: none;
  border-color: #409eff;
  box-shadow: 0 0 0 2px rgba(64, 158, 255, 0.2);
}

.dialog__footer {
  padding: 16px;
  border-top: 1px solid #e0e0e0;
  display: flex;
  justify-content: flex-end;
  gap: 8px;
}

.dialog__btn {
  padding: 6px 16px;
  border-radius: 4px;
  border: none;
  cursor: pointer;
  font-size: 14px;
}

.dialog__btn--cancel {
  background: #f0f0f0;
  color: #333;
}

.dialog__btn--cancel:hover {
  background: #e0e0e0;
}

.dialog__btn--submit {
  background: #409eff;
  color: white;
}

.dialog__btn--submit:hover {
  background: #66b1ff;
}
</style>