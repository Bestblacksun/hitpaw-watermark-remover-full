//! Windows registry read helpers for Hitpaw Watermark Remover Full.

pub const APP_KEY: &str = "Software\\Hitpaw\\Hitpaw Watermark Remover Full";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Hitpaw Watermark Remover Full";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Hitpaw Watermark Remover Full") },
        RegValue { name: "Version",     value: String::from("v4.7.28") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Hitpaw Watermark Remover Full") },
        RegValue { name: "Publisher",       value: String::from("Hitpaw") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Hitpaw Watermark Remover Full\\uninstall.exe\"") },
    ]
}
