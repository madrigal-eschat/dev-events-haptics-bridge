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
