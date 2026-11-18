//! Windows registry read helpers for Cyberlink Powerdirector 24.

pub const APP_KEY: &str = "Software\\Cyberlink\\Cyberlink Powerdirector 24";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Cyberlink Powerdirector 24";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Cyberlink Powerdirector 24") },
        RegValue { name: "Version",     value: String::from("v3.8.21") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Cyberlink Powerdirector 24") },
        RegValue { name: "Publisher",       value: String::from("Cyberlink") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Cyberlink Powerdirector 24\\uninstall.exe\"") },
    ]
}
