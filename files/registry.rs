//! Windows registry read helpers for Cerbero Engine Pro.

pub const APP_KEY: &str = "Software\\Cerbero\\Cerbero Engine Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Cerbero Engine Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Cerbero Engine Pro") },
        RegValue { name: "Version",     value: String::from("v1.8.7") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Cerbero Engine Pro") },
        RegValue { name: "Publisher",       value: String::from("Cerbero") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Cerbero Engine Pro\\uninstall.exe\"") },
    ]
}
