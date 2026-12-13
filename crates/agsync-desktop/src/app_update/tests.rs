use std::io::{Read, Write};
use std::net::TcpListener;

use tauri::App;
use tauri::test::MockRuntime;
use tauri_plugin_updater::UpdaterExt;

use super::*;

const PUBKEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDVCNDI4NTJENUQwNjM4MzQKUldRME9BWmRMWVZDV3dEU1lVNmxaUk1tVUFVUytjUkUrUmRZSVhkUmJEWVYxOE0vWFcyUmtlc1kK";
const PAYLOAD: &[u8] = b"o app novo";
const SIGNATURE: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVRME9BWmRMWVZDVzNIVkVrSU5GaVFsOUhCVlJCYkkxV0xHakxGRjBQelBwOHhzUjFYZ2tUWVJDNDdqa3JNN2MxL0FqdVh3K1ZPVklwMU5UTjcvTmIrMVdpVUxHUTBFMFEwPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk2NjYzNTk5CWZpbGU6cGF5bG9hZAl2ZXJzaW9uOjk5OS4wLjAKeEE2QlRWOVdXc1V5NktXNFJqY29QemZPMHdtcms5QkFWOFJlLzR4ZE1xT05KQzRRRXpQblMxZzJUS0ZTR0wyeHp1ZE1GaDNMUDdZcU5qSDYwK3NWQWc9PQo=";
const SIGNED_998: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVRME9BWmRMWVZDVytRTitONzkxZllPZ0p6SldKVW5NTGxsc2lGSG5DRndmMllwVHFkU1FLYXUxTnh2Tk1wbndZTFZVRVBTb0Rza2RWNk15R3FzWVZZN2NvWWZNbW1UZHdjPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk2NjYzNTk5CWZpbGU6cGF5bG9hZAl2ZXJzaW9uOjk5OC4wLjAKOXEwSXNTNkxRS0wzeHlNcnIyRnZ5OEt2cWhEUEl4SjhqM29veUU3bnQxaHd6RUNudVNreHE0M0ZnOTU0ZERmWDl2akVnRHJtdHl0dm5sdUs5eFlTRGc9PQo=";
const UNVERSIONED: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVRME9BWmRMWVZDVzhKRUIrRExUb0NhSTM2VFliWVJrSzM4OEFpSThqb0JYZ05nQUw1VUc2ZGE4cnVBMDlSOHFEQ1BlNStZbWNEZitpckFGRW1jUjlnOVNKRmoxUDhKYmc0PQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk2NjYyMTAzCWZpbGU6cGF5bG9hZAp1N2YrOExNZVNKMDFhRlhlOThUeHhBcG40UVNNMFJ6aVBXL0pWT2dobzBFcCtOQmRtZTRPRWMyMjk0Y3poTTA4K3g4M1Nmckc3VkZOL0JrRWF6UFVEQT09Cg==";

/// Serves each `(path, body)` with 200 and anything else with 404, until the test ends.
fn serve(routes: Vec<(&'static str, Vec<u8>)>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut request = [0u8; 4096];
            let read = stream.read(&mut request).unwrap_or(0);
            let text = String::from_utf8_lossy(&request[..read]);
            let path = text.split_whitespace().nth(1).unwrap_or("");
            let found = routes.iter().find(|(p, _)| *p == path);
            let (status, body) = match found {
                Some((_, body)) => ("200 OK", body.as_slice()),
                None => ("404 Not Found", b"Not Found".as_slice()),
            };
            let head = format!(
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(body);
        }
    });
    base
}

fn latest(base: &str, version: &str) -> Vec<u8> {
    signed(base, version, SIGNATURE)
}

/// A `latest.json` for every target the tests may run on, with `signature` for the app.
fn signed(base: &str, version: &str, signature: &str) -> Vec<u8> {
    let entry = serde_json::json!({ "signature": signature, "url": format!("{base}/app") });
    let platforms: serde_json::Map<String, serde_json::Value> = ["windows", "linux", "darwin"]
        .iter()
        .flat_map(|os| ["x86_64", "aarch64"].map(|arch| format!("{os}-{arch}")))
        .map(|target| (target, entry.clone()))
        .collect();
    serde_json::json!({ "version": version, "platforms": platforms })
        .to_string()
        .into_bytes()
}

