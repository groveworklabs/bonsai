use std::process::Command;

/// The pin, the workspace, the plugin's manifest and the built binary name one version.
#[test]
fn every_version_is_the_same() {
    let version = env!("CARGO_PKG_VERSION");

    let pin = include_str!("../../plugin/engine-pin");
    assert_eq!(pin.lines().next(), Some(version), "plugin/engine-pin");

    let manifest = include_str!("../../plugin/.claude-plugin/plugin.json");
    assert!(
        manifest.contains(&format!("\n  \"version\": \"{version}\",\n")),
        "plugin.json does not hold version {version}"
    );

    let output = Command::new(env!("CARGO_BIN_EXE_bonsai"))
        .arg("health")
        .output()
        .expect("the built binary runs");
    let health = String::from_utf8(output.stdout).unwrap();
    assert_eq!(health.split(' ').nth(1), Some(version), "bonsai health");
}

/// The guard gives git less time than this, which `GIT_TIME` in `guard.rs` holds it to.
#[test]
fn the_launcher_waits_two_seconds() {
    let launcher = include_str!("../../plugin/launcher");
    assert_eq!(launcher.matches("sleep ").count(), 1);
    assert!(launcher.contains("\n        sleep 2\n        kill -9 \"$pid\"\n"));
}
