//! Expand the Alacritty Enhanced import placeholders.
//!
//! Modified for Alacritty Enhanced. Only `${ALACRITTY_OS}` and `${HOST_NAME}`
//! are replaced, and only inside configuration import paths.

use std::env;
use std::fs;
use std::net::IpAddr;
use std::process::Command;

const OS_PLACEHOLDER: &str = "${ALACRITTY_OS}";
const HOST_PLACEHOLDER: &str = "${HOST_NAME}";

/// Operating system name used by `${ALACRITTY_OS}`.
pub fn alacritty_os() -> &'static str {
    if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(any(
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    )) {
        "bsd"
    } else {
        "linux"
    }
}

/// Replace the supported placeholders in one import path.
///
/// Returns `None` when the path asks for `${HOST_NAME}` and no usable host
/// name can be determined. Other `${...}` text is left unchanged.
pub fn expand_import(path: &str) -> Option<String> {
    expand_import_with(path, alacritty_os(), host_name().as_deref())
}

fn expand_import_with(path: &str, os_name: &str, host_name: Option<&str>) -> Option<String> {
    let mut expanded = path.replace(OS_PLACEHOLDER, os_name);
    if expanded.contains(HOST_PLACEHOLDER) {
        let host_name = host_name.filter(|name| !name.is_empty())?;
        expanded = expanded.replace(HOST_PLACEHOLDER, host_name);
    }
    Some(expanded)
}

/// Host label used by `${HOST_NAME}`.
pub fn host_name() -> Option<String> {
    choose_hostname(&hostname_sources())
}

fn choose_hostname(values: &[String]) -> Option<String> {
    values.iter().find_map(|value| hostname_label(value))
}

fn hostname_label(value: &str) -> Option<String> {
    let text = value.trim().trim_matches('.');
    if text.is_empty() || is_skipped_name(text) || is_ip(text) {
        return None;
    }

    let label = text.split('.').next().unwrap_or("");
    if label.is_empty()
        || is_skipped_name(label)
        || label.chars().all(|ch| ch.is_ascii_digit())
        || is_ip(label)
        || !is_label(label)
    {
        return None;
    }

    Some(label.to_ascii_lowercase())
}

fn is_skipped_name(value: &str) -> bool {
    matches!(
        value.to_ascii_lowercase().as_str(),
        "localhost" | "localhost.localdomain" | "(none)" | "none" | "n/a" | "unknown"
    )
}

fn is_ip(value: &str) -> bool {
    let text = value.trim().trim_start_matches('[').trim_end_matches(']');
    let text = text.split('%').next().unwrap_or(text);
    text.parse::<IpAddr>().is_ok()
}

fn is_label(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.is_empty() || bytes.len() > 63 {
        return false;
    }
    let valid = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'-';
    bytes.iter().copied().all(valid)
        && bytes[0].is_ascii_alphanumeric()
        && bytes[bytes.len() - 1].is_ascii_alphanumeric()
}

fn hostname_sources() -> Vec<String> {
    let mut values = vec![env_value("ALACRITTY_HOST_NAME"), env_value("HOST_NAME")];

    if cfg!(target_os = "macos") {
        values.push(command_output("scutil", &["--get", "LocalHostName"]));
        values.push(command_output("scutil", &["--get", "HostName"]));
    } else if cfg!(target_os = "windows") {
        values.push(env_value("COMPUTERNAME"));
    } else {
        values.push(fs::read_to_string("/etc/hostname").unwrap_or_default());
        values.push(command_output("hostnamectl", &["--static"]));
    }

    if !cfg!(target_os = "windows") {
        values.push(command_output("hostname", &["-s"]));
    }
    values.push(command_output("hostname", &[]));
    values
}

fn env_value(name: &str) -> String {
    env::var(name).unwrap_or_default()
}

fn command_output(program: &str, args: &[&str]) -> String {
    Command::new(program)
        .args(args)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn os_name_matches_this_target() {
        let expected = if cfg!(target_os = "macos") {
            "macos"
        } else if cfg!(target_os = "windows") {
            "windows"
        } else if cfg!(any(
            target_os = "freebsd",
            target_os = "openbsd",
            target_os = "netbsd",
            target_os = "dragonfly"
        )) {
            "bsd"
        } else {
            "linux"
        };
        assert_eq!(alacritty_os(), expected);
    }

    #[test]
    fn expands_only_supported_placeholders() {
        let expanded = expand_import_with(
            "~/.config/alacritty/${ALACRITTY_OS}-${HOST_NAME}-${HOME}.toml",
            "macos",
            Some("jmbp13"),
        );
        assert_eq!(expanded.as_deref(), Some("~/.config/alacritty/macos-jmbp13-${HOME}.toml"));
    }

    #[test]
    fn skips_host_import_when_name_is_missing() {
        assert_eq!(expand_import_with("hosts/${HOST_NAME}.toml", "linux", None), None);
    }

    #[test]
    fn leaves_plain_paths_unchanged() {
        assert_eq!(expand_import_with("macos.toml", "linux", None).as_deref(), Some("macos.toml"));
    }

    #[test]
    fn rejects_ip_and_numeric_labels() {
        assert_eq!(hostname_label("192.168.1.20"), None);
        assert_eq!(hostname_label("192"), None);
        assert_eq!(hostname_label("localhost"), None);
        assert_eq!(hostname_label("(none)"), None);
    }

    #[test]
    fn accepts_machine_names() {
        assert_eq!(hostname_label("JMBP13.local").as_deref(), Some("jmbp13"));
        assert_eq!(hostname_label("jmba13").as_deref(), Some("jmba13"));
    }

    #[test]
    fn prefers_the_first_usable_source() {
        let chosen = choose_hostname(&[
            "192.168.1.20".into(),
            "localhost".into(),
            "jmba13".into(),
            "other".into(),
        ]);
        assert_eq!(chosen.as_deref(), Some("jmba13"));
    }
}
