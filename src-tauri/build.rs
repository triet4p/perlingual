fn main() {
    tauri_build::build();
    copy_llama_dlls();
    copy_runtime_dlls();
}

/// ONNX Runtime is loaded dynamically (see the `load-dynamic` feature in
/// `Cargo.toml`): the `ort` crate's prebuilt static library needs a newer
/// MSVC STL than this project's toolchain provides, so the official
/// runtime DLLs from the repo's `runtime/` folder are placed beside the
/// built executable (and the test binaries) where the loader finds them.
/// Best effort, like the llama copy above: packaging decides how they
/// ship; this only serves dev runs and `cargo test`.
fn copy_runtime_dlls() {
    let Ok(manifest_dir) = std::env::var("CARGO_MANIFEST_DIR") else {
        return;
    };
    let manifest_path = std::path::PathBuf::from(&manifest_dir);
    let runtime_dir = manifest_path.join("..").join("runtime");
    println!("cargo:rerun-if-changed={}", runtime_dir.display());
    let Ok(entries) = std::fs::read_dir(&runtime_dir) else {
        return;
    };
    let profile = std::env::var("PROFILE").unwrap_or_else(|_| "debug".to_string());
    let target_dir = std::env::var("CARGO_TARGET_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| manifest_path.join("target"));
    let profile_dir = target_dir.join(&profile);

    let mut dest_dirs = vec![profile_dir.clone(), profile_dir.join("deps")];
    if let Ok(out_dir) = std::env::var("OUT_DIR") {
        dest_dirs.push(std::path::PathBuf::from(out_dir));
    }

    for entry in entries.flatten() {
        let path = entry.path();
        let is_dll = path
            .extension()
            .is_some_and(|ext| ext.to_string_lossy() == "dll");
        if !is_dll {
            continue;
        }
        let Some(file_name) = path.file_name() else {
            continue;
        };
        for dest_dir in &dest_dirs {
            let _ = std::fs::copy(&path, dest_dir.join(file_name));
        }
    }
}

/// llama.cpp is linked dynamically (see the `dynamic-link` feature): its
/// ggml copy would otherwise duplicate the ggml copy whisper.cpp bundles
/// statically, which the MSVC linker refuses. The shared libraries land in
/// the llama sys crate's build output, so copy them next to the built
/// executable (and the test binaries) where the Windows loader finds them.
/// Best effort: packaging decides how they ship; this only serves dev runs.
fn copy_llama_dlls() {
    let Ok(manifest_dir) = std::env::var("CARGO_MANIFEST_DIR") else {
        return;
    };
    let profile = std::env::var("PROFILE").unwrap_or_else(|_| "debug".to_string());
    let target_dir = std::env::var("CARGO_TARGET_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from(&manifest_dir).join("target"));
    let profile_dir = target_dir.join(&profile);
    let build_root = profile_dir.join("build");
    let Ok(entries) = std::fs::read_dir(&build_root) else {
        return;
    };

    // The sys crate's build output lives under build/llama-cpp-sys-2/<hash>/out
    // (newer cargo) or build/llama-cpp-sys-2-<hash>/out (older cargo); accept
    // both shapes and every hash, newest content simply overwrites.
    let mut out_dirs: Vec<std::path::PathBuf> = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.starts_with("llama-cpp-sys-2") {
            continue;
        }
        let base = entry.path();
        if base.join("out").is_dir() {
            out_dirs.push(base.join("out"));
        }
        if let Ok(subs) = std::fs::read_dir(&base) {
            for sub in subs.flatten() {
                let out = sub.path().join("out");
                if out.is_dir() {
                    out_dirs.push(out);
                }
            }
        }
    }

    // Beside the executable, beside test binaries, and in this crate's own
    // OUT_DIR (where the lib test harness executable is placed).
    let mut dest_dirs = vec![profile_dir.clone(), profile_dir.join("deps")];
    if let Ok(out_dir) = std::env::var("OUT_DIR") {
        dest_dirs.push(std::path::PathBuf::from(out_dir));
    }

    let mut copied = 0usize;
    for out_dir in &out_dirs {
        println!("cargo:rerun-if-changed={}", out_dir.display());
        for sub in ["bin", "lib"] {
            let Ok(files) = std::fs::read_dir(out_dir.join(sub)) else {
                continue;
            };
            for file in files.flatten() {
                let path = file.path();
                let is_dll = path
                    .extension()
                    .is_some_and(|ext| ext.to_string_lossy() == "dll");
                if !is_dll {
                    continue;
                }
                let Some(file_name) = path.file_name() else {
                    continue;
                };
                for dest_dir in &dest_dirs {
                    if std::fs::copy(&path, dest_dir.join(file_name)).is_ok() {
                        copied += 1;
                    }
                }
            }
        }
    }
    if copied == 0 {
        eprintln!(
            "warning: no llama shared libraries found under {} to place beside the executable",
            build_root.display()
        );
    }
}
