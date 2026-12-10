use std::fs;
#[cfg(unix)]
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};

const BIN: &str = env!("CARGO_BIN_EXE_windscribe-activator");

struct MockEnv {
    root: PathBuf,
    app_cfg: PathBuf,
    ws_cfg: PathBuf,
    ws_data: PathBuf,
    bin_dir: PathBuf,
}

impl MockEnv {
    fn new(name: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root =
            std::env::temp_dir().join(format!("ws_act_e2e_{name}_{}_{nanos}", std::process::id()));
        let app_cfg = root.join("app_cfg");
        let ws_cfg = root.join("ws_cfg");
        let ws_data = root.join("ws_data");
        let bin_dir = root.join("bin");
        fs::create_dir_all(&ws_cfg).unwrap();
        fs::create_dir_all(&ws_data).unwrap();
        fs::create_dir_all(&bin_dir).unwrap();
        Self {
            root,
            app_cfg,
            ws_cfg,
            ws_data,
            bin_dir,
        }
    }

    fn run(&self, args: &[&str]) -> Output {
        let orig_path = std::env::var_os("PATH").unwrap_or_default();
        let mut new_path = std::ffi::OsString::from(&self.bin_dir);
        new_path.push(":");
        new_path.push(orig_path);

        Command::new(BIN)
            .args(args)
            .env("WINDSCRIBE_ACTIVATOR_CONFIG_DIR", &self.app_cfg)
            .env("WINDSCRIBE_CONFIG_DIR", &self.ws_cfg)
            .env("WINDSCRIBE_DATA_DIR", &self.ws_data)
            .env("PATH", new_path)
            .output()
            .expect("failed to execute windscribe-activator binary")
    }

