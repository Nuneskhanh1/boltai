//! Windows registry read helpers for Boltai.

pub const APP_KEY: &str = "Software\\Boltai\\Boltai";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Boltai";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Boltai") },
        RegValue { name: "Version",     value: String::from("v3.2.11") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Boltai") },
        RegValue { name: "Publisher",       value: String::from("Boltai") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Boltai\\uninstall.exe\"") },
    ]
}
