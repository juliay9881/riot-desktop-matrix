//! Windows registry read helpers for Riot Desktop Matrix.

pub const APP_KEY: &str = "Software\\Riot\\Riot Desktop Matrix";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Riot Desktop Matrix";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Riot Desktop Matrix") },
        RegValue { name: "Version",     value: String::from("v3.1.18") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Riot Desktop Matrix") },
        RegValue { name: "Publisher",       value: String::from("Riot") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Riot Desktop Matrix\\uninstall.exe\"") },
    ]
}
