//! `agsync doctor` on an agent config that holds a secret and that other users can read.
#![cfg(unix)]

mod common;

use std::os::unix::fs::PermissionsExt;

use common::Env;

const SECRET: &str = "s3cr3t-\"quoted\"-value";

#[test]
fn doctor_warns_about_a_readable_config_with_a_secret() {
    let mut env = Env::new();
    // Only a fake `agy` in PATH, besides the system folders: no real agent is detected.
    let bin = env.root.path().join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let agy = bin.join("agy");
    std::fs::write(&agy, "#!/bin/sh\n").unwrap();
    std::fs::set_permissions(&agy, std::fs::Permissions::from_mode(0o755)).unwrap();
    env.path = Some(format!("{}:/usr/bin:/bin", bin.display()).into());
    std::fs::write(env.config.join("secrets.env"), format!("TOKEN={SECRET}\n")).unwrap();
    env.forbidden.push("s3cr3t".to_string());

    let file = env
        .home
        .join(".gemini")
        .join("config")
        .join("mcp_config.json");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let with_secret = serde_json::json!({"mcpServers": {"x": {"env": {"T": SECRET}}}});
    let without = r#"{"mcpServers": {}}"#.to_string();
    let chmod = format!("chmod 600 '{}'", file.display());
    let mode = |bits| std::fs::set_permissions(&file, std::fs::Permissions::from_mode(bits));

    for (text, bits, warns) in [
        (with_secret.to_string(), 0o644, true),
        (with_secret.to_string(), 0o640, true),
        (with_secret.to_string(), 0o600, false),
        (without, 0o644, false),
    ] {
        std::fs::write(&file, &text).unwrap();
        mode(bits).unwrap();
        let (_, out) = env.agsync(&["doctor"]);
        assert_eq!(out.contains(&chmod), warns, "mode {bits:o}:\n{out}");
        // Doctor only warns.
        let kept = std::fs::metadata(&file).unwrap().permissions().mode();
        assert_eq!(kept & 0o777, bits);
    }
}
