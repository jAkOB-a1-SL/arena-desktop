fn main() {
    println!("cargo:rerun-if-env-changed=RELEASE_REPOSITORY");
    tauri_build::build()
}
