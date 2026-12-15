//! Windows registry read helpers for Toontrack Rock Foundry Sdx.

pub const APP_KEY: &str = "Software\\Toontrack\\Toontrack Rock Foundry Sdx";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Toontrack Rock Foundry Sdx";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Toontrack Rock Foundry Sdx") },
        RegValue { name: "Version",     value: String::from("v2.4.12") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Toontrack Rock Foundry Sdx") },
        RegValue { name: "Publisher",       value: String::from("Toontrack") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Toontrack Rock Foundry Sdx\\uninstall.exe\"") },
    ]
}
