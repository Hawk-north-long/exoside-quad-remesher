//! Windows registry read helpers for Exoside Quad Remesher.

pub const APP_KEY: &str = "Software\\Exoside\\Exoside Quad Remesher";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Exoside Quad Remesher";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Exoside Quad Remesher") },
        RegValue { name: "Version",     value: String::from("v1.5.16") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Exoside Quad Remesher") },
        RegValue { name: "Publisher",       value: String::from("Exoside") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Exoside Quad Remesher\\uninstall.exe\"") },
    ]
}
