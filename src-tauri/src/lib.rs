pub mod db;

mod person;
mod relation;

// initialization
use crate::db::init_app;

// getters
use crate::db::get_all_persons;
use crate::db::get_parent_by_id;
use crate::db::get_children_by_id;
use crate::db::get_spouse_by_id;
use crate::db::get_siblings_by_id;
use crate::db::get_person_by_id;

// setters
use crate::db::set_spouse;
use crate::db::add_child;
use crate::db::add_person;

// removers
use crate::db::remove_spouse;
use crate::db::remove_child;
use crate::db::remove_person_by_id;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            init_app,
            get_all_persons, 
            add_person,
            remove_person_by_id,
            get_parent_by_id,
            get_children_by_id,
            get_spouse_by_id,
            get_siblings_by_id,
            get_person_by_id,
            set_spouse,
            add_child,
            remove_spouse,
            remove_child,
            ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
