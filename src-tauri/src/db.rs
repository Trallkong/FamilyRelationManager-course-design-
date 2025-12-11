use crate::person::Person;
use rusqlite::{params, Connection};
use crate::relation::{Relation, RelationShip};
use std::path::Path;

/// 建立数据库连接，如果数据库文件不存在则初始化数据库
fn establish_connection() -> Result<Connection, String> {
    let db_path = "family.db";
    
    // 检查数据库文件是否存在
    if !Path::new(db_path).exists() {
        // 如果数据库文件不存在，执行初始化
        let conn = Connection::open(db_path)
            .map_err(|e| e.to_string())?;
        init_database(&conn)?;
        Ok(conn)
    } else {
        Connection::open(db_path)
            .map_err(|e| e.to_string())
    }
}

/// 初始化数据库和表结构
fn init_database(conn: &Connection) -> Result<(), String> {
    conn.execute(
        "create table if not exists person (\
        id integer primary key autoincrement,\
        name text not null,\
        age integer not null,\
        address text not null,\
        gender text not null\
        )",
        [],
    ).map_err(|e| e.to_string())?;

    conn.execute("\
        create table if not exists parent_child (\
        parent_id integer not null,\
        child_id integer not null,\
        relation text not null check(relation in ('father', 'mother')),\
        foreign key(parent_id) references person(id) ON DELETE CASCADE,\
        foreign key(child_id) references person(id) ON DELETE CASCADE\
    )",[]).map_err(|e| e.to_string())?;

    conn.execute(
    "create table if not exists spouse (
        person1_id integer not null,
        person2_id integer not null,
        check(person1_id < person2_id),
        foreign key(person1_id) references person(id) ON DELETE CASCADE,
        foreign key(person2_id) references person(id) ON DELETE CASCADE,
        primary key(person1_id, person2_id)
    )",
    [],).map_err(|e| e.to_string())?;

    println!("数据库和表创建成功!");

    Ok(())
}

#[tauri::command]
pub fn init_app() -> Result<(), String> {
    let conn = Connection::open("family.db")
        .map_err(|e| e.to_string())?;
    init_database(&conn)
}

