import { invoke } from '@tauri-apps/api/core'
import { GlobalStore } from '../stores/index.ts';
import type { Person, RelationShip } from '../types/index.ts';

export async function fetchPersons() {
  try {
    const persons: Person[] = await invoke('get_all_persons');
    console.log(persons);
    // 在函数内部获取 store 实例，确保 Pinia 已经初始化
    const globalStore = GlobalStore();
    globalStore.persons = persons;
  } catch (error) {
    console.error('Failed to fetch persons:', error);
  }
}

export async function addPerson(name: string, age: number, address: string, gender: string) {
  try {
    await invoke('add_person', { name, age, address, gender });
    console.log('人物添加成功');
    // 添加成功后刷新人物列表
    await fetchPersons();
  } catch (error) {
    console.error('Failed to add person:', error);
  }
}

export async function getPersonById(id: number) {
  try {
    const person: Person = await invoke('get_person_by_id', { id });
    return person;
  } catch (error) {
    console.error('Failed to fetch person:', error);
    return null;
  }
}

export async function getParentById(id: number) {
  try {
    const parents: RelationShip[] = await invoke('get_parent_by_id', { id });
    return parents;
  } catch (error) {
    console.error('获取父母信息失败:', error);
    return null;
  }
}

export async function getChildrenById(id: number) {
  try {
    const children: Person[] = await invoke('get_children_by_id', { id });
    return children;
  } catch (error) {
    console.error('获取子女信息失败:', error);
    return null;
  }
}

export async function getSpouseById(id: number) {
  try {
    const spouse: Person = await invoke('get_spouse_by_id', { id });
    return spouse;
  } catch (error) {
    console.error('获取配偶信息失败:', error);
    return null;
  }
}

export async function getSiblingsById(id: number) {
  try {
    const siblings: Person[] = await invoke('get_siblings_by_id', { id });
    return siblings;
  } catch (error) {
    console.error('获取兄弟姐妹信息失败:', error);
    return null;
  }
}
export async function setSpouse(id: number, spouseId: number) {
  try {
    await invoke('set_spouse', { id, spouseId });
  } catch (error) {
    console.error('设置配偶失败:', error);
  }
}

export async function addChild(id: number, childId: number, identity: string) {
  try {
    await invoke('add_child', { id, childId, identity });
  } catch (error) {
    console.error('添加子女失败:', error);
  }
}

export async function removeSpouse(id: number) {
  try {
    await invoke('remove_spouse', { id });
  } catch (error) {
    console.error('移除配偶失败:', error);
  }
}

export async function removeChild(id: number, childId: number) {
  try {
    await invoke('remove_child', { id, childId });
  } catch (error) {
    console.error('移除子女失败:', error);
  }
}