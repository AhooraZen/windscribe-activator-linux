mod cleaner;
mod config;
mod messages;

use std::env;
use std::process::{Command, ExitCode};

use cleaner::{CleanOutcome, Target, clean_target, existing_paths, target_paths};
use config::{AppPaths, Lang, load_lang_from, save_lang_to};

#[derive(Debug, PartialEq, Eq)]
enum CleanScope {
    One(Target),
    All,
}

#[derive(Debug, PartialEq, Eq)]
enum Cmd {
    Status,
    Clean(CleanScope),
    Lang(Option<Lang>),
    Info,
    About,
    Contact { open: bool },
    Help,
    Version,
}

struct ParsedArgs {
    lang_override: Option<Lang>,
    cmd: Cmd,
}

fn parse_args<I>(args: I) -> Result<ParsedArgs, String>
where
    I: IntoIterator<Item = String>,
{
    let mut it = args.into_iter();
    let _bin = it.next();
    let mut lang_override = None;
    let mut rest = Vec::new();

    while let Some(arg) = it.next() {
        if arg == "--lang" {
            let val = it
                .next()
                .ok_or_else(|| "missing value for --lang (expected 'en' or 'fa')".to_string())?;
            lang_override = Some(
                Lang::parse(&val)
                    .ok_or_else(|| format!("invalid language '{val}' (expected 'en' or 'fa')"))?,
            );
        } else if let Some(val) = arg.strip_prefix("--lang=") {
            lang_override = Some(
                Lang::parse(val)
                    .ok_or_else(|| format!("invalid language '{val}' (expected 'en' or 'fa')"))?,
            );
        } else {
            rest.push(arg);
        }
    }

    let cmd = if rest.iter().any(|a| a == "-h" || a == "--help") {
        Cmd::Help
    } else {
        match rest.as_slice() {
            [] => Cmd::Status,
            [s] if s == "help" => Cmd::Help,
            [s, _] if s == "help" => Cmd::Help,
            [s] if s == "-V" || s == "--version" || s == "version" => Cmd::Version,
            [s] if s == "status" => Cmd::Status,
            [s] if s == "info" => Cmd::Info,
            [s] if s == "about" => Cmd::About,
            [s] if s == "contact" => Cmd::Contact { open: false },
            [s, f] if s == "contact" && f == "--open" => Cmd::Contact { open: true },
            [s] if s == "lang" => Cmd::Lang(None),
            [s, l] if s == "lang" => {
                let parsed = Lang::parse(l)
                    .ok_or_else(|| format!("invalid language '{l}' (expected 'en' or 'fa')"))?;
                Cmd::Lang(Some(parsed))
            }
            [s, t] if s == "clean" || s == "delete" => {
                let scope = if t.eq_ignore_ascii_case("all") {
                    CleanScope::All
                } else {
                    CleanScope::One(Target::parse(t).ok_or_else(|| {
                        format!(
                            "unknown target '{t}' (expected 'net-control-port', 'windscribe2', or 'all')"
                        )
                    })?)
                };
                Cmd::Clean(scope)
            }
            _ => return Err(format!("unexpected arguments: {}", rest.join(" "))),
        }
    };

    Ok(ParsedArgs { lang_override, cmd })
}

fn cmd_status(paths: &AppPaths, lang: Lang) {
    println!("{}", messages::APP_VERSION);
    println!("{}", messages::subtitle(lang));
    println!(
        "{}: {}",
        if lang == Lang::Fa {
            "زبان"
        } else {
            "Language"
        },
        lang.as_code()
    );
    for target in [Target::NetControlPort, Target::Windscribe2] {
        let found = existing_paths(paths, target);
        let state = if found.is_empty() {
            if lang == Lang::Fa {
                "موجود نیست"
            } else {
                "not found"
            }
        } else if lang == Lang::Fa {
            "موجود"
        } else {
            "present"
        };
        println!("- {}: {}", target.name(), state);
        let candidates = if found.is_empty() {
            target_paths(paths, target)
        } else {
            found
        };
        for p in candidates {
            println!("    {}", p.display());
        }
    }
    println!("{}", messages::powered_by(lang));
}

