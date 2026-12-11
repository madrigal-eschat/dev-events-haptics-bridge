use std::process::Command;

#[test]
fn startup_rejects_an_invalid_selector_inside_a_device_group() {
    let path =
        std::env::temp_dir().join(format!("haptics-invalid-group-{}.yaml", std::process::id()));
    std::fs::write(
        &path,
        r#"
broker:
  host: localhost
topics: []
rules:
  - filter: {}
    gesture:
      name: pulse_short
    devices:
      - all: [buttplug/any, buttplug/all/hardware/no]
"#,
    )
    .unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_haptics"))
        .arg(&path)
        .output();
    std::fs::remove_file(path).unwrap();
    let output = output.unwrap();

    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("invalid actuator position in device selector 'all/hardware/no'")
    );
}

const INVALID_GROUP_CONFIG: &str = r#"
broker:
  host: localhost
topics: []
rules:
  - filter: {}
    gesture:
      name: pulse_short
    devices:
      - all: [buttplug/any, buttplug/all/hardware/no]
"#;

/// A fresh, empty directory under the system temp dir, used as a fake HOME
/// or XDG_CONFIG_HOME so tests never touch the real home directory.
fn scratch_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("haptics-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn haptics_without_args(home: &std::path::Path) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_haptics"));
    cmd.env("HOME", home).env_remove("XDG_CONFIG_HOME");
    cmd
}

#[test]
fn startup_without_args_reports_missing_default_config_path() {
    let home = scratch_dir("missing-default");

    let output = haptics_without_args(&home).output();
    std::fs::remove_dir_all(&home).unwrap();
    let output = output.unwrap();

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    let expected = home.join(".config/dev-events/haptics-bridge.yaml");
    assert!(
        stderr.contains(&expected.display().to_string()),
        "stderr did not name {}: {stderr}",
        expected.display()
    );
}

#[test]
fn startup_without_args_reads_default_config_under_home() {
    let home = scratch_dir("home-default");
    let dir = home.join(".config/dev-events");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("haptics-bridge.yaml"), INVALID_GROUP_CONFIG).unwrap();

    let output = haptics_without_args(&home).output();
    std::fs::remove_dir_all(&home).unwrap();
    let output = output.unwrap();

    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("invalid actuator position in device selector 'all/hardware/no'")
    );
}

#[test]
fn startup_without_args_reads_default_config_under_xdg_config_home() {
    let home = scratch_dir("xdg-home");
    let xdg = scratch_dir("xdg-config");
    let dir = xdg.join("dev-events");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("haptics-bridge.yaml"), INVALID_GROUP_CONFIG).unwrap();

    let output = haptics_without_args(&home)
        .env("XDG_CONFIG_HOME", &xdg)
        .output();
    std::fs::remove_dir_all(&home).unwrap();
    std::fs::remove_dir_all(&xdg).unwrap();
    let output = output.unwrap();

    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("invalid actuator position in device selector 'all/hardware/no'")
    );
}

#[test]
fn startup_with_missing_explicit_config_names_the_path() {
    let dir = scratch_dir("missing-explicit");
    let path = dir.join("absent.yaml");

    let output = haptics_without_args(&dir).arg(&path).output();
    std::fs::remove_dir_all(&dir).unwrap();
    let output = output.unwrap();

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    let expected = format!("failed to read {}", path.display());
    assert!(
        stderr.contains(&expected),
        "stderr lacked {expected:?}: {stderr}"
    );
    assert!(
        !stderr.contains("no config file given"),
        "explicit path reported as default: {stderr}"
    );
}

#[test]
fn startup_logs_rule_count_and_config_path() {
    let dir = scratch_dir("log-rules");
    let path = dir.join("config.yaml");
    std::fs::write(&path, INVALID_GROUP_CONFIG).unwrap();

    let output = haptics_without_args(&dir)
        .arg(&path)
        .env("RUST_LOG", "info")
        .output();
    std::fs::remove_dir_all(&dir).unwrap();
    let output = output.unwrap();

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    let expected = format!("loaded 1 rule(s) from {}", path.display());
    assert!(
        stderr.contains(&expected),
        "stderr lacked {expected:?}: {stderr}"
    );
}
