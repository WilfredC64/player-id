use std::fs;
use std::path::Path;
use std::env;

fn main() {
    #[cfg(target_os = "windows")]
    {
        let res = winres::WindowsResource::new();
        res.compile().unwrap();
    }

    println!("cargo:rerun-if-changed=./config/sidid.cfg");
    println!("cargo:rerun-if-changed=./config/tedid.cfg");
    println!("cargo:rerun-if-changed=./config/sidid.nfo");
    copy_config_to_build_folder();
}

fn copy_config_to_build_folder() {
    let out_dir = env::var("OUT_DIR").unwrap();
    let profile_dir = Path::new(&out_dir)
        .ancestors()
        .find(|path| path.ends_with("build"))
        .and_then(Path::parent)
        .unwrap_or_else(|| panic!("Cannot locate the profile directory from OUT_DIR: {out_dir}"));

    for name in ["sidid.cfg", "tedid.cfg", "sidid.nfo"] {
        let source = Path::new("config").join(name);
        let destination = profile_dir.join(name);
        fs::copy(&source, &destination).unwrap_or_else(|error| {
            panic!("Cannot copy {} to {}: {error}", source.display(), destination.display());
        });
    }
}
