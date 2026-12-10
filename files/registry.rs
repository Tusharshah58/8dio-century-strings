//! Windows registry read helpers for 8Dio Century Strings.

pub const APP_KEY: &str = "Software\\8Dio\\8Dio Century Strings";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\8Dio Century Strings";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\8Dio Century Strings") },
        RegValue { name: "Version",     value: String::from("v1.6.10") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("8Dio Century Strings") },
        RegValue { name: "Publisher",       value: String::from("8Dio") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\8Dio Century Strings\\uninstall.exe\"") },
    ]
}