fn cmd_clean(paths: &AppPaths, lang: Lang, scope: CleanScope) -> bool {
    let targets: &[Target] = match scope {
        CleanScope::One(Target::NetControlPort) => &[Target::NetControlPort],
        CleanScope::One(Target::Windscribe2) => &[Target::Windscribe2],
        CleanScope::All => &[Target::NetControlPort, Target::Windscribe2],
    };

    let mut all_ok = true;
    for &target in targets {
        println!("{}", messages::checking(lang));
        match clean_target(paths, target) {
            Ok(CleanOutcome::NotFound) => {
                println!("{}", messages::not_found(lang, target));
            }
            Ok(CleanOutcome::Deleted(deleted)) => {
                println!("{}", messages::deleted_ok(lang, target));
                for p in deleted {
                    println!("  - {}", p.display());
                }
            }
            Err(err) => {
                eprintln!("{}", messages::delete_error(lang, target, &err.to_string()));
                all_ok = false;
            }
        }
    }
    all_ok
}

fn cmd_lang(paths: &AppPaths, current: Lang, next: Option<Lang>) -> bool {
    let Some(new_lang) = next else {
        println!("{}", current.as_code());
        return true;
    };
    match save_lang_to(paths.app_config_dir.as_deref(), new_lang) {
        Ok(path) => {
            let msg = match new_lang {
                Lang::En => format!("Language set to 'en' ({})", path.display()),
                Lang::Fa => format!("زبان روی 'fa' تنظیم شد ({})", path.display()),
            };
            println!("{msg}");
            true
        }
        Err(err) => {
            eprintln!("failed to save lang.cfg: {err}");
            false
        }
    }
}

fn cmd_contact(lang: Lang, open: bool) -> bool {
    println!("{}", messages::contact_text(lang));
    if !open {
        return true;
    }
    match Command::new("xdg-open").arg(messages::GITHUB_URL).status() {
        Ok(st) if st.success() => true,
        Ok(st) => {
            eprintln!("xdg-open exited with status {st}");
            false
        }
        Err(err) => {
            eprintln!("failed to launch xdg-open: {err}");
            false
        }
    }
}

