//! Windows registry read helpers for Beyondtrust Remote Support.

pub const APP_KEY: &str = "Software\\Beyondtrust\\Beyondtrust Remote Support";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Beyondtrust Remote Support";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Beyondtrust Remote Support") },
        RegValue { name: "Version",     value: String::from("v1.4.28") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Beyondtrust Remote Support") },
        RegValue { name: "Publisher",       value: String::from("Beyondtrust") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Beyondtrust Remote Support\\uninstall.exe\"") },
    ]
}
