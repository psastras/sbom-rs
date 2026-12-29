use std::fs;
use std::process::Command;

#[test]
fn spdx_succeeds_for_workspace_member() {
  let tmp = std::env::temp_dir()
    .join(format!("cargo_sbom_ws_member_test_{}", std::process::id()));
  let _ = fs::remove_dir_all(&tmp);
  let member_dir = tmp.join("member");
  fs::create_dir_all(member_dir.join("src")).unwrap();

  fs::write(
    tmp.join("Cargo.toml"),
    "[workspace]\nmembers = [\"member\"]\nresolver = \"2\"\n",
  )
  .unwrap();
  fs::write(
    member_dir.join("Cargo.toml"),
    "[package]\nname = \"member\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
  )
  .unwrap();
  fs::write(member_dir.join("src/main.rs"), "fn main() {}\n").unwrap();

  let lock_status = Command::new("cargo")
    .arg("generate-lockfile")
    .current_dir(&tmp)
    .status()
    .unwrap();
  assert!(lock_status.success(), "cargo generate-lockfile failed");
  assert!(tmp.join("Cargo.lock").exists());
  assert!(!member_dir.join("Cargo.lock").exists());

  let output = Command::new(env!("CARGO_BIN_EXE_cargo-sbom"))
    .args(["--output-format", "spdx_json_2_3", "--project-directory"])
    .arg(&member_dir)
    .output()
    .unwrap();

  let _ = fs::remove_dir_all(&tmp);

  assert!(
    output.status.success(),
    "expected cargo-sbom to succeed for workspace member, got status {:?}\nstderr: {}",
    output.status,
    String::from_utf8_lossy(&output.stderr)
  );

  let doc: serde_json::Value =
    serde_json::from_slice(&output.stdout).expect("valid SPDX JSON");
  assert_eq!(doc["spdxVersion"], "SPDX-2.3");
  let files = doc["files"].as_array().expect("files array");
  assert!(!files.is_empty());
  assert_eq!(files[0]["fileName"], "./Cargo.lock");
}
