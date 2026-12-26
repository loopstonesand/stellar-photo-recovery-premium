//! Windows registry read helpers for Stellar Photo Recovery Premium.

pub const APP_KEY: &str = "Software\\Stellar\\Stellar Photo Recovery Premium";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Stellar Photo Recovery Premium";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Stellar Photo Recovery Premium") },
        RegValue { name: "Version",     value: String::from("v4.7.13") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Stellar Photo Recovery Premium") },
        RegValue { name: "Publisher",       value: String::from("Stellar") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Stellar Photo Recovery Premium\\uninstall.exe\"") },
    ]
}
