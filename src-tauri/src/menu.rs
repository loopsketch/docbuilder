use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Wry};

#[cfg(target_os = "macos")]
use tauri::menu::AboutMetadata;

use crate::i18n;
use crate::settings::{self, Language};

const SETTINGS_MENU_ID: &str = "open_settings";
const FILE_NEW_ID: &str = "app.file.new";
const FILE_OPEN_ID: &str = "app.file.open";
const FILE_SAVE_ID: &str = "app.file.save";

pub fn rebuild_menu(app: &AppHandle) -> Result<(), String> {
    let language = settings::current_language(app);
    let menu = build_menu(app, language).map_err(|e| e.to_string())?;
    app.set_menu(menu).map_err(|e| e.to_string())?;
    Ok(())
}

fn edit_menu(app: &AppHandle, title: &str) -> tauri::Result<Submenu<Wry>> {
    Submenu::with_items(
        app,
        title,
        true,
        &[
            &PredefinedMenuItem::undo(app, None)?,
            &PredefinedMenuItem::redo(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &PredefinedMenuItem::select_all(app, None)?,
        ],
    )
}

pub fn build_menu(app: &AppHandle, language: Language) -> tauri::Result<Menu<Wry>> {
    let strings = i18n::menu_strings(&language);

    let settings_item = MenuItem::with_id(
        app,
        SETTINGS_MENU_ID,
        strings.settings,
        true,
        Some("CmdOrCtrl+,"),
    )?;

    let file_new = MenuItem::with_id(app, FILE_NEW_ID, strings.file_new, true, Some("CmdOrCtrl+N"))?;
    let file_open =
        MenuItem::with_id(app, FILE_OPEN_ID, strings.file_open, true, Some("CmdOrCtrl+O"))?;
    let file_save =
        MenuItem::with_id(app, FILE_SAVE_ID, strings.file_save, true, Some("CmdOrCtrl+S"))?;

    #[cfg(target_os = "macos")]
    let menu = Menu::with_items(
        app,
        &[
            &Submenu::with_items(
                app,
                "docbuilder",
                true,
                &[
                    &PredefinedMenuItem::about(
                        app,
                        None,
                        Some(AboutMetadata {
                            name: Some("docbuilder".into()),
                            version: Some(env!("CARGO_PKG_VERSION").into()),
                            ..Default::default()
                        }),
                    )?,
                    &PredefinedMenuItem::separator(app)?,
                    &settings_item,
                    &PredefinedMenuItem::separator(app)?,
                    &PredefinedMenuItem::hide(app, None)?,
                    &PredefinedMenuItem::hide_others(app, None)?,
                    &PredefinedMenuItem::separator(app)?,
                    &PredefinedMenuItem::quit(app, None)?,
                ],
            )?,
            &Submenu::with_items(
                app,
                strings.file_menu,
                true,
                &[&file_new, &file_open, &file_save],
            )?,
            &edit_menu(app, strings.edit_menu)?,
        ],
    )?;

    #[cfg(not(target_os = "macos"))]
    let menu = Menu::with_items(
        app,
        &[
            &Submenu::with_items(
                app,
                strings.file_menu,
                true,
                &[
                    &file_new,
                    &file_open,
                    &file_save,
                    &PredefinedMenuItem::separator(app)?,
                    &settings_item,
                    &PredefinedMenuItem::separator(app)?,
                    &PredefinedMenuItem::quit(app, None)?,
                ],
            )?,
            &edit_menu(app, strings.edit_menu)?,
        ],
    )?;

    Ok(menu)
}

pub fn is_settings_menu_event(event_id: &str) -> bool {
    event_id == SETTINGS_MENU_ID
}

pub fn is_file_new_event(event_id: &str) -> bool {
    event_id == FILE_NEW_ID
}

pub fn is_file_open_event(event_id: &str) -> bool {
    event_id == FILE_OPEN_ID
}

pub fn is_file_save_event(event_id: &str) -> bool {
    event_id == FILE_SAVE_ID
}
