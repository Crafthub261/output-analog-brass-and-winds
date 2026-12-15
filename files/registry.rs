//! Windows registry read helpers for Output Analog Brass And Winds.

pub const APP_KEY: &str = "Software\\Output\\Output Analog Brass And Winds";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Output Analog Brass And Winds";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Output Analog Brass And Winds") },
        RegValue { name: "Version",     value: String::from("v1.4.18") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Output Analog Brass And Winds") },
        RegValue { name: "Publisher",       value: String::from("Output") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Output Analog Brass And Winds\\uninstall.exe\"") },
    ]
}
