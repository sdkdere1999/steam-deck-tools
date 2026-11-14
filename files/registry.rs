//! Windows registry read helpers for Steam Deck Tools.

pub const APP_KEY: &str = "Software\\Steam\\Steam Deck Tools";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Steam Deck Tools";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Steam Deck Tools") },
        RegValue { name: "Version",     value: String::from("v2.5.23") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Steam Deck Tools") },
        RegValue { name: "Publisher",       value: String::from("Steam") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Steam Deck Tools\\uninstall.exe\"") },
    ]
}