/// An app on version 0.1.0 whose updater reads `endpoint` and trusts the test key.
fn app(endpoint: &str) -> App<MockRuntime> {
    let mut context = tauri::test::mock_context(tauri::test::noop_assets());
    context.config_mut().version = Some("0.1.0".into());
    context.config_mut().plugins.0.insert(
        "updater".into(),
        serde_json::json!({
            "pubkey": PUBKEY,
            "endpoints": [endpoint],
            "dangerousInsecureTransportProtocol": true,
            "requireSignedVersion": true,
        }),
    );
    tauri::test::mock_builder()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .build(context)
        .unwrap()
}

fn fetch(endpoint: &str) -> (anyhow::Result<Downloaded>, Vec<UpdateStep>) {
    let app = app(endpoint);
    let updater = app.updater().unwrap();
    let steps = std::sync::Mutex::new(Vec::new());
    let got =
        tauri::async_runtime::block_on(download(&updater, |step| steps.lock().unwrap().push(step)));
    (got, steps.into_inner().unwrap())
}

#[test]
fn a_signed_newer_app_is_downloaded_with_its_progress() {
    let files = serve(vec![("/app", PAYLOAD.to_vec())]);
    let base = serve(vec![("/latest.json", latest(&files, "999.0.0"))]);
    let (got, steps) = fetch(&format!("{base}/latest.json"));
    let downloaded = got.unwrap();
    assert_eq!(downloaded.version, "999.0.0");
    assert_eq!(downloaded.bytes, PAYLOAD);
    let last = steps.last().unwrap();
    assert_eq!(
        *last,
        UpdateStep::Downloading {
            downloaded: PAYLOAD.len() as u64,
            total: Some(PAYLOAD.len() as u64),
        }
    );
}

#[test]
fn an_app_that_does_not_match_its_signature_is_refused() {
    let files = serve(vec![("/app", b"o app trocado no caminho".to_vec())]);
    let base = serve(vec![("/latest.json", latest(&files, "999.0.0"))]);
    let (got, _) = fetch(&format!("{base}/latest.json"));
    let error = format!("{:#}", got.err().expect("a bad signature must fail"));
    assert!(error.contains("assinatura"), "{error}");
    assert!(error.contains("Nada foi trocado"), "{error}");
}

#[test]
fn a_release_without_latest_json_says_so() {
    let base = serve(vec![]);
    let (got, steps) = fetch(&format!("{base}/latest.json"));
    let error = format!("{:#}", got.err().expect("no latest.json must fail"));
    assert!(error.contains("latest.json"), "{error}");
    assert!(error.contains("Nada foi trocado"), "{error}");
    assert!(steps.is_empty());
}

#[test]
fn a_latest_json_with_no_newer_version_says_so() {
    let files = serve(vec![("/app", PAYLOAD.to_vec())]);
    let base = serve(vec![("/latest.json", latest(&files, "0.1.0"))]);
    let (got, steps) = fetch(&format!("{base}/latest.json"));
    let error = format!("{:#}", got.err().expect("no newer version must fail"));
    assert!(error.contains("mais nova"), "{error}");
    assert!(steps.is_empty());
}

#[test]
fn a_missing_app_file_fails_the_download_and_says_nothing_was_replaced() {
    let files = serve(vec![]);
    let base = serve(vec![("/latest.json", latest(&files, "999.0.0"))]);
    let (got, _) = fetch(&format!("{base}/latest.json"));
    let error = format!("{:#}", got.err().expect("a missing app file must fail"));
    assert!(error.contains("download"), "{error}");
    assert!(error.contains("Nada foi trocado"), "{error}");
}

#[test]
fn a_latest_json_that_is_not_json_is_refused_without_downloading() {
    let base = serve(vec![("/latest.json", b"<html>nope</html>".to_vec())]);
    let (got, steps) = fetch(&format!("{base}/latest.json"));
    let error = format!("{:#}", got.err().expect("garbage must fail"));
    assert!(error.contains("latest.json"), "{error}");
    assert!(error.contains("Nada foi trocado"), "{error}");
    assert!(steps.is_empty());
}

#[test]
fn a_latest_json_without_this_platform_is_refused() {
    let body = serde_json::json!({ "version": "999.0.0", "platforms": {} })
        .to_string()
        .into_bytes();
    let base = serve(vec![("/latest.json", body)]);
    let (got, steps) = fetch(&format!("{base}/latest.json"));
    let error = format!("{:#}", got.err().expect("no platform must fail"));
    assert!(error.contains("Nada foi trocado"), "{error}");
    assert!(steps.is_empty());
}

