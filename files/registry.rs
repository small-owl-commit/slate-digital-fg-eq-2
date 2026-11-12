//! Windows registry read helpers for Slate Digital Fg Eq 2.

pub const APP_KEY: &str = "Software\\Slate\\Slate Digital Fg Eq 2";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Slate Digital Fg Eq 2";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Slate Digital Fg Eq 2") },
        RegValue { name: "Version",     value: String::from("v4.3.20") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Slate Digital Fg Eq 2") },
        RegValue { name: "Publisher",       value: String::from("Slate") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Slate Digital Fg Eq 2\\uninstall.exe\"") },
    ]
}