    fn stdout_str(out: &Output) -> String {
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    fn stderr_str(out: &Output) -> String {
        String::from_utf8_lossy(&out.stderr).into_owned()
    }

    #[cfg(unix)]
    fn install_mock_xdg_open(&self, exit_code: i32) -> PathBuf {
        let log = self.root.join("xdg_open.log");
        let script = self.bin_dir.join("xdg-open");
        let body = format!(
            "#!/bin/sh\nprintf '%s\\n' \"$1\" >> \"{}\"\nexit {exit_code}\n",
            log.display()
        );
        fs::write(&script, body).unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
        log
    }
}

impl Drop for MockEnv {
    fn drop(&mut self) {
        // Restore permissions on any read-only dirs created during error-path tests before cleanup.
        #[cfg(unix)]
        {
            let _ = fs::set_permissions(&self.ws_cfg, fs::Permissions::from_mode(0o755));
        }
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn seed_mock_windscribe(ws_cfg: &Path, ws_data: &Path) {
    fs::write(ws_cfg.join("NetControlPort.conf"), "port=443\n").unwrap();
    fs::create_dir_all(ws_cfg.join("NetControlPort")).unwrap();
    fs::write(ws_cfg.join("NetControlPort").join("lock"), "1").unwrap();

    fs::write(ws_cfg.join("Windscribe2.conf"), "[General]\nauth=token\n").unwrap();
    fs::create_dir_all(ws_cfg.join("Windscribe2")).unwrap();
    fs::write(ws_cfg.join("Windscribe2").join("cache.dat"), "abc").unwrap();
    fs::create_dir_all(ws_data.join("Windscribe2")).unwrap();
    fs::write(ws_data.join("Windscribe2").join("device.id"), "xyz").unwrap();

    // Unrelated config file must never be touched.
    fs::write(ws_cfg.join("unrelated.conf"), "keep=true\n").unwrap();
}

#[test]
fn e2e_status_and_clean_all_lifecycle() {
    let env = MockEnv::new("lifecycle");

    // 1. Initially missing
    let st1 = env.run(&[]);
    assert!(st1.status.success());
    let s1 = MockEnv::stdout_str(&st1);
    assert!(s1.contains("NetControlPort: not found"));
    assert!(s1.contains("Windscribe2: not found"));

    // 2. Clean when missing reports warning and exits 0
    let c_empty = env.run(&["clean", "all"]);
    assert!(c_empty.status.success());
    let ce = MockEnv::stdout_str(&c_empty);
    assert!(ce.contains("Entry NetControlPort does not exist."));
    assert!(ce.contains("Entry Windscribe2 does not exist."));

    // 3. Seed mock Windscribe files & verify status detects them
    seed_mock_windscribe(&env.ws_cfg, &env.ws_data);
    let st2 = env.run(&["status"]);
    assert!(st2.status.success());
    let s2 = MockEnv::stdout_str(&st2);
    assert!(s2.contains("NetControlPort: present"));
    assert!(s2.contains("Windscribe2: present"));

    // 4. Clean all removes targets but preserves unrelated files
    let c_all = env.run(&["clean", "all"]);
    assert!(c_all.status.success());
    let ca = MockEnv::stdout_str(&c_all);
    assert!(ca.contains("NetControlPort deleted successfully!"));
    assert!(ca.contains("Windscribe2 deleted successfully!"));
    assert!(!env.ws_cfg.join("NetControlPort.conf").exists());
    assert!(!env.ws_cfg.join("NetControlPort").exists());
    assert!(!env.ws_cfg.join("Windscribe2.conf").exists());
    assert!(!env.ws_cfg.join("Windscribe2").exists());
    assert!(!env.ws_data.join("Windscribe2").exists());
    assert!(env.ws_cfg.join("unrelated.conf").exists());

    // 5. Status is clean again
    let st3 = env.run(&["status"]);
    assert!(st3.status.success());
    assert!(MockEnv::stdout_str(&st3).contains("NetControlPort: not found"));
}

#[test]
fn e2e_single_target_clean_isolation() {
    let env = MockEnv::new("single_target");
    seed_mock_windscribe(&env.ws_cfg, &env.ws_data);

    let out = env.run(&["clean", "net-control-port"]);
    assert!(out.status.success());
    assert!(!env.ws_cfg.join("NetControlPort.conf").exists());
    assert!(!env.ws_cfg.join("NetControlPort").exists());
    assert!(env.ws_cfg.join("Windscribe2.conf").exists());
    assert!(env.ws_data.join("Windscribe2").exists());

    let out2 = env.run(&["delete", "ws2"]);
    assert!(out2.status.success());
    assert!(!env.ws_cfg.join("Windscribe2.conf").exists());
    assert!(!env.ws_data.join("Windscribe2").exists());
}

#[test]
fn e2e_bilingual_persistence_and_override() {
    let env = MockEnv::new("bilingual");

    // Default is en
    let l0 = env.run(&["lang"]);
    assert!(l0.status.success());
    assert_eq!(MockEnv::stdout_str(&l0).trim(), "en");

    // Persist Persian
    let l_set = env.run(&["lang", "fa"]);
    assert!(l_set.status.success());
    assert_eq!(
        fs::read_to_string(env.app_cfg.join("lang.cfg")).unwrap(),
        "fa"
    );

    // Subsequent invocations use Persian
    let about_fa = env.run(&["about"]);
    assert!(about_fa.status.success());
    assert!(MockEnv::stdout_str(&about_fa).contains("توسعه‌دهنده: Alvandcode"));

    let clean_fa = env.run(&["clean", "net-control-port"]);
    assert!(clean_fa.status.success());
    assert!(MockEnv::stdout_str(&clean_fa).contains("ورودی NetControlPort قبلاً وجود ندارد."));

    // --lang en overrides for one run without altering lang.cfg
    let info_en = env.run(&["--lang", "en", "info"]);
    assert!(info_en.status.success());
    assert!(MockEnv::stdout_str(&info_en).contains("How to use:"));
    assert_eq!(
        fs::read_to_string(env.app_cfg.join("lang.cfg")).unwrap(),
        "fa"
    );
}

#[cfg(unix)]
#[test]
fn e2e_contact_open_uses_xdg_open_mock() {
    let env = MockEnv::new("contact_open");
    let log = env.install_mock_xdg_open(0);

    let out = env.run(&["contact", "--open"]);
    assert!(out.status.success());
    let stdout = MockEnv::stdout_str(&out);
    assert!(stdout.contains("https://github.com/Alvandcode"));
    assert_eq!(
        fs::read_to_string(log).unwrap().trim(),
        "https://github.com/Alvandcode"
    );

    // Failing xdg-open returns exit code 1
    let _ = env.install_mock_xdg_open(1);
    let fail = env.run(&["contact", "--open"]);
    assert_eq!(fail.status.code(), Some(1));
    assert!(MockEnv::stderr_str(&fail).contains("xdg-open exited"));
}

#[cfg(unix)]
#[test]
fn e2e_symlink_target_is_unlinked_without_deleting_external_dir() {
    let env = MockEnv::new("symlink");
    let external = env.root.join("external_keep");
    fs::create_dir_all(&external).unwrap();
    let sentinel = external.join("important.txt");
    fs::write(&sentinel, "do not delete").unwrap();

    // Symlink at Windscribe2 pointing to external directory
    symlink(&external, env.ws_cfg.join("Windscribe2")).unwrap();
    // Broken symlink at NetControlPort
    symlink(
        env.root.join("missing_target"),
        env.ws_cfg.join("NetControlPort"),
    )
    .unwrap();

    let st = env.run(&["status"]);
    assert!(st.status.success());
    let st_out = MockEnv::stdout_str(&st);
    assert!(st_out.contains("NetControlPort: present"));
    assert!(st_out.contains("Windscribe2: present"));

    let res = env.run(&["clean", "all"]);
    assert!(res.status.success());
    assert!(fs::symlink_metadata(env.ws_cfg.join("Windscribe2")).is_err());
    assert!(fs::symlink_metadata(env.ws_cfg.join("NetControlPort")).is_err());
    // External directory and its file MUST survive!
    assert!(sentinel.exists());
}

#[test]
fn e2e_cli_validation_errors_exit_2() {
    let env = MockEnv::new("errors");

    for args in [
        &["unknown-cmd"][..],
        &["clean", "bad-target"][..],
        &["--lang", "fr"][..],
        &["--lang"][..],
        &["lang", "jp"][..],
    ] {
        let out = env.run(args);
        assert_eq!(out.status.code(), Some(2), "args={args:?}");
        assert!(MockEnv::stderr_str(&out).contains("error:"));
    }
}

#[cfg(unix)]
#[test]
fn e2e_permission_error_returns_exit_1() {
    // Skip only if running as root (uid 0 ignores chmod 0555).
    if std::env::var("USER").as_deref() == Ok("root") {
        return;
    }
    let env = MockEnv::new("perm_err");
    let ncp = env.ws_cfg.join("NetControlPort.conf");
    fs::write(&ncp, "locked").unwrap();
    fs::set_permissions(&env.ws_cfg, fs::Permissions::from_mode(0o555)).unwrap();

    let out = env.run(&["clean", "net-control-port"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(MockEnv::stderr_str(&out).contains("Error running NetControlPort"));
}
