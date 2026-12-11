//! Windows registry read helpers for Deswik Cad.

pub const APP_KEY: &str = "Software\\Deswik\\Deswik Cad";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Deswik Cad";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Deswik Cad") },
        RegValue { name: "Version",     value: String::from("v2.0.6") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Deswik Cad") },
        RegValue { name: "Publisher",       value: String::from("Deswik") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Deswik Cad\\uninstall.exe\"") },
    ]
}
