use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    let icon_path = PathBuf::from("../../docs/assets/ark.ico");
    println!("cargo:rerun-if-changed={}", icon_path.display());

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" {
        return;
    }

    let Ok(manifest_dir) = env::var("CARGO_MANIFEST_DIR") else {
        return;
    };
    let Ok(out_dir) = env::var("OUT_DIR") else {
        return;
    };

    let abs_icon = Path::new(&manifest_dir).join(&icon_path);
    let Ok(canon_icon) = fs::canonicalize(&abs_icon) else {
        println!(
            "cargo:warning=No se encontró el ícono Windows en `{}`",
            abs_icon.display()
        );
        return;
    };

    let escaped_icon = canon_icon
        .to_string_lossy()
        .trim_start_matches(r"\\?\")
        .replace('\\', "\\\\");

    let rc_path = Path::new(&out_dir).join("ark_icon.rc");
    let res_path = Path::new(&out_dir).join("ark_icon.res");
    let rc_content = format!("1 ICON \"{escaped_icon}\"\n");

    if fs::write(&rc_path, rc_content).is_err() {
        println!(
            "cargo:warning=No se pudo escribir el archivo de recursos `{}`",
            rc_path.display()
        );
        return;
    }

    let Some(rc_bin) = find_rc_exe() else {
        println!(
            "cargo:warning=No se encontró `rc.exe`; el ejecutable Windows se compilará sin ícono embebido"
        );
        return;
    };

    let status = Command::new(rc_bin)
        .args(["/nologo", "/fo"])
        .arg(&res_path)
        .arg(&rc_path)
        .status();

    match status {
        Ok(s) if s.success() => {
            println!("cargo:rustc-link-arg-bins={}", res_path.display());
        }
        Ok(s) => {
            println!("cargo:warning=rc.exe finalizó con código {s}; se omite el ícono embebido");
        }
        Err(err) => {
            println!("cargo:warning=No se pudo ejecutar rc.exe: {err}");
        }
    }
}

fn find_rc_exe() -> Option<PathBuf> {
    if let Ok(status) = Command::new("rc.exe").arg("/?").output()
        && (status.status.success() || !status.stdout.is_empty() || !status.stderr.is_empty())
    {
        return Some(PathBuf::from("rc.exe"));
    }

    let sdk_bin = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let entries = fs::read_dir(sdk_bin).ok()?;
    let mut candidates: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|e| e.path().join("x64").join("rc.exe"))
        .filter(|p| p.is_file())
        .collect();
    candidates.sort();
    candidates.pop()
}
