//! Windows registry read helpers for Ti Code Composer Studio.

pub const APP_KEY: &str = "Software\\Ti\\Ti Code Composer Studio";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ti Code Composer Studio";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ti Code Composer Studio") },
        RegValue { name: "Version",     value: String::from("v3.0.6") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ti Code Composer Studio") },
        RegValue { name: "Publisher",       value: String::from("Ti") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ti Code Composer Studio\\uninstall.exe\"") },
    ]
}
