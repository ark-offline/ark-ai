//! Parser CLI propio y liviano (sin `clap`) para los subcomandos de `usb-builder`.

use std::path::PathBuf;

use anyhow::{Context, Result, bail};

use crate::presets::UsbPreset;

pub const USAGE: &str = "\
Uso:
  usb-builder init   --list-presets
  usb-builder init   --preset <dev|survival|medical> --out <dir>
  usb-builder index  --biblioteca <dir> --db <knowledge.sqlite>
  usb-builder pack   --manifest <manifest.toml> --out <dest_dir>
  usb-builder verify --dir <usb_dir>";

/// Subcomando seleccionado por el operador.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliCommand {
    InitListPresets,
    Init { preset: UsbPreset, out: PathBuf },
    Index { biblioteca: PathBuf, db: PathBuf },
    Pack { manifest: PathBuf, out: PathBuf },
    Verify { dir: PathBuf },
}

/// Parsea los argumentos de línea de comandos (omitiendo `argv[0]`).
pub fn parse_cli_args<I, S>(args: I) -> Result<CliCommand>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut iter = args.into_iter();
    let Some(sub_raw) = iter.next() else {
        bail!("Se requiere un subcomando.\n{USAGE}");
    };

    match sub_raw.as_ref() {
        "init" => parse_init_args(iter),
        "index" => parse_index_args(iter),
        "pack" => parse_pack_args(iter),
        "verify" => parse_verify_args(iter),
        other => bail!("Subcomando desconocido `{other}`.\n{USAGE}"),
    }
}

fn parse_init_args<I, S>(mut iter: I) -> Result<CliCommand>
where
    I: Iterator<Item = S>,
    S: AsRef<str>,
{
    let mut list_presets = false;
    let mut preset_raw: Option<String> = None;
    let mut out: Option<PathBuf> = None;

    while let Some(raw) = iter.next() {
        let arg = raw.as_ref();
        if arg == "--list-presets" {
            list_presets = true;
        } else if arg == "--preset" {
            let val = iter
                .next()
                .context("Falta el nombre del perfil después de `--preset`")?;
            preset_raw = Some(val.as_ref().to_string());
        } else if let Some(val) = arg.strip_prefix("--preset=") {
            preset_raw = Some(val.to_string());
        } else if arg == "--out" {
            let val = iter.next().context("Falta la ruta después de `--out`")?;
            out = Some(PathBuf::from(val.as_ref()));
        } else if let Some(val) = arg.strip_prefix("--out=") {
            out = Some(PathBuf::from(val));
        } else {
            bail!("Opción no reconocida en `init`: `{arg}`.\n{USAGE}");
        }
    }

    if list_presets {
        if preset_raw.is_some() || out.is_some() {
            bail!("No combines `--list-presets` con `--preset` o `--out`.\n{USAGE}");
        }
        return Ok(CliCommand::InitListPresets);
    }

    let raw_name = preset_raw.with_context(|| {
        format!("Falta el argumento obligatorio `--preset <dev|survival|medical>`.\n{USAGE}")
    })?;
    let preset = UsbPreset::parse(&raw_name)?;
    let out =
        out.with_context(|| format!("Falta el argumento obligatorio `--out <dir>`.\n{USAGE}"))?;

    Ok(CliCommand::Init { preset, out })
}

fn parse_index_args<I, S>(mut iter: I) -> Result<CliCommand>
where
    I: Iterator<Item = S>,
    S: AsRef<str>,
{
    let mut biblioteca: Option<PathBuf> = None;
    let mut db: Option<PathBuf> = None;

    while let Some(raw) = iter.next() {
        let arg = raw.as_ref();
        if arg == "--biblioteca" {
            let val = iter
                .next()
                .context("Falta la ruta después de `--biblioteca`")?;
            biblioteca = Some(PathBuf::from(val.as_ref()));
        } else if let Some(val) = arg.strip_prefix("--biblioteca=") {
            biblioteca = Some(PathBuf::from(val));
        } else if arg == "--db" {
            let val = iter.next().context("Falta la ruta después de `--db`")?;
            db = Some(PathBuf::from(val.as_ref()));
        } else if let Some(val) = arg.strip_prefix("--db=") {
            db = Some(PathBuf::from(val));
        } else {
            bail!("Opción no reconocida en `index`: `{arg}`.\n{USAGE}");
        }
    }

    let biblioteca = biblioteca
        .with_context(|| format!("Falta el argumento obligatorio `--biblioteca`.\n{USAGE}"))?;
    let db = db.with_context(|| format!("Falta el argumento obligatorio `--db`.\n{USAGE}"))?;

    Ok(CliCommand::Index { biblioteca, db })
}

