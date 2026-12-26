//! Windows registry read helpers for Maintype Font Manager Pro 12.

pub const APP_KEY: &str = "Software\\Maintype\\Maintype Font Manager Pro 12";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Maintype Font Manager Pro 12";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Maintype Font Manager Pro 12") },
        RegValue { name: "Version",     value: String::from("v2.1.20") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Maintype Font Manager Pro 12") },
        RegValue { name: "Publisher",       value: String::from("Maintype") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Maintype Font Manager Pro 12\\uninstall.exe\"") },
    ]
}
