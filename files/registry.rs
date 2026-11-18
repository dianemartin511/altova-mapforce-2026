//! Windows registry read helpers for Altova Mapforce 2026.

pub const APP_KEY: &str = "Software\\Altova\\Altova Mapforce 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Altova Mapforce 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Altova Mapforce 2026") },
        RegValue { name: "Version",     value: String::from("v1.5.25") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Altova Mapforce 2026") },
        RegValue { name: "Publisher",       value: String::from("Altova") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Altova Mapforce 2026\\uninstall.exe\"") },
    ]
}
