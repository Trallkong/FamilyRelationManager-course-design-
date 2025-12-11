// 定义人物类型
// 可扩展字段根据需求添加,需要和后端数据库字段保持一致
export interface Person {
  id: number
  name: string
  age: number
  address: string
  gender: String
}

// 定义关系类型
export type Relation = 'FatherAndChild' | 'MotherAndChild';

// 表示父母与子女关系的类型
// ParentAndChild 元组的第一个元素是 Person 类型，第二个元素是 Relation 类型
export type RelationShip = {
  ParentAndChild: [Person, Relation];
};

// 获取指定人的关系信息(父母、配偶、子女、兄弟姐妹、本人)
// 用于在聚焦视图中显示指定人物的相关信息
// 并非最优解法，后续可考虑优化
export interface SpotPersons {
  self: Person | null;
  father: Person | null;
  mother: Person | null;
  spouse: Person | null;
  children: Person[] | null;
  siblings: Person[] | null;
}