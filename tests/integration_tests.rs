//! Integration tests for tints-cli

use assert_cmd::Command;
use predicates::prelude::*;

fn tints() -> Command {
    Command::cargo_bin("tints-cli").unwrap()
}

#[test]
fn test_basic_invocation() {
    tints()
        .arg("1E70F6")
        .assert()
        .success()
        .stdout(predicate::str::contains("500"));
}

#[test]
fn test_with_hash_prefix() {
    tints()
        .arg("#1E70F6")
        .assert()
        .success()
        .stdout(predicate::str::contains("500"));
}

#[test]
fn test_lowercase_hex() {
    tints()
        .arg("1e70f6")
        .assert()
        .success()
        .stdout(predicate::str::contains("1E70F6"));
}

#[test]
fn test_3digit_hex() {
    tints()
        .arg("FFF")
        .assert()
        .success()
        .stdout(predicate::str::contains("FFFFFF"));
}

#[test]
fn test_invalid_hex() {
    tints()
        .arg("GGGGGG")
        .assert()
        .failure()
        .stderr(predicate::str::contains("Invalid hex"));
}

#[test]
fn test_invalid_stop() {
    tints()
        .args(["1E70F6", "-s", "999"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("Invalid stop"));
}

#[test]
fn test_json_output() {
    tints()
        .args(["1E70F6", "-o", "json"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"stop\": 50"))
        .stdout(predicate::str::contains("\"stop\": 500"))
        .stdout(predicate::str::contains("\"stop\": 950"));
}

#[test]
fn test_css_output() {
    tints()
        .args(["1E70F6", "-o", "css", "-n", "blue"])
        .assert()
        .success()
        .stdout(predicate::str::contains("--blue-500"))
        .stdout(predicate::str::contains(":root"));
}

#[test]
fn test_linear_mode() {
    tints()
        .args(["1E70F6", "-m", "linear"])
        .assert()
        .success()
        .stdout(predicate::str::contains("linear"));
}

#[test]
fn test_perceived_mode() {
    tints()
        .args(["1E70F6", "-m", "perceived"])
        .assert()
        .success()
        .stdout(predicate::str::contains("perceived"));
}

#[test]
fn test_hsl_format() {
    tints()
        .args(["1E70F6", "-f", "hsl"])
        .assert()
        .success()
        .stdout(predicate::str::contains("hsl("));
}

#[test]
fn test_oklch_format() {
    tints()
        .args(["1E70F6", "-f", "oklch"])
        .assert()
        .success()
        .stdout(predicate::str::contains("oklch("));
}

#[test]
fn test_custom_stop() {
    tints()
        .args(["3B82F6", "-s", "400"])
        .assert()
        .success()
        .stdout(predicate::str::contains("stop 400"));
}

#[test]
fn test_grayscale_color() {
    tints()
        .arg("808080")
        .assert()
        .success()
        .stdout(predicate::str::contains("500"));
}

#[test]
fn test_white() {
    tints()
        .arg("FFFFFF")
        .assert()
        .success();
}

#[test]
fn test_black() {
    tints()
        .arg("000000")
        .assert()
        .success();
}

#[test]
fn test_help() {
    tints()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("Generate Tailwind-style color palettes"));
}

#[test]
fn test_version() {
    tints()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains("tints"));
}
