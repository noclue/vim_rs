//! The user agent, which vCenter shows in its list of sessions.

/// Fixed, also for `vc_auto`, so that vCenter's session list stays the same.
const LIB_NAME: &str = "vim_rs";

pub(crate) fn user_agent(app: Option<(&str, &str)>) -> String {
    let app = match app {
        Some((name, version)) => format!("{name}/{version}"),
        None => executable_name().unwrap_or_else(|| "unknown".to_string()),
    };
    format!(
        "{app} ({LIB_NAME}/{}; {}; {}; rustc/{})",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
        env!("RUSTC_VERSION"),
    )
}

fn executable_name() -> Option<String> {
    let path = std::env::current_exe().ok()?;
    let name = path.file_name()?.to_str()?;
    // A header can't carry anything else.
    let ok = |c: char| c.is_ascii_graphic() || c == ' ';
    Some(name.replace(|c| !ok(c), "_"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_format_that_vcenter_shows() {
        let agent = user_agent(Some(("my-app", "1.2")));
        let start = concat!("my-app/1.2 (vim_rs/", env!("CARGO_PKG_VERSION"), "; ");
        assert!(agent.starts_with(start), "{agent}");
        assert!(agent.contains("; rustc/") && agent.ends_with(')'));
        assert!(user_agent(None).contains(" (vim_rs/"));
    }
}
