use std::process::Command;

#[test]
fn doctor_rejects_unexpected_arguments_before_selection() {
    let output = Command::new(env!("CARGO_BIN_EXE_neo"))
        .args(["sdk", "doctor", "extra"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Usage: neo sdk doctor"));
}

#[test]
fn doctor_reports_broken_explicit_selection_without_falling_back() {
    let output = Command::new(env!("CARGO_BIN_EXE_neo"))
        .env("NeoClrBundleRoot", "environment-sdk")
        .args(["--sdk", "missing-explicit-sdk", "sdk", "doctor"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains("missing-explicit-sdk"));
    assert!(message.contains("neo --sdk <directory> sdk doctor"));
}
