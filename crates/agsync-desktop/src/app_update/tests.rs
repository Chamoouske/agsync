use std::io::{Read, Write};
use std::net::TcpListener;

use tauri::App;
use tauri::test::MockRuntime;
use tauri_plugin_updater::UpdaterExt;

use super::*;

const PUBKEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDVCNDI4NTJENUQwNjM4MzQKUldRME9BWmRMWVZDV3dEU1lVNmxaUk1tVUFVUytjUkUrUmRZSVhkUmJEWVYxOE0vWFcyUmtlc1kK";
const PAYLOAD: &[u8] = b"o app novo";
const SIGNATURE: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVRME9BWmRMWVZDVzhKRUIrRExUb0NhSTM2VFliWVJrSzM4OEFpSThqb0JYZ05nQUw1VUc2ZGE4cnVBMDlSOHFEQ1BlNStZbWNEZitpckFGRW1jUjlnOVNKRmoxUDhKYmc0PQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk2NjYyMTAzCWZpbGU6cGF5bG9hZAp1N2YrOExNZVNKMDFhRlhlOThUeHhBcG40UVNNMFJ6aVBXL0pWT2dobzBFcCtOQmRtZTRPRWMyMjk0Y3poTTA4K3g4M1Nmckc3VkZOL0JrRWF6UFVEQT09Cg==";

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
    let entry = serde_json::json!({ "signature": SIGNATURE, "url": format!("{base}/app") });
    serde_json::json!({
        "version": version,
        "platforms": {
            "windows-x86_64": entry,
            "linux-x86_64": entry,
            "darwin-x86_64": entry,
            "darwin-aarch64": entry,
        }
    })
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
    let entry = serde_json::json!({ "signature": "bm90IGEgc2lnbmF0dXJl", "url": format!("{files}/app") });
    let body = serde_json::json!({
        "version": "999.0.0",
        "platforms": {
            "windows-x86_64": entry,
            "linux-x86_64": entry,
            "darwin-x86_64": entry,
            "darwin-aarch64": entry,
        }
    })
    .to_string()
    .into_bytes();
    let base = serve(vec![("/latest.json", body)]);
    let (got, _) = fetch(&format!("{base}/latest.json"));
    let error = format!("{:#}", got.err().expect("a bogus signature must fail"));
    assert!(error.contains("Nada foi trocado"), "{error}");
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
fn a_refused_app_reports_no_installing_step() {
    let files = serve(vec![("/app", b"o app trocado no caminho".to_vec())]);
    let base = serve(vec![("/latest.json", latest(&files, "999.0.0"))]);
    let (got, steps) = fetch(&format!("{base}/latest.json"));
    assert!(got.is_err());
    assert!(!steps.contains(&UpdateStep::Installing));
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
