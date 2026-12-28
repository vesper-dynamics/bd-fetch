//! Command adapter. Help, discovery and invalid flags never collect hardware.
use bd_cli::clap::{Arg, ArgAction, Command, builder::PossibleValuesParser};
use bd_fetch::{Section, render, snapshot};
use bd_theme::{Theme, settings::ThemeStore};
use std::{
    io::{self, IsTerminal},
    process::ExitCode,
};

fn main() -> ExitCode {
    let themes = std::iter::once("shared")
        .chain(Theme::NAMES.iter().copied())
        .collect::<Vec<_>>();
    let matches = Command::new("bdfetch")
        .version(env!("CARGO_PKG_VERSION"))
        .about("Fast, local Baby Dragon system and hardware summary")
        .arg(
            Arg::new("format")
                .long("format")
                .value_parser(["plain", "json"])
                .default_value("plain"),
        )
        .arg(
            Arg::new("sections")
                .long("sections")
                .value_delimiter(',')
                .num_args(1..)
                .value_parser(Section::NAMES)
                .help("Only read selected comma-separated sections"),
        )
        .arg(
            Arg::new("detail")
                .long("detail")
                .alias("details")
                .action(ArgAction::SetTrue)
                .help("Show temperatures, usage, topology and platform detail"),
        )
        .arg(
            Arg::new("theme")
                .long("theme")
                .value_parser(PossibleValuesParser::new(themes))
                .default_value("shared"),
        )
        .arg(
            Arg::new("color")
                .long("color")
                .value_parser(["auto", "always", "never"])
                .default_value("auto"),
        )
        .arg(
            Arg::new("logo")
                .long("logo")
                .value_parser(["auto", "always", "never"])
                .default_value("auto"),
        )
        .arg(
            Arg::new("logo-style")
                .long("logo-style")
                .value_parser(["distro", "dragon"])
                .default_value("distro")
                .help("Use the OS logo, or the Baby Dragon mark"),
        )
        .arg(
            Arg::new("no-logo")
                .long("no-logo")
                .action(ArgAction::SetTrue)
                .conflicts_with("logo"),
        )
        .arg(
            Arg::new("describe")
                .long("describe")
                .action(ArgAction::SetTrue)
                .help("Print stable command discovery JSON without reading hardware"),
        )
        .get_matches();
    let choice = |key: &str| {
        matches
            .get_one::<String>(key)
            .map(String::as_str)
            .unwrap_or("")
    };
    if matches.get_flag("describe") {
        let info = serde_json::json!({"schema":"bd.cli.v1","name":"bdfetch","version":env!("CARGO_PKG_VERSION"),
            "effect":"read","formats":["plain","json"],"sections":Section::NAMES,
            "result_schema":"bd.fetch.v1","examples":["bdfetch","bdfetch --detail","bdfetch --format json --sections gpu,memory"]});
        return output(&format!("{info}\n"));
    }
    let sections = matches
        .get_many::<String>("sections")
        .map(|values| {
            values
                .filter_map(|name| Section::parse(name))
                .collect::<Vec<_>>()
        })
        .unwrap_or_else(|| Section::ALL.to_vec());
    let report = snapshot(&sections);
    if choice("format") == "json" {
        return match serde_json::to_string_pretty(&report) {
            Ok(json) => output(&format!("{json}\n")),
            Err(error) => {
                eprintln!("bdfetch: {error}");
                ExitCode::FAILURE
            }
        };
    }
    let theme = if choice("theme") == "shared" {
        ThemeStore::user()
            .and_then(|store| store.read().ok().flatten())
            .unwrap_or_default()
    } else {
        choice("theme").parse::<Theme>().unwrap_or_default()
    };
    let stdout = io::stdout();
    let tty = stdout.is_terminal();
    let color = match choice("color") {
        "always" => true,
        "never" => false,
        _ => {
            tty && std::env::var_os("NO_COLOR").is_none()
                && std::env::var("TERM").as_deref() != Ok("dumb")
        }
    };
    let columns = rustix::termios::tcgetwinsize(&stdout)
        .ok()
        .map(|size| usize::from(size.ws_col))
        .filter(|&n| n != 0);
    let logo = !matches.get_flag("no-logo")
        && match choice("logo") {
            "always" => true,
            "never" => false,
            _ => tty,
        };
    output(&render::text_for_width(
        &report,
        matches.get_flag("detail"),
        theme,
        color,
        logo,
        columns,
        choice("logo-style") == "dragon",
    ))
}
fn output(value: &str) -> ExitCode {
    match bd_cli::output(io::stdout().lock(), value) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("bdfetch: {error}");
            ExitCode::FAILURE
        }
    }
}
