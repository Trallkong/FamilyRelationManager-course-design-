import { getChildrenById, getParentById, getSpouseById, getSiblingsById, getPersonById } from "../api";
import { Person, RelationShip, SpotPersons } from "../types";

export async function getPersonRelations(personId: number | null) {
  if (!personId) {
    return null;
  }

  // 获取父母信息
  let parents: RelationShip[] | null = await getParentById(personId);
  let mother: Person | null = null;
  let father: Person | null = null;
  if (parents) {
    // 区分父亲和母亲
    for (let parent of parents) {
      if (parent.ParentAndChild[1] === 'FatherAndChild') {
        father = parent.ParentAndChild[0];
      } else if (parent.ParentAndChild[1] === 'MotherAndChild') {
        mother = parent.ParentAndChild[0];
      }
    }
  }


  // 获取子女信息
  let children: Person[] | null = await getChildrenById(personId);

  // 获取配偶信息
  let spouse: Person | null = await getSpouseById(personId);

  // 获取兄弟姐妹信息
  let siblings: Person[] | null = await getSiblingsById(personId);

  // 获取本人信息
  let self: Person | null = await getPersonById(personId);

  // 组装 SpotPersons 对象
  let spotPersons: SpotPersons = {
    self: self,
    father: father,
    mother: mother,
    spouse: spouse,
    children: children,
    siblings: siblings
  };

  console.log("current spotpersons" ,spotPersons);

  // 返回结果
  return spotPersons;
}

export async function getRelationGraphJson(packedPersons: SpotPersons) {
    let self = packedPersons.self;
    let father = packedPersons.father;
    let mother = packedPersons.mother;
    let spouse = packedPersons.spouse;
    let children = packedPersons.children;
    let siblings = packedPersons.siblings;

    // 检查本人是否存在
    if (!self?.id) {
      // 如果没有本人信息，则无法构建关系图
      return {
        rootId: undefined,
        nodes: [],
        lines: []
      };
    }

    // 构建节点数组，只添加存在的人员
    const nodes = [];
    
    // 添加本人（必须存在）
    nodes.push({ id: self.id.toString(), text: (self.name + '(本人)') || '' });
    
    // 添加父亲（如果存在）
    if (father?.id) {
      nodes.push({ id: father.id.toString(), text: (father.name + '(父亲)') || '' });
    }
    
    // 添加母亲（如果存在）
    if (mother?.id) {
      nodes.push({ id: mother.id.toString(), text: (mother.name + '(母亲)') || '' });
    }
    
    // 添加配偶（如果存在）
    if (spouse?.id) {
      nodes.push({ id: spouse.id.toString(), text: (spouse.name + '(配偶)') || '' });
    }
    
    // 添加所有子女
    if (children) {
      children.forEach(child => {
        if (child.id) {
          nodes.push({ id: child.id.toString(), text: (child.name + '(子女)') || '' });
        }
      });
    }
    
    // 添加所有兄弟姐妹
    if (siblings) {
      siblings.forEach(sibling => {
        if (sibling.id) {
          nodes.push({ id: sibling.id.toString(), text: (sibling.name + '(兄弟姐妹)') || '' });
        }
      });
    }

    // 构建关系连线数组
    const lines = [];
    
    // 连接父母
    if (father?.id) {
      lines.push({ from: self.id.toString(), to: father.id.toString(), type: 'parent' });
    }
    
    if (mother?.id) {
      lines.push({ from: self.id.toString(), to: mother.id.toString(), type: 'parent' });
    }
    
    // 连接配偶
    if (spouse?.id) {
      lines.push({ from: self.id.toString(), to: spouse.id.toString(), type: 'spouse' });
    }
    
    // 连接子女
    if (children) {
      children.forEach(child => {
        if (child.id) {
          lines.push({ from: self.id.toString(), to: child.id.toString(), type: 'parent' });
        }
      });
    }
    
    // 连接兄弟姐妹
    if (siblings) {
      siblings.forEach(sibling => {
        if (sibling.id) {
          lines.push({ from: self.id.toString(), to: sibling.id.toString(), type: 'sibling' });
        }
      });
    }

    const jsonData = {
      rootId: self.id.toString(),
      nodes: nodes,
      lines: lines,
    };

    return jsonData;
}