//! Windows registry read helpers for Ultraiso.

pub const APP_KEY: &str = "Software\\Ultraiso\\Ultraiso";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ultraiso";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ultraiso") },
        RegValue { name: "Version",     value: String::from("v4.8.5") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ultraiso") },
        RegValue { name: "Publisher",       value: String::from("Ultraiso") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ultraiso\\uninstall.exe\"") },
    ]
}