#[tauri::command]
pub fn get_person_by_id(id: i32) -> Result<Person, String> {
    let conn = establish_connection()?;

    let mut stmt = conn.prepare("select id, name, age, address, gender from person where id = ?1")
        .map_err(|e| e.to_string())?;

    let person = stmt.query_one([id], |row| {
        Ok(Person::new(
            row.get(0)?,
            row.get(1)?,
            row.get(2)?,
            row.get(3)?,
            row.get(4)?,
        ))
    });

    match person {
        Ok(p) => Ok(p),
        Err(rusqlite::Error::QueryReturnedNoRows) => {
            println!("未找到{id}");
            Err(rusqlite::Error::QueryReturnedNoRows.to_string())
        },
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
pub fn get_parent_by_id(id: i32) -> Result<Vec<RelationShip>, String> {
    let conn = establish_connection()?;
    let mut stmt = conn.prepare(
        "SELECT a.id, a.name, a.age, a.address, a.gender, b.relation \
         FROM person a \
         JOIN parent_child b ON b.parent_id = a.id \
         WHERE b.child_id = ?1",
    )
    .map_err(|e| e.to_string())?;

    let rows = stmt.query_map([id], |row| {
        let person = Person::new(
            row.get(0)?,
            row.get(1)?,
            row.get(2)?,
            row.get(3)?,
            row.get(4)?,
        );
        let relation: String = row.get(5)?;

        let rel_type = match relation.as_str() {
            "father" => Relation::FatherAndChild,
            "mother" => Relation::MotherAndChild,
            _ => {
                return Err(rusqlite::Error::InvalidParameterName(relation));
            }
        };

        Ok(RelationShip::ParentAndChild(person, rel_type))
    })
    .map_err(|e| e.to_string())?;

    // 收集所有结果，自动处理 Ok/Err
    let parents = rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    
    Ok(parents)
}

#[tauri::command]
pub fn add_person(name: String, age: i32, address: String, gender: String) -> Result<(), String> {
    let conn = establish_connection()?;

    conn.execute("insert into person(name,age,address,gender) values(?1, ?2, ?3, ?4)",params![
        name,
        age,
        address,
        gender
    ])
    .map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub fn remove_person_by_id(id: i32) -> Result<(), String> {
    let conn = establish_connection()?;
    conn.execute("delete from person where id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn get_all_persons() -> Result<Vec<Person>, String> {
    let conn = establish_connection()?;

    let mut stmt = conn
        .prepare("SELECT id, name, age, address, gender FROM person")
        .map_err(|e| e.to_string())?;

    let person_iter = stmt
        .query_map([], |row| {
            Ok(Person::new(
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            ))
        })
        .map_err(|e| e.to_string())?;

    // collect 也可能失败（如迭代中出错），也要处理
    let persons: Vec<Person> = person_iter
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(persons)
}

#[tauri::command]
pub fn get_children_by_id(id: i32) -> Result<Vec<Person>, String> {
    let conn = establish_connection()?;

    let mut stmt = conn
        .prepare(
            "SELECT a.id, a.name, a.age, a.address, a.gender \
             FROM person a \
             JOIN parent_child b ON b.child_id = a.id \
             WHERE b.parent_id = ?1",
        )
        .map_err(|e| e.to_string())?;

    let child_iter = stmt
        .query_map([id], |row| {
            Ok(Person::new(
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            ))
        })
        .map_err(|e| e.to_string())?;

    let children: Vec<Person> = child_iter
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(children)
}

#[tauri::command]
pub fn get_spouse_by_id(id: i32) -> Result<Person, String> {
    let conn = establish_connection()?;

    let mut stmt = conn
        .prepare(
            "SELECT a.id, a.name, a.age, a.address, a.gender \
             FROM person a \
             JOIN spouse b ON (b.person1_id = a.id OR b.person2_id = a.id) \
             WHERE (b.person1_id = ?1 OR b.person2_id = ?1) AND a.id != ?1",
        )
        .map_err(|e| e.to_string())?;

    let spouse = stmt.query_one([id], |row| {
        Ok(Person::new(
            row.get(0)?,
            row.get(1)?,
            row.get(2)?,
            row.get(3)?,
            row.get(4)?,
        ))
    })
    .map_err(|e| e.to_string())?;

    Ok(spouse)
}

#[tauri::command]
pub fn get_siblings_by_id(id: i32) -> Result<Vec<Person>, String> {
    // 获取父母的id
    let parents = get_parent_by_id(id)?;
    if parents.is_empty() {
        return Err("你没有父母，哪来的兄弟?".to_string());
    }

    // 获取一个父母的关系
    let r = parents[0].clone();
    let RelationShip::ParentAndChild(p, _) = r;

    let childs = get_children_by_id(p.id)?;

    let mut children: Vec<Person> = Vec::new();

    for child in childs {
        if child.id != id {
            children.push(child);
        }
    };

    Ok(children)
}

fn has_spouse(id: i32) -> Result<bool, String> {
    let conn = establish_connection()?;

    let mut stmt = conn
        .prepare("select count(*) from spouse where person1_id = ?1 or person2_id = ?1;")
        .map_err(|e| e.to_string())?;

    let count: i32 = stmt
        .query_row([id], |row| row.get(0))
        .map_err(|e| e.to_string())?;

    Ok(count > 0)
}

#[tauri::command]
pub fn set_spouse(id: i32, spouse_id: i32) -> Result<(), String> {
    // 检查自己是否已经有配偶
    if has_spouse(id)? {
        return Err("该人物已经有配偶".to_string());
    }

    // 检查对方是否已经有配偶
    if has_spouse(spouse_id)? {
        return Err("对方已经有配偶".to_string());
    }

    // 检查对方性别是否与自己相同
    let me = get_person_by_id(id)?;
    let spouse = get_person_by_id(spouse_id)?;
    if me.gender == spouse.gender {
        return Err("性别相同，无法结婚".to_string());
    }

    // 创建数据库连接
    let conn = establish_connection()?;

    let (min, max) = if id < spouse_id { (id, spouse_id) } else { (spouse_id, id) };

    conn.execute(
        "insert into spouse(person1_id, person2_id) values(?1, ?2)",
        params![min, max],
    ).map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub fn add_child(id: i32, child_id: i32, identity: String) -> Result<(), String> {
    if identity != "father" && identity != "mother" {
        return Err("身份必须是father或mother".to_string());
    }
    
    // 创建数据库连接
    let conn = establish_connection()?;

    // 检查孩子是否已经是别人的孩子，
    // 如果该孩子没有父母，则直接添加该孩子，配偶也添加该孩子。
    // 如果该孩子是单亲家庭，并且自己没有配偶
    // 则允许则允许异性父母添加该孩子，
    // 同时异性父母和单亲家长的关系变成夫妻。
    // 如果该孩子是双亲家庭，则不允许添加该孩子。

    let parents = get_parent_by_id(id)?;
    match parents.len() {
        0 => {
            // 没有父母，直接添加
            conn.execute(
                "insert into parent_child(parent_id, child_id, relation) values(?1, ?2, ?3)",
                params![id, child_id, identity],
            )
            .map_err(|e| e.to_string())?;

            let spouse = get_spouse_by_id(id);
            match spouse {
                Ok(spouse) => {
                    if identity == "father" {
                        conn.execute(
                            "insert into parent_child(parent_id, child_id, relation) values(?1, ?2, 'mother')",
                            params![spouse.id, child_id],
                        )
                        .map_err(|e| e.to_string())?;
                        Ok(())
                    } else {
                        conn.execute(
                            "insert into parent_child(parent_id, child_id, relation) values(?1, ?2, 'father')",
                            params![spouse.id, child_id],
                        )
                        .map_err(|e| e.to_string())?;
                        Ok(())
                    }
                }
                Err(_) => Ok(()), // 没有配偶，直接返回
            }
        },
        1 => {

            // 检查自己是否有配偶
            if has_spouse(id)? {
                return Err("你已经有配偶，无法添加别人的孩子".to_string());
            }

            // 单亲家庭，允许异性父母添加该孩子
            let existing_parent = &parents[0];
            
            match existing_parent {
                RelationShip::ParentAndChild(p, r) => {
                    match r {
                        Relation::MotherAndChild => {
                            if identity == "mother" {
                                return Err("该孩子已经有母亲，无法添加".to_string());
                            } else {
                                // 添加父亲
                                conn.execute(
                                    "insert into parent_child(parent_id, child_id, relation) values(?1, ?2, 'father')",
                                    params![p.id, child_id],
                                )
                                .map_err(|e| e.to_string())?;

                                // 绑定夫妻关系
                                let min = if id < p.id { id } else { p.id };
                                let max = if id > p.id { id } else { p.id };
                                set_spouse(min, max)?;
                                Ok(())
                            }
                        },
                        Relation::FatherAndChild => {
                            if identity == "father" {
                                return Err("该孩子已经有父亲，无法添加".to_string());
                            } else {
                                // 添加母亲
                                conn.execute(
                                    "insert into parent_child(parent_id, child_id, relation) values(?1, ?2, 'mother')",
                                    params![p.id, child_id],
                                )
                                .map_err(|e| e.to_string())?;

                                // 绑定夫妻关系
                                let min = if id < p.id { id } else { p.id };
                                let max = if id > p.id { id } else { p.id };
                                set_spouse(min, max)?;
                                Ok(())
                            }
                        }
                    }
                }
            }
        },
        2 => {
            return Err("该孩子已经有双亲家庭，无法添加".to_string());
        }
        _ => {
            return Err("请选择正确的关系".to_string());
        }
    }
}

#[tauri::command]
pub fn remove_spouse(id: i32) -> Result<(), String> { 
    // 检查是否存在配偶
    if !has_spouse(id)? {
        return Err("该人物没有配偶，无法删除".to_string());
    };

    let conn = establish_connection()?;

    conn.execute(
        "delete from spouse where person1_id = ?1 or person2_id = ?1",
        [id])
     .map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub fn remove_child(id: i32, child_id: i32) -> Result<(), String> { 
    // 首先检查child_id是不是id的孩子
    let parents = get_parent_by_id(child_id)?;
    let mut is_child = false;
    for parent in parents {
        let RelationShip::ParentAndChild(p, _) = parent;
        if p.id == id {
            is_child = true;
            break;
        }
    }
    if !is_child {
        return Err("他/她不是你的孩子".to_string());
    }


    let conn = establish_connection()?;

    // 然后检查自己有没有配偶
    if has_spouse(id)? {
        let spouse = get_spouse_by_id(id)?;
        // 先对配偶进行删除孩子操作
        conn.execute("delete from parent_child where parent_id = ?1 and child_id = ?2", 
                    params![spouse.id, child_id])
        .map_err(|e| e.to_string())?;    
    }

    // 删除孩子
    conn.execute("delete from parent_child where parent_id = ?1 and child_id = ?2", 
                params![id, child_id])
    .map_err(|e| e.to_string())?;

    Ok(())
}