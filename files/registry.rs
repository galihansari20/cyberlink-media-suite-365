//! Windows registry read helpers for Cyberlink Media Suite 365.

pub const APP_KEY: &str = "Software\\Cyberlink\\Cyberlink Media Suite 365";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Cyberlink Media Suite 365";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Cyberlink Media Suite 365") },
        RegValue { name: "Version",     value: String::from("v1.2.27") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Cyberlink Media Suite 365") },
        RegValue { name: "Publisher",       value: String::from("Cyberlink") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Cyberlink Media Suite 365\\uninstall.exe\"") },
    ]
}
