//! Windows registry read helpers for Strongbox Pro Mac.

pub const APP_KEY: &str = "Software\\Strongbox\\Strongbox Pro Mac";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Strongbox Pro Mac";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Strongbox Pro Mac") },
        RegValue { name: "Version",     value: String::from("v3.3.16") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Strongbox Pro Mac") },
        RegValue { name: "Publisher",       value: String::from("Strongbox") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Strongbox Pro Mac\\uninstall.exe\"") },
    ]
}
