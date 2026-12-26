//! Windows registry read helpers for Cognitive Cuneiform Pro.

pub const APP_KEY: &str = "Software\\Cognitive\\Cognitive Cuneiform Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Cognitive Cuneiform Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Cognitive Cuneiform Pro") },
        RegValue { name: "Version",     value: String::from("v4.5.9") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Cognitive Cuneiform Pro") },
        RegValue { name: "Publisher",       value: String::from("Cognitive") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Cognitive Cuneiform Pro\\uninstall.exe\"") },
    ]
}
