//! Windows registry read helpers for Ashampoo Winoptimizer 25.

pub const APP_KEY: &str = "Software\\Ashampoo\\Ashampoo Winoptimizer 25";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ashampoo Winoptimizer 25";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ashampoo Winoptimizer 25") },
        RegValue { name: "Version",     value: String::from("v3.3.18") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ashampoo Winoptimizer 25") },
        RegValue { name: "Publisher",       value: String::from("Ashampoo") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ashampoo Winoptimizer 25\\uninstall.exe\"") },
    ]
}
