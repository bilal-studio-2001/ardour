//! Windows registry read helpers for Ardour.

pub const APP_KEY: &str = "Software\\Ardour\\Ardour";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ardour";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ardour") },
        RegValue { name: "Version",     value: String::from("v1.3.20") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ardour") },
        RegValue { name: "Publisher",       value: String::from("Ardour") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ardour\\uninstall.exe\"") },
    ]
}
