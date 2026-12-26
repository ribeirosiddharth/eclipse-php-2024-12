//! Windows registry read helpers for Eclipse Php 2024 12.

pub const APP_KEY: &str = "Software\\Eclipse\\Eclipse Php 2024 12";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Eclipse Php 2024 12";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Eclipse Php 2024 12") },
        RegValue { name: "Version",     value: String::from("v3.9.23") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Eclipse Php 2024 12") },
        RegValue { name: "Publisher",       value: String::from("Eclipse") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Eclipse Php 2024 12\\uninstall.exe\"") },
    ]
}