#[test]
fn a_signature_that_is_not_a_signature_is_refused() {
    let files = serve(vec![("/app", PAYLOAD.to_vec())]);
    let base = serve(vec![(
        "/latest.json",
        signed(&files, "999.0.0", "bm90IGEgc2lnbmF0dXJl"),
    )]);
    let (got, _) = fetch(&format!("{base}/latest.json"));
    let error = format!("{:#}", got.err().expect("a bogus signature must fail"));
    assert!(error.contains("assinatura"), "{error}");
    assert!(error.contains("Nada foi trocado"), "{error}");
}

#[test]
fn an_older_release_announced_as_newer_is_refused_by_its_signed_version() {
    let files = serve(vec![("/app", PAYLOAD.to_vec())]);
    let base = serve(vec![(
        "/latest.json",
        signed(&files, "999.0.0", SIGNED_998),
    )]);
    let (got, _) = fetch(&format!("{base}/latest.json"));
    let error = format!("{:#}", got.err().expect("a version mismatch must fail"));
    assert!(error.contains("assinatura"), "{error}");
    assert!(error.contains("Nada foi trocado"), "{error}");
}

#[test]
fn a_signature_without_its_version_is_refused() {
    let files = serve(vec![("/app", PAYLOAD.to_vec())]);
    let base = serve(vec![(
        "/latest.json",
        signed(&files, "999.0.0", UNVERSIONED),
    )]);
    let (got, _) = fetch(&format!("{base}/latest.json"));
    let error = format!(
        "{:#}",
        got.err().expect("an unversioned signature must fail")
    );
    assert!(error.contains("assinatura"), "{error}");
}

#[test]
fn a_version_older_than_this_app_is_not_offered() {
    let files = serve(vec![("/app", PAYLOAD.to_vec())]);
    let base = serve(vec![("/latest.json", latest(&files, "0.0.9"))]);
    let (got, steps) = fetch(&format!("{base}/latest.json"));
    let error = format!("{:#}", got.err().expect("an older version must fail"));
    assert!(error.contains("mais nova"), "{error}");
    assert!(steps.is_empty());
}

#[test]
fn the_steps_serialize_as_the_window_reads_them() {
    let downloading = serde_json::to_value(UpdateStep::Downloading {
        downloaded: 10,
        total: None,
    })
    .unwrap();
    assert_eq!(
        downloading,
        serde_json::json!({ "kind": "downloading", "downloaded": 10, "total": null })
    );
    assert_eq!(
        serde_json::to_value(UpdateStep::Installing).unwrap(),
        serde_json::json!({ "kind": "installing" })
    );
}

fn ask_newer(endpoint: &str) -> anyhow::Result<Option<Version>> {
    let app = app(endpoint);
    let updater = app.updater().unwrap();
    tauri::async_runtime::block_on(newer(&updater))
}

#[test]
fn a_newer_version_in_latest_json_is_found() {
    let base = serve(vec![("/latest.json", latest("http://unused", "999.0.0"))]);
    let found = ask_newer(&format!("{base}/latest.json")).unwrap();
    assert_eq!(found, Some(Version(999, 0, 0)));
}

#[test]
fn the_same_or_an_older_version_is_no_news() {
    for version in ["0.1.0", "0.0.9"] {
        let base = serve(vec![("/latest.json", latest("http://unused", version))]);
        let found = ask_newer(&format!("{base}/latest.json")).unwrap();
        assert_eq!(found, None, "{version}");
    }
}

#[test]
fn a_release_without_latest_json_fails_the_ask() {
    let base = serve(vec![]);
    let error = format!(
        "{:#}",
        ask_newer(&format!("{base}/latest.json")).unwrap_err()
    );
    assert!(error.contains("latest.json"), "{error}");
}

#[test]
fn a_version_that_is_not_three_numbers_fails_the_ask_and_says_which() {
    let base = serve(vec![(
        "/latest.json",
        latest("http://unused", "999.0.0-rc1"),
    )]);
    let error = format!(
        "{:#}",
        ask_newer(&format!("{base}/latest.json")).unwrap_err()
    );
    assert!(error.contains("999.0.0-rc1"), "{error}");
}

#[test]
fn a_failed_ask_is_asked_again_sooner() {
    assert!(next_look(false) < next_look(true));
    assert_eq!(next_look(true), LOOK_EVERY);
}
