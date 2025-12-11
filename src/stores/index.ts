import { ref } from 'vue'
import { defineStore } from 'pinia'
import type { Person } from '../types'

export const GlobalStore = defineStore('state', () => {
  const currentPerson = ref<Person | null>(null)

  // 缓存数据库中所有人物信息，减少重复请求
  // 可以多次刷新 使用api/fetchPersons
  // 在其它的组件中进行，注意数据同步问题
  const persons: Person[] = [];

  return { currentPerson, persons }
})
