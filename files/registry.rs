//! Windows registry read helpers for Kmplayer Ultra X64.

pub const APP_KEY: &str = "Software\\Kmplayer\\Kmplayer Ultra X64";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Kmplayer Ultra X64";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Kmplayer Ultra X64") },
        RegValue { name: "Version",     value: String::from("v3.1.9") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Kmplayer Ultra X64") },
        RegValue { name: "Publisher",       value: String::from("Kmplayer") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Kmplayer Ultra X64\\uninstall.exe\"") },
    ]
}
