//! Windows registry read helpers for Plugin Alliance Brainworx Bx Console Focusrite Sc.

pub const APP_KEY: &str = "Software\\Plugin\\Plugin Alliance Brainworx Bx Console Focusrite Sc";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Plugin Alliance Brainworx Bx Console Focusrite Sc";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Plugin Alliance Brainworx Bx Console Focusrite Sc") },
        RegValue { name: "Version",     value: String::from("v1.0.8") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Plugin Alliance Brainworx Bx Console Focusrite Sc") },
        RegValue { name: "Publisher",       value: String::from("Plugin") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Plugin Alliance Brainworx Bx Console Focusrite Sc\\uninstall.exe\"") },
    ]
}