fn parse_pack_args<I, S>(mut iter: I) -> Result<CliCommand>
where
    I: Iterator<Item = S>,
    S: AsRef<str>,
{
    let mut manifest: Option<PathBuf> = None;
    let mut out: Option<PathBuf> = None;

    while let Some(raw) = iter.next() {
        let arg = raw.as_ref();
        if arg == "--manifest" {
            let val = iter
                .next()
                .context("Falta la ruta después de `--manifest`")?;
            manifest = Some(PathBuf::from(val.as_ref()));
        } else if let Some(val) = arg.strip_prefix("--manifest=") {
            manifest = Some(PathBuf::from(val));
        } else if arg == "--out" {
            let val = iter.next().context("Falta la ruta después de `--out`")?;
            out = Some(PathBuf::from(val.as_ref()));
        } else if let Some(val) = arg.strip_prefix("--out=") {
            out = Some(PathBuf::from(val));
        } else {
            bail!("Opción no reconocida en `pack`: `{arg}`.\n{USAGE}");
        }
    }

    let manifest = manifest
        .with_context(|| format!("Falta el argumento obligatorio `--manifest`.\n{USAGE}"))?;
    let out = out.with_context(|| format!("Falta el argumento obligatorio `--out`.\n{USAGE}"))?;

    Ok(CliCommand::Pack { manifest, out })
}

fn parse_verify_args<I, S>(mut iter: I) -> Result<CliCommand>
where
    I: Iterator<Item = S>,
    S: AsRef<str>,
{
    let mut dir: Option<PathBuf> = None;

    while let Some(raw) = iter.next() {
        let arg = raw.as_ref();
        if arg == "--dir" {
            let val = iter.next().context("Falta la ruta después de `--dir`")?;
            dir = Some(PathBuf::from(val.as_ref()));
        } else if let Some(val) = arg.strip_prefix("--dir=") {
            dir = Some(PathBuf::from(val));
        } else {
            bail!("Opción no reconocida en `verify`: `{arg}`.\n{USAGE}");
        }
    }

    let dir = dir.with_context(|| format!("Falta el argumento obligatorio `--dir`.\n{USAGE}"))?;
    Ok(CliCommand::Verify { dir })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_index_pack_and_verify_subcommands() {
        let cmd_idx = parse_cli_args([
            "index",
            "--biblioteca",
            "./biblioteca",
            "--db",
            "./rag/knowledge.sqlite",
        ])
        .unwrap();
        assert_eq!(
            cmd_idx,
            CliCommand::Index {
                biblioteca: PathBuf::from("./biblioteca"),
                db: PathBuf::from("./rag/knowledge.sqlite"),
            }
        );

        let cmd_pack =
            parse_cli_args(["pack", "--manifest=manifest.toml", "--out=dist/usb"]).unwrap();
        assert_eq!(
            cmd_pack,
            CliCommand::Pack {
                manifest: PathBuf::from("manifest.toml"),
                out: PathBuf::from("dist/usb"),
            }
        );

        let cmd_verify = parse_cli_args(["verify", "--dir", "/mnt/usb"]).unwrap();
        assert_eq!(
            cmd_verify,
            CliCommand::Verify {
                dir: PathBuf::from("/mnt/usb"),
            }
        );

        let cmd_list = parse_cli_args(["init", "--list-presets"]).unwrap();
        assert_eq!(cmd_list, CliCommand::InitListPresets);

        let cmd_init =
            parse_cli_args(["init", "--preset", "medical", "--out", "./kit-medico"]).unwrap();
        assert_eq!(
            cmd_init,
            CliCommand::Init {
                preset: UsbPreset::Medical,
                out: PathBuf::from("./kit-medico"),
            }
        );
    }

    #[test]
    fn rejects_missing_flags_or_unknown_subcommand() {
        assert!(parse_cli_args(Vec::<&str>::new()).is_err());
        assert!(parse_cli_args(["unknown"]).is_err());
        assert!(parse_cli_args(["index", "--biblioteca", "only_one"]).is_err());
        assert!(parse_cli_args(["pack", "--manifest", "m.toml"]).is_err());
        assert!(parse_cli_args(["verify"]).is_err());
        assert!(parse_cli_args(["init"]).is_err());
        assert!(parse_cli_args(["init", "--preset", "survival"]).is_err());
        assert!(parse_cli_args(["init", "--preset", "gaming", "--out", "./x"]).is_err());
        assert!(parse_cli_args(["init", "--list-presets", "--preset", "dev"]).is_err());
    }
}
