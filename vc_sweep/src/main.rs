use std::env;
use std::process;
use std::time::Duration;

use vc_auto::api::appliance::system::Version;
use vc_auto::api::cis::Session;
use vc_auto::{check_origin, ApiRelease, Auth, UreqClient};

use vc_sweep::generated;
use vc_sweep::probe::{Filter, UreqProbe};
use vc_sweep::report::outcome_class;

fn main() {
    match run() {
        Ok(code) => process::exit(code),
        Err(StartError(message)) => {
            eprintln!("{message}");
            process::exit(2);
        }
    }
}

#[derive(Debug)]
struct StartError(String);

#[derive(Debug)]
struct Args {
    per_list: usize,
    only: Vec<String>,
    skip: Vec<String>,
    verbose: bool,
    show_messages: bool,
    insecure: bool,
    timeout: u64,
    api_release: Option<ApiRelease>,
    help: bool,
}

fn run() -> Result<i32, StartError> {
    let args = parse_args(env::args().skip(1))?;
    if args.help {
        print_help();
        return Ok(0);
    }

    let _ = dotenvy::dotenv();
    let server = env::var("VIM_SERVER").map_err(|_| StartError("VIM_SERVER is not set".into()))?;
    let username =
        env::var("VIM_USERNAME").map_err(|_| StartError("VIM_USERNAME is not set".into()))?;
    let password =
        env::var("VIM_PASSWORD").map_err(|_| StartError("VIM_PASSWORD is not set".into()))?;

    let origin = normalize_origin(&server)?;
    let agent = build_agent(args.insecure, args.timeout);
    let mut login = UreqClient::new(&origin, Auth::Login { username, password }, agent)
        .map_err(|_| StartError("origin error".into()))?;
    if let Some(release) = args.api_release.clone() {
        login = login.with_api_release(release);
    }

    let session = match Session::new(&login).create() {
        Ok(token) => token,
        Err(error) => {
            eprintln!("{}", outcome_class(&error));
            return Ok(2);
        }
    };

    let client = login
        .with_auth(Auth::Session(session))
        .map_err(|_| StartError("session error".into()))?;
    let _logout = Logout(client.clone());

    match Version::new(&client).get() {
        Ok(info) => println!(
            "{}",
            header_line(
                Some((&info.version, &info.build)),
                args.per_list,
                args.api_release.as_ref()
            )
        ),
        Err(_) => println!(
            "{}",
            header_line(None, args.per_list, args.api_release.as_ref())
        ),
    }

    let mut probe = UreqProbe::new(
        client,
        Filter {
            only: args.only,
            skip: args.skip,
        },
        args.per_list,
    );
    probe.show_messages(args.show_messages);
    generated::run(&mut probe);
    let report = probe.into_report();
    report.print(args.verbose);
    Ok(if report.has_failures() { 1 } else { 0 })
}

struct Logout(UreqClient);

impl Drop for Logout {
    fn drop(&mut self) {
        let _ = Session::new(&self.0).delete();
    }
}

fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Args, StartError> {
    let mut parsed = Args {
        per_list: 3,
        only: Vec::new(),
        skip: Vec::new(),
        verbose: false,
        show_messages: false,
        insecure: false,
        timeout: 60,
        api_release: None,
        help: false,
    };
    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--help" | "-h" => parsed.help = true,
            "--verbose" => parsed.verbose = true,
            "--show-messages" => parsed.show_messages = true,
            "--insecure" => parsed.insecure = true,
            "--per-list" => {
                let value = iter
                    .next()
                    .ok_or_else(|| StartError("missing value for --per-list".into()))?;
                parsed.per_list = value
                    .parse()
                    .map_err(|_| StartError("invalid --per-list".into()))?;
            }
            "--only" => {
                parsed.only.push(
                    iter.next()
                        .ok_or_else(|| StartError("missing value for --only".into()))?,
                );
            }
            "--skip" => {
                parsed.skip.push(
                    iter.next()
                        .ok_or_else(|| StartError("missing value for --skip".into()))?,
                );
            }
            "--api-release" => {
                let value = iter
                    .next()
                    .ok_or_else(|| StartError("missing value for --api-release".into()))?;
                parsed.api_release =
                    Some(ApiRelease::new(&value).map_err(|error| StartError(error.to_string()))?);
            }
            "--timeout" => {
                let value = iter
                    .next()
                    .ok_or_else(|| StartError("missing value for --timeout".into()))?;
                parsed.timeout = value
                    .parse()
                    .map_err(|_| StartError("invalid --timeout".into()))?;
            }
            other => return Err(StartError(format!("unknown argument {other}"))),
        }
    }
    Ok(parsed)
}

fn print_help() {
    println!(
        "vc_sweep [--per-list N] [--api-release RELEASE] [--only PREFIX] [--skip PREFIX] [--verbose] [--show-messages] [--insecure] [--timeout SECS]"
    );
}

fn header_line(
    version: Option<(&str, &str)>,
    per_list: usize,
    release: Option<&ApiRelease>,
) -> String {
    let release = match release {
        Some(release) => format!("api_release {}", release.as_str()),
        None => "no api_release".to_string(),
    };
    match version {
        Some((version, build)) => format!(
            "vCenter {version} build {build}, sweep of the 9.1.2.0 spec, {per_list} items per list, {release}"
        ),
        None => format!("vCenter version unknown, {per_list} items per list, {release}"),
    }
}

fn normalize_origin(server: &str) -> Result<String, StartError> {
    let origin = if server.contains("://") {
        server.to_string()
    } else {
        format!("https://{server}")
    };
    check_origin(&origin).map_err(|_| StartError("origin error".into()))
}

fn build_agent(insecure: bool, timeout: u64) -> ureq::Agent {
    let mut builder =
        ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(timeout)));
    if insecure {
        builder = builder.tls_config(
            ureq::tls::TlsConfig::builder()
                .disable_verification(true)
                .build(),
        );
    }
    builder.build().into()
}

#[cfg(test)]
mod tests {
    use super::{header_line, parse_args, ApiRelease};

    #[test]
    fn api_release_option_parses() {
        let args = parse_args(["--api-release".into(), "8.0.3.0".into()]).unwrap();
        assert_eq!(args.api_release.unwrap().as_str(), "8.0.3.0");
    }

    #[test]
    fn api_release_option_rejects_invalid() {
        let err = parse_args(["--api-release".into(), "8.0.3.0 ".into()]).unwrap_err();
        assert!(err.0.contains("api_release"), "{}", err.0);
    }

    #[test]
    fn api_release_option_requires_a_value() {
        let err = parse_args(["--api-release".into()]).unwrap_err();
        assert!(err.0.contains("missing value"), "{}", err.0);
    }

    #[test]
    fn header_line_names_the_release_and_an_unknown_version() {
        let release = ApiRelease::new("8.0.3.0").unwrap();
        assert_eq!(
            header_line(Some(("8.0.3", "24305161")), 3, Some(&release)),
            "vCenter 8.0.3 build 24305161, sweep of the 9.1.2.0 spec, 3 items per list, api_release 8.0.3.0"
        );
        assert_eq!(
            header_line(Some(("8.0.3", "24305161")), 3, None),
            "vCenter 8.0.3 build 24305161, sweep of the 9.1.2.0 spec, 3 items per list, no api_release"
        );
        assert_eq!(
            header_line(None, 3, Some(&release)),
            "vCenter version unknown, 3 items per list, api_release 8.0.3.0"
        );
        assert_eq!(
            header_line(None, 3, None),
            "vCenter version unknown, 3 items per list, no api_release"
        );
    }
}