fn main() -> ExitCode {
    let parsed = match parse_args(env::args()) {
        Ok(p) => p,
        Err(err) => {
            eprintln!("error: {err}");
            eprintln!("run with --help for usage");
            return ExitCode::from(2);
        }
    };

    let paths = AppPaths::from_env();
    let lang = parsed
        .lang_override
        .unwrap_or_else(|| load_lang_from(paths.app_config_dir.as_deref()));

    let ok = match parsed.cmd {
        Cmd::Status => {
            cmd_status(&paths, lang);
            true
        }
        Cmd::Clean(scope) => cmd_clean(&paths, lang, scope),
        Cmd::Lang(next) => cmd_lang(&paths, lang, next),
        Cmd::Info => {
            println!("{}", messages::info_text(lang));
            true
        }
        Cmd::About => {
            println!("{}", messages::about_text(lang));
            true
        }
        Cmd::Contact { open } => cmd_contact(lang, open),
        Cmd::Help => {
            println!("{}", messages::help_text(lang));
            true
        }
        Cmd::Version => {
            println!("{}", messages::APP_VERSION);
            true
        }
    };

    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TempWorkspace {
        root: PathBuf,
        paths: AppPaths,
    }

    impl TempWorkspace {
        fn new(label: &str) -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let root = env::temp_dir().join(format!(
                "ws_act_unit_{label}_{}_{nanos}",
                std::process::id()
            ));
            let app_cfg = root.join("app_cfg");
            let ws_cfg = root.join("ws_cfg");
            let ws_data = root.join("ws_data");
            fs::create_dir_all(&ws_cfg).unwrap();
            fs::create_dir_all(&ws_data).unwrap();
            Self {
                root,
                paths: AppPaths {
                    app_config_dir: Some(app_cfg),
                    windscribe_config_dir: Some(ws_cfg),
                    windscribe_data_dir: Some(ws_data),
                },
            }
        }
    }

    impl Drop for TempWorkspace {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn parse_args_variants() {
        let args = |s: &[&str]| {
            std::iter::once("bin".to_string())
                .chain(s.iter().map(|x| (*x).to_string()))
                .collect::<Vec<_>>()
        };

        assert_eq!(parse_args(args(&[])).unwrap().cmd, Cmd::Status);
        assert_eq!(
            parse_args(args(&["--lang", "fa", "about"]))
                .unwrap()
                .lang_override,
            Some(Lang::Fa)
        );
        assert_eq!(
            parse_args(args(&["--lang=EN-US", "info"]))
                .unwrap()
                .lang_override,
            Some(Lang::En)
        );
        assert_eq!(
            parse_args(args(&["clean", "--help"])).unwrap().cmd,
            Cmd::Help
        );
        assert_eq!(
            parse_args(args(&["clean", "net-control-port"]))
                .unwrap()
                .cmd,
            Cmd::Clean(CleanScope::One(Target::NetControlPort))
        );
        assert_eq!(
            parse_args(args(&["delete", "ws2"])).unwrap().cmd,
            Cmd::Clean(CleanScope::One(Target::Windscribe2))
        );
        assert_eq!(
            parse_args(args(&["clean", "all"])).unwrap().cmd,
            Cmd::Clean(CleanScope::All)
        );
        assert!(parse_args(args(&["clean", "bogus"])).is_err());
        assert!(parse_args(args(&["--lang"])).is_err());
        assert!(parse_args(args(&["--lang", "de"])).is_err());
    }

    #[test]
    fn lang_persistence_roundtrip() {
        let ws = TempWorkspace::new("lang");
        let dir = ws.paths.app_config_dir.as_deref();
        assert_eq!(load_lang_from(dir), Lang::En);
        save_lang_to(dir, Lang::Fa).unwrap();
        assert_eq!(load_lang_from(dir), Lang::Fa);
        save_lang_to(dir, Lang::En).unwrap();
        assert_eq!(load_lang_from(dir), Lang::En);
    }

    #[test]
    fn clean_targets_not_found_and_deleted() {
        let ws = TempWorkspace::new("clean");
        let ws_cfg = ws.paths.windscribe_config_dir.as_ref().unwrap();
        let ws_data = ws.paths.windscribe_data_dir.as_ref().unwrap();

        assert_eq!(
            clean_target(&ws.paths, Target::NetControlPort).unwrap(),
            CleanOutcome::NotFound
        );

        let ncp_file = ws_cfg.join("NetControlPort.conf");
        fs::write(&ncp_file, "port=1234").unwrap();
        match clean_target(&ws.paths, Target::NetControlPort).unwrap() {
            CleanOutcome::Deleted(paths) => assert_eq!(paths, vec![ncp_file.clone()]),
            CleanOutcome::NotFound => panic!("expected Deleted"),
        }
        assert!(!ncp_file.exists());

        let ws2_file = ws_cfg.join("Windscribe2.conf");
        let ws2_dir = ws_data.join("Windscribe2");
        fs::write(&ws2_file, "[General]\n").unwrap();
        fs::create_dir_all(&ws2_dir).unwrap();
        fs::write(ws2_dir.join("state"), "1").unwrap();

        match clean_target(&ws.paths, Target::Windscribe2).unwrap() {
            CleanOutcome::Deleted(paths) => assert_eq!(paths.len(), 2),
            CleanOutcome::NotFound => panic!("expected Deleted"),
        }
        assert!(!ws2_file.exists());
        assert!(!ws2_dir.exists());
    }
}
