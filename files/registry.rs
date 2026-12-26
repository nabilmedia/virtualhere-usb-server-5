//! Windows registry read helpers for Virtualhere Usb Server 5.

pub const APP_KEY: &str = "Software\\Virtualhere\\Virtualhere Usb Server 5";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Virtualhere Usb Server 5";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Virtualhere Usb Server 5") },
        RegValue { name: "Version",     value: String::from("v1.6.20") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Virtualhere Usb Server 5") },
        RegValue { name: "Publisher",       value: String::from("Virtualhere") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Virtualhere Usb Server 5\\uninstall.exe\"") },
    ]
}
