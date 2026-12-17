fn main() {
    println!("cargo::rerun-if-changed=database/migrations");
    println!("cargo::rerun-if-changed=database/schema");

    #[cfg(feature = "desktop")]
    {
        println!("cargo::rerun-if-changed=tauri.conf.json");
        tauri_build::build();
    }
}
