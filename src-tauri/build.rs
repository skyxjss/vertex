fn main() {
    // Neue Icons (z. B. nach `tauri icon`) sollen im Programm landen, auch ohne Codeänderung.
    println!("cargo:rerun-if-changed=icons");
    tauri_build::build()
}
