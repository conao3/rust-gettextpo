use std::{env, path::PathBuf};

fn native_directory(name: &str) -> Option<String> {
    println!("cargo:rerun-if-env-changed={name}");
    let path = PathBuf::from(env::var_os(name)?);
    assert!(!path.as_os_str().is_empty(), "{name} must not be empty");
    let directory = path
        .canonicalize()
        .unwrap_or_else(|error| panic!("{name} ({}) is unavailable: {error}", path.display()));
    assert!(
        directory.is_dir(),
        "{name} ({}) is not a directory",
        directory.display()
    );
    let directory = directory
        .into_os_string()
        .into_string()
        .unwrap_or_else(|_| panic!("{name} must resolve to a UTF-8 path"));
    assert!(
        !directory.contains(['\r', '\n']),
        "{name} must not resolve to a path containing line breaks"
    );
    Some(directory)
}

fn main() {
    println!("cargo:rerun-if-env-changed=LIBCLANG_PATH");
    let mut builder = bindgen::Builder::default()
        .header("wrapper.h")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()));

    if let Some(include_dir) = native_directory("GETTEXTPO_INCLUDE_DIR") {
        builder = builder.clang_arg("-I").clang_arg(include_dir);
    }

    if let Some(lib_dir) = native_directory("GETTEXTPO_LIB_DIR") {
        println!("cargo:rustc-link-search=native={lib_dir}");
    }

    let bindings = builder.generate().expect(
        "Unable to generate libgettextpo bindings. Install the gettext development headers and libclang, or set GETTEXTPO_INCLUDE_DIR and LIBCLANG_PATH",
    );
    let out_path = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo did not set OUT_DIR"));
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write libgettextpo bindings");

    println!("cargo:rustc-link-lib=gettextpo");
}
