//! Windows registry read helpers for Pixar Renderman.

pub const APP_KEY: &str = "Software\\Pixar\\Pixar Renderman";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pixar Renderman";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pixar Renderman") },
        RegValue { name: "Version",     value: String::from("v4.1.10") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pixar Renderman") },
        RegValue { name: "Publisher",       value: String::from("Pixar") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pixar Renderman\\uninstall.exe\"") },
    ]
}
