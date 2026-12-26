//! Herramienta CLI `usb-builder` para indexar, empaquetar y verificar distribuciones USB de `ark-ai`.

mod checksum;
mod cli;
mod gui;
mod manifest;
mod packager;
mod presets;
mod wizard;

use anyhow::Result;

use crate::cli::{CliCommand, parse_cli_args};
use crate::packager::{run_index, run_pack, run_verify};
use crate::presets::{format_presets_listing, run_init_preset};
use crate::wizard::run_wizard_server;

fn main() -> Result<()> {
    let command = parse_cli_args(std::env::args().skip(1))?;

    match command {
        CliCommand::Ui {
            port,
            no_open,
            web,
            no_args,
        } => {
            #[cfg(feature = "native-gui")]
            {
                if !web {
                    #[cfg(target_os = "windows")]
                    if no_args {
                        detach_console_on_windows();
                    }
                    #[cfg(not(target_os = "windows"))]
                    let _ = no_args;
                    return gui::run_native_gui();
                }
            }
            #[cfg(not(feature = "native-gui"))]
            let _ = (web, no_args);

            run_wizard_server(port, no_open)?;
        }
        CliCommand::InitListPresets => {
            print!("{}", format_presets_listing());
        }
        CliCommand::Init { preset, out } => {
            let report = run_init_preset(preset, &out)?;
            println!(
                "ark-ai init completado -> preset={} | out={} | manifest={} | readme={}",
                report.preset.slug(),
                report.out_dir.display(),
                report.manifest_path.display(),
                report.readme_path.display()
            );
        }
        CliCommand::Index { biblioteca, db } => {
            let report = run_index(&biblioteca, &db)?;
            println!(
                "ark-ai index completado -> db={} | indexed={} | updated={} | skipped={} | chunks={}",
                db.display(),
                report.ingested,
                report.updated,
                report.skipped,
                report.chunks_created
            );
        }
        CliCommand::Pack { manifest, out } => {
            let report = run_pack(&manifest, &out)?;
            println!(
                "ark-ai pack completado -> out={} | indexed={} | chunks={} | checksummed_files={} | checksums={}",
                out.display(),
                report.ingest_report.ingested,
                report.ingest_report.chunks_created,
                report.checksummed_files,
                report.checksums_path.display()
            );
        }
        CliCommand::Verify { dir } => {
            let report = run_verify(&dir)?;
            println!(
                "ark-ai verify OK -> dir={} | archivos SHA-256 verificados={} | sqlite={}",
                dir.display(),
                report.verified_files,
                report.sqlite_checked.display()
            );
        }
    }

    Ok(())
}

#[cfg(all(target_os = "windows", feature = "native-gui"))]
fn detach_console_on_windows() {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn FreeConsole() -> i32;
    }

    // SAFETY: `FreeConsole` toma cero argumentos y únicamente desacopla la consola
    // creada por Windows cuando el usuario abre `usb-builder.exe` con doble clic.
    unsafe {
        let _ = FreeConsole();
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use rag_engine::KnowledgeBase;

    use crate::checksum::compute_file_sha256;
    use crate::manifest::PackManifest;
    use crate::packager::{
        CHECKSUMS_FILENAME, LINUX_LAN_SH_FILENAME, LINUX_SH_FILENAME, LINUX_TOR_SH_FILENAME,
        WINDOWS_BAT_FILENAME, WINDOWS_LAN_BAT_FILENAME, WINDOWS_TOR_BAT_FILENAME, run_index,
        run_pack, run_verify,
    };
    use crate::presets::{UsbPreset, format_presets_listing, run_init_preset};

    struct TempUsbTestDir {
        path: PathBuf,
    }

    impl TempUsbTestDir {
        fn new(label: &str) -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            let pid = std::process::id();
            let path = std::env::temp_dir().join(format!("ark_usb_builder_{label}_{pid}_{nanos}"));
            fs::create_dir_all(&path).expect("debe crear directorio temporal");
            Self { path }
        }
    }

    impl Drop for TempUsbTestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    #[test]
    fn pack_and_verify_end_to_end_creates_valid_portable_usb_bundle() {
        let tmp = TempUsbTestDir::new("e2e_pack_verify");
        let staging = tmp.path.join("staging");
        let biblioteca_src = staging.join("biblioteca").join("agua");
        fs::create_dir_all(&biblioteca_src).unwrap();

        let launcher_src = staging.join("launcher.exe");
        fs::write(&launcher_src, b"FAKE_LAUNCHER_BINARY_V030").unwrap();

        let engine_src = staging.join("llama-server.exe");
        fs::write(&engine_src, b"FAKE_CUDA_LLAMA_SERVER_BIN").unwrap();
        let engine_sha = compute_file_sha256(&engine_src).unwrap();

        let model_src = staging.join("tier2-standard.gguf");
        fs::write(&model_src, b"GGUF_DUMMY_WEIGHTS_PAYLOAD_1234567890").unwrap();
        let model_sha = compute_file_sha256(&model_src).unwrap();

        let kiwix_src = staging.join("kiwix-serve.exe");
        fs::write(&kiwix_src, b"FAKE_KIWIX_SERVE_PORTABLE_BIN").unwrap();
        let kiwix_sha = compute_file_sha256(&kiwix_src).unwrap();

        let zim_src_dir = staging.join("biblioteca").join("zim");
        fs::create_dir_all(&zim_src_dir).unwrap();
        fs::write(zim_src_dir.join("wikimed_es.zim"), b"ZIM_OFFLINE_ARCHIVE").unwrap();

        fs::write(
            biblioteca_src.join("potabilizacion.md"),
            "# Potabilización\nHervir el agua durante 3 minutos en zonas de gran altitud.",
        )
        .unwrap();

        let manifest_path = staging.join("manifest.toml");
        let manifest_toml = format!(
            r#"
launcher_bin = "launcher.exe"
biblioteca_dir = "biblioteca"
kiwix_bin = "kiwix-serve.exe"
kiwix_sha256 = "{kiwix_sha}"

[[engines]]
backend = "cuda"
source = "llama-server.exe"
sha256 = "{engine_sha}"

[[models]]
filename = "tier2-standard.gguf"
source = "tier2-standard.gguf"
sha256 = "{model_sha}"
"#
        );
        fs::write(&manifest_path, manifest_toml).unwrap();

        let usb_out = tmp.path.join("dist_usb");
        let pack_report = run_pack(&manifest_path, &usb_out).unwrap();
        assert_eq!(pack_report.ingest_report.ingested, 1);
        assert!(pack_report.checksummed_files >= 6);

        // Verificar archivos críticos y saltos de línea de scripts plug-and-play
        let win_bat = fs::read_to_string(usb_out.join(WINDOWS_BAT_FILENAME)).unwrap();
        assert!(win_bat.contains("%~dp0launcher.exe"));
        assert!(win_bat.contains("\r\n"));

        let linux_sh = fs::read_to_string(usb_out.join(LINUX_SH_FILENAME)).unwrap();
        assert!(linux_sh.contains("\"$(dirname \"$0\")/launcher\""));
        assert!(!linux_sh.contains('\r'));

        let win_lan_bat = fs::read_to_string(usb_out.join(WINDOWS_LAN_BAT_FILENAME)).unwrap();
        assert!(win_lan_bat.contains("\"%~dp0launcher.exe\" --lan"));
        assert!(win_lan_bat.contains("\r\n"));

        let linux_lan_sh = fs::read_to_string(usb_out.join(LINUX_LAN_SH_FILENAME)).unwrap();
        assert!(linux_lan_sh.contains("\"$(dirname \"$0\")/launcher\" --lan"));
        assert!(!linux_lan_sh.contains('\r'));

        let checksums_raw = fs::read_to_string(usb_out.join(CHECKSUMS_FILENAME)).unwrap();
        assert!(checksums_raw.contains("  rag/knowledge.sqlite\n"));
        assert!(checksums_raw.contains("  models/tier2-standard.gguf\n"));
        assert!(checksums_raw.contains("  engines/cuda/llama-server.exe\n"));
        assert!(checksums_raw.contains("  plugins/kiwix/kiwix-serve.exe\n"));
        assert!(checksums_raw.contains("  biblioteca/zim/wikimed_es.zim\n"));
        assert!(checksums_raw.contains(&format!("  {WINDOWS_LAN_BAT_FILENAME}\n")));
        assert!(checksums_raw.contains(&format!("  {LINUX_LAN_SH_FILENAME}\n")));

        // Confirmar que knowledge.sqlite contiene el manual indexado
        {
            let kb = KnowledgeBase::open(&usb_out.join("rag").join("knowledge.sqlite")).unwrap();
            let hits = kb.search_fts("potabilizacion altitud", 3).unwrap();
            assert_eq!(hits.len(), 1);
            assert_eq!(hits[0].citation, "[potabilizacion.md - pág. 1]");
        }

        // Ejecutar verify sobre el directorio USB intacto -> debe pasar en verde
        let verify_report = run_verify(&usb_out).unwrap();
        assert_eq!(verify_report.verified_files, pack_report.checksummed_files);
    }

    #[test]
    fn verify_detects_single_byte_corruption_in_packaged_asset() {
        let tmp = TempUsbTestDir::new("corrupt_byte");
        let staging = tmp.path.join("staging");
        let biblioteca_src = staging.join("biblioteca");
        fs::create_dir_all(&biblioteca_src).unwrap();

        fs::write(staging.join("launcher"), b"ELF_DUMMY_LAUNCHER").unwrap();
        let model_src = staging.join("tier1-emergency.gguf");
        fs::write(&model_src, b"ORIGINAL_MODEL_BYTES_ABCDEF").unwrap();
        let model_sha = compute_file_sha256(&model_src).unwrap();

        fs::write(
            biblioteca_src.join("primeros_auxilios.md"),
            "Presión directa sobre hemorragias externas.",
        )
        .unwrap();

        let manifest_path = staging.join("manifest.toml");
        let manifest_toml = format!(
            r#"
launcher_bin = "launcher"
biblioteca_dir = "biblioteca"

[[models]]
filename = "tier1-emergency.gguf"
source = "tier1-emergency.gguf"
sha256 = "{model_sha}"
"#
        );
        fs::write(&manifest_path, manifest_toml).unwrap();

        let usb_out = tmp.path.join("usb_bundle");
        run_pack(&manifest_path, &usb_out).unwrap();
        assert!(run_verify(&usb_out).is_ok());

        // Alterar exactamente 1 byte en el modelo empaquetado
        let packaged_model = usb_out.join("models").join("tier1-emergency.gguf");
        let mut bytes = fs::read(&packaged_model).unwrap();
        bytes[0] ^= 0xFF;
        fs::write(&packaged_model, &bytes).unwrap();

        let err = run_verify(&usb_out).expect_err("verify debe fallar tras corrupción de 1 byte");
        let err_msg = format!("{err:#}");
        assert!(
            err_msg.contains("Discrepancia de SHA-256"),
            "mensaje inesperado: {err_msg}"
        );
        assert!(err_msg.contains("models/tier1-emergency.gguf"));
    }

    #[test]
    fn pack_rejects_source_artifact_when_declared_sha256_mismatches() {
        let tmp = TempUsbTestDir::new("bad_manifest_hash");
        let staging = tmp.path.join("staging");
        let biblioteca_src = staging.join("biblioteca");
        fs::create_dir_all(&biblioteca_src).unwrap();

        fs::write(staging.join("launcher.exe"), b"DUMMY_LAUNCHER").unwrap();
        fs::write(staging.join("corrupted.gguf"), b"ACTUAL_FILE_CONTENT").unwrap();
        fs::write(biblioteca_src.join("nota.txt"), "Contenido de prueba.").unwrap();

        let wrong_hash = "0000000000000000000000000000000000000000000000000000000000000000";
        let manifest_path = staging.join("manifest.toml");
        let manifest_toml = format!(
            r#"
launcher_bin = "launcher.exe"
biblioteca_dir = "biblioteca"

[[models]]
filename = "tier2-standard.gguf"
source = "corrupted.gguf"
sha256 = "{wrong_hash}"
"#
        );
        fs::write(&manifest_path, manifest_toml).unwrap();

        let usb_out = tmp.path.join("should_not_complete");
        let err = run_pack(&manifest_path, &usb_out)
            .expect_err("pack debe abortar si el SHA-256 del manifiesto no coincide");
        let err_msg = format!("{err:#}");
        assert!(err_msg.contains("Discrepancia de SHA-256"));
        assert!(!usb_out.join(CHECKSUMS_FILENAME).exists());
    }

    #[test]
    fn index_subcommand_creates_and_updates_sqlite_db_directly() {
        let tmp = TempUsbTestDir::new("standalone_index");
        let bib = tmp.path.join("biblioteca");
        fs::create_dir_all(&bib).unwrap();
        fs::write(bib.join("radio.md"), "Frecuencia de emergencia 156.8 MHz.").unwrap();

        let db = tmp.path.join("rag").join("knowledge.sqlite");
        let r1 = run_index(&bib, &db).unwrap();
        assert_eq!(r1.ingested, 1);
        assert_eq!(r1.skipped, 0);

        let r2 = run_index(&bib, &db).unwrap();
        assert_eq!(r2.ingested, 0);
        assert_eq!(r2.skipped, 1);
    }

    #[test]
    fn pack_and_verify_includes_catalog_toml_and_rejects_invalid_toml() {
        let tmp = TempUsbTestDir::new("catalog_pack");
        let staging = tmp.path.join("staging");
        let bib = staging.join("biblioteca");
        fs::create_dir_all(&bib).unwrap();

        fs::write(staging.join("launcher.exe"), b"DUMMY_LAUNCHER_V110").unwrap();
        fs::write(bib.join("manual.md"), "Potabilización por hervor.").unwrap();

        // 1) Probar rechazo cuando catalog_path contiene TOML malformado
        let bad_catalog = staging.join("bad_catalog.toml");
        fs::write(&bad_catalog, "[[models]\nfilename = [unclosed").unwrap();
        let bad_manifest = staging.join("bad_manifest.toml");
        fs::write(
            &bad_manifest,
            r#"
launcher_bin = "launcher.exe"
biblioteca_dir = "biblioteca"
catalog_path = "bad_catalog.toml"
"#,
        )
        .unwrap();
        assert!(run_pack(&bad_manifest, &tmp.path.join("bad_out")).is_err());

        // 2) Probar empaquetado + verificación SHA-256 con catalog.toml válido
        let good_catalog = staging.join("catalog.toml");
        fs::write(
            &good_catalog,
            r#"
[[models]]
filename = "qwen2.5-3b-abliterated.gguf"
display_name = "Qwen 2.5 3B Abliterated"
family = "Qwen"
abliterated = true
specialty = "Técnico offline"
size_mb = 2100
min_ram_mb = 4096
recommended_vram_mb = 3072
"#,
        )
        .unwrap();

        let good_manifest = staging.join("manifest.toml");
        fs::write(
            &good_manifest,
            r#"
launcher_bin = "launcher.exe"
biblioteca_dir = "biblioteca"
catalog_path = "catalog.toml"
"#,
        )
        .unwrap();

        let usb_out = tmp.path.join("good_usb");
        run_pack(&good_manifest, &usb_out).unwrap();

        assert!(usb_out.join("models").join("catalog.toml").is_file());
        let checksums = fs::read_to_string(usb_out.join(CHECKSUMS_FILENAME)).unwrap();
        assert!(checksums.contains("  models/catalog.toml\n"));

        let verify = run_verify(&usb_out).unwrap();
        assert!(verify.verified_files >= 5);
    }

    #[test]
    fn pack_and_verify_includes_strata_isolated_tor_and_android_apks_in_checksums() {
        let tmp = TempUsbTestDir::new("v140_isolated_plugins");
        let staging = tmp.path.join("staging");
        let bib = staging.join("biblioteca");
        let tor_src_dir = staging.join("tor_portable");
        fs::create_dir_all(&bib).unwrap();
        fs::create_dir_all(tor_src_dir.join("Data")).unwrap();

        fs::write(staging.join("launcher.exe"), b"LAUNCHER_V140").unwrap();
        fs::write(bib.join("guia.md"), "Manual de campo verificable.").unwrap();

        let strata_src = staging.join("strata.exe");
        fs::write(&strata_src, b"STRATA_PORTABLE_BIN").unwrap();
        let strata_sha = compute_file_sha256(&strata_src).unwrap();

        let tor_bin_src = tor_src_dir.join("tor.exe");
        fs::write(&tor_bin_src, b"TOR_PORTABLE_BIN").unwrap();
        fs::write(tor_src_dir.join("Data").join("torrc"), b"SocksPort 9050").unwrap();
        let tor_sha = compute_file_sha256(&tor_bin_src).unwrap();

        let apk_src = staging.join("PrivateLM.apk");
        fs::write(&apk_src, b"PK\x03\x04_ANDROID_APK_PAYLOAD").unwrap();
        let apk_sha = compute_file_sha256(&apk_src).unwrap();

        let manifest_path = staging.join("manifest.toml");
        let manifest_toml = format!(
            r#"
launcher_bin = "launcher.exe"
biblioteca_dir = "biblioteca"
strata_bin = "strata.exe"
strata_sha256 = "{strata_sha}"
tor_dir = "tor_portable"
tor_bin = "tor_portable/tor.exe"
tor_sha256 = "{tor_sha}"

[[android_apks]]
path = "PrivateLM.apk"
sha256 = "{apk_sha}"
"#
        );
        fs::write(&manifest_path, manifest_toml).unwrap();

        let usb_out = tmp.path.join("usb_v140");
        let report = run_pack(&manifest_path, &usb_out).unwrap();
        assert!(report.checksummed_files >= 11);

        assert!(
            usb_out
                .join("engines")
                .join("strata")
                .join("strata.exe")
                .is_file()
        );
        assert!(
            usb_out
                .join("plugins")
                .join("tor")
                .join("tor.exe")
                .is_file()
        );
        assert!(
            usb_out
                .join("plugins")
                .join("tor")
                .join("Data")
                .join("torrc")
                .is_file()
        );
        assert!(
            usb_out
                .join("apps")
                .join("android")
                .join("PrivateLM.apk")
                .is_file()
        );

        let tor_bat = fs::read_to_string(usb_out.join(WINDOWS_TOR_BAT_FILENAME)).unwrap();
        assert!(tor_bat.contains("\r\n"));
        assert!(tor_bat.contains("REQUIERE CONEXION A RED"));
        assert!(tor_bat.contains("plugins\\tor\\tor.exe"));

        let tor_sh = fs::read_to_string(usb_out.join(LINUX_TOR_SH_FILENAME)).unwrap();
        assert!(!tor_sh.contains('\r'));
        assert!(tor_sh.contains("REQUIERE CONEXION A RED"));
        assert!(tor_sh.contains("plugins/tor/tor.exe"));

        let checksums = fs::read_to_string(usb_out.join(CHECKSUMS_FILENAME)).unwrap();
        assert!(checksums.contains("  engines/strata/strata.exe\n"));
        assert!(checksums.contains("  plugins/tor/tor.exe\n"));
        assert!(checksums.contains("  plugins/tor/Data/torrc\n"));
        assert!(checksums.contains("  apps/android/PrivateLM.apk\n"));
        assert!(checksums.contains(&format!("  {WINDOWS_TOR_BAT_FILENAME}\n")));
        assert!(checksums.contains(&format!("  {LINUX_TOR_SH_FILENAME}\n")));
        // Sin entradas duplicadas cuando tor_bin reside dentro de tor_dir
        assert_eq!(checksums.matches("  plugins/tor/tor.exe\n").count(), 1);

        let verify = run_verify(&usb_out).unwrap();
        assert_eq!(verify.verified_files, report.checksummed_files);

        // Corromper APK -> verify debe fallar detectando SHA-256 inválido
        let packed_apk = usb_out.join("apps").join("android").join("PrivateLM.apk");
        let mut apk_bytes = fs::read(&packed_apk).unwrap();
        apk_bytes[0] ^= 0xFF;
        fs::write(&packed_apk, apk_bytes).unwrap();
        let err = run_verify(&usb_out).expect_err("verify debe fallar si se altera el APK");
        assert!(format!("{err:#}").contains("apps/android/PrivateLM.apk"));
    }

    #[test]
    fn pack_and_verify_includes_optional_maps_pmtiles_in_checksums() {
        let tmp = TempUsbTestDir::new("v150_maps_pmtiles");
        let staging = tmp.path.join("staging");
        let bib = staging.join("biblioteca");
        let maps_src_dir = staging.join("maps_src");
        fs::create_dir_all(&bib).unwrap();
        fs::create_dir_all(&maps_src_dir).unwrap();

        fs::write(staging.join("launcher.exe"), b"LAUNCHER_V150").unwrap();
        fs::write(bib.join("cartografia.md"), "Lectura de coordenadas UTM.").unwrap();

        let dir_map = maps_src_dir.join("patagonia.pmtiles");
        fs::write(&dir_map, b"PMTiles\x03_PATAGONIA_ARCHIVE_PAYLOAD").unwrap();

        let extra_map = staging.join("cuyo.pmtiles");
        fs::write(&extra_map, b"PMTiles\x03_CUYO_ARCHIVE_PAYLOAD").unwrap();
        let extra_map_sha = compute_file_sha256(&extra_map).unwrap();

        let manifest_path = staging.join("manifest.toml");
        let manifest_toml = format!(
            r#"
launcher_bin = "launcher.exe"
biblioteca_dir = "biblioteca"
maps_dir = "maps_src"

[[maps]]
path = "cuyo.pmtiles"
sha256 = "{extra_map_sha}"
"#
        );
        fs::write(&manifest_path, manifest_toml).unwrap();

        let usb_out = tmp.path.join("usb_maps");
        let report = run_pack(&manifest_path, &usb_out).unwrap();

        assert!(usb_out.join("maps").join("patagonia.pmtiles").is_file());
        assert!(usb_out.join("maps").join("cuyo.pmtiles").is_file());

        let checksums = fs::read_to_string(usb_out.join(CHECKSUMS_FILENAME)).unwrap();
        assert!(checksums.contains("  maps/patagonia.pmtiles\n"));
        assert!(checksums.contains("  maps/cuyo.pmtiles\n"));

        let verify = run_verify(&usb_out).unwrap();
        assert_eq!(verify.verified_files, report.checksummed_files);

        // Alterar 1 byte en maps/cuyo.pmtiles -> verify debe detectar corrupción SHA-256
        let packed_map = usb_out.join("maps").join("cuyo.pmtiles");
        let mut map_bytes = fs::read(&packed_map).unwrap();
        map_bytes[8] ^= 0xFF;
        fs::write(&packed_map, map_bytes).unwrap();
        let err = run_verify(&usb_out).expect_err("verify debe fallar si se altera el .pmtiles");
        assert!(format!("{err:#}").contains("maps/cuyo.pmtiles"));
    }

    #[test]
    fn init_preset_creates_clean_structure_valid_manifest_and_rejects_invalid_preset() {
        // 1) Rechazo de preset inválido y listado completo de los 3 presets
        assert!(UsbPreset::parse("unknown_profile").is_err());
        assert!(UsbPreset::parse("").is_err());

        let listing = format_presets_listing();
        assert!(listing.contains("Preset: dev"));
        assert!(listing.contains("Preset: survival"));
        assert!(listing.contains("Preset: medical"));

        let tmp = TempUsbTestDir::new("v150_init_presets");

        // 2) Probar creación de estructura y validez de manifest.toml + catalog.toml para cada preset
        for preset in UsbPreset::ALL {
            let preset_dir = tmp.path.join(format!("staging_{}", preset.slug()));
            let report = run_init_preset(preset, &preset_dir).unwrap();
            assert_eq!(report.preset, preset);

            for required_dir in ["docs", "models", "engines", "maps", "zim"] {
                assert!(
                    preset_dir.join(required_dir).is_dir(),
                    "debe crear `{required_dir}/` para `{}`",
                    preset.slug()
                );
            }

            assert!(report.manifest_path.is_file());
            assert!(report.catalog_path.is_file());
            assert!(report.readme_path.is_file());

            // El manifest.toml generado debe parsear limpiamente con PackManifest::load_from_file
            let parsed_manifest = PackManifest::load_from_file(&report.manifest_path).unwrap();
            assert_eq!(parsed_manifest.biblioteca_dir, preset_dir.join("docs"));
            assert_eq!(parsed_manifest.maps_dir, Some(preset_dir.join("maps")));
            assert_eq!(parsed_manifest.zim_dir, Some(preset_dir.join("zim")));
            assert_eq!(
                parsed_manifest.catalog_path,
                Some(preset_dir.join("models").join("catalog.toml"))
            );

            let readme_raw = fs::read_to_string(&report.readme_path).unwrap();
            assert!(readme_raw.contains("0 % de conexiones externas"));
            assert!(readme_raw.contains(".pmtiles"));
            assert!(readme_raw.contains(".zim"));
        }

        // 3) No debe sobrescribir un directorio que ya tiene manifest.toml
        let dup_err = run_init_preset(UsbPreset::Dev, &tmp.path.join("staging_dev"));
        assert!(dup_err.is_err());

        // 4) Flujo end-to-end: init -> depositar launcher + manual + mapa + zim -> pack -> verify
        let survival_staging = tmp.path.join("staging_survival");
        let launcher_name = if cfg!(target_os = "windows") {
            "launcher.exe"
        } else {
            "launcher"
        };
        fs::write(survival_staging.join(launcher_name), b"PORTABLE_LAUNCHER").unwrap();
        fs::write(
            survival_staging.join("docs").join("agua.md"),
            "Filtrado y hervor de agua en montaña.",
        )
        .unwrap();
        fs::write(
            survival_staging.join("maps").join("region.pmtiles"),
            b"PMTiles\x03_REGION",
        )
        .unwrap();
        fs::write(
            survival_staging.join("zim").join("wikibooks.zim"),
            b"ZIM_PAYLOAD",
        )
        .unwrap();

        let packed_usb = tmp.path.join("packed_from_init");
        let pack_rep = run_pack(&survival_staging.join("manifest.toml"), &packed_usb).unwrap();
        assert_eq!(pack_rep.ingest_report.ingested, 1);
        assert!(packed_usb.join("maps").join("region.pmtiles").is_file());
        assert!(
            packed_usb
                .join("biblioteca")
                .join("zim")
                .join("wikibooks.zim")
                .is_file()
        );
        assert!(run_verify(&packed_usb).is_ok());
    }

    #[test]
    fn wizard_assets_contain_zero_external_network_references() {
        for (name, asset) in [
            ("index.html", crate::wizard::WIZARD_INDEX_HTML),
            ("styles.css", crate::wizard::WIZARD_STYLES_CSS),
            ("app.js", crate::wizard::WIZARD_APP_JS),
        ] {
            let lower = asset.to_ascii_lowercase();
            assert!(
                !lower.contains("https://"),
                "{name} no debe contener https://"
            );
            assert!(
                !lower.contains("http://"),
                "{name} no debe contener http://"
            );
            assert!(!lower.contains("fonts.googleapis"));
            assert!(!lower.contains("unpkg"));
            assert!(!lower.contains("jsdelivr"));
            assert!(!lower.contains("cdnjs"));
        }
    }

    #[test]
    fn wizard_api_lists_presets_volumes_runs_build_flow_and_shuts_down() {
        use crate::wizard::{WizardBuildRequest, WizardJobSnapshot, WizardState, dispatch_request};

        let state = WizardState::new();

        // 1) GET /api/wizard/presets devuelve dev, survival, medical y custom
        let (st_presets, ct_presets, body_presets) =
            dispatch_request("GET", "/api/wizard/presets", &[], &state);
        assert_eq!(st_presets, 200);
        assert!(ct_presets.contains("application/json"));
        let presets_json: serde_json::Value = serde_json::from_slice(&body_presets).unwrap();
        let slugs: Vec<&str> = presets_json["presets"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|p| p["slug"].as_str())
            .collect();
        assert_eq!(slugs, vec!["dev", "survival", "medical", "custom"]);

        // 2) GET /api/wizard/volumes devuelve respuesta estructurada válida
        let (st_vols, _, body_vols) = dispatch_request("GET", "/api/wizard/volumes", &[], &state);
        assert_eq!(st_vols, 200);
        let vols_json: serde_json::Value = serde_json::from_slice(&body_vols).unwrap();
        assert!(vols_json["volumes"].is_array());
        assert!(vols_json["platform"].is_string());

        // 3) GET / y assets estáticos responden 200
        assert_eq!(dispatch_request("GET", "/", &[], &state).0, 200);
        assert_eq!(
            dispatch_request("GET", "/assets/styles.css", &[], &state).0,
            200
        );
        assert_eq!(
            dispatch_request("GET", "/assets/app.js", &[], &state).0,
            200
        );
        assert_eq!(dispatch_request("GET", "/favicon.ico", &[], &state).0, 200);

        // 4) POST /api/wizard/build rechaza preset inválido y destino vacío
        let bad_req = serde_json::to_vec(&WizardBuildRequest {
            preset: "nope".to_string(),
            dest_dir: "/tmp/x".to_string(),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(
            dispatch_request("POST", "/api/wizard/build", &bad_req, &state).0,
            400
        );

        // 5) Flujo real init -> content -> pack -> verify desde POST /api/wizard/build
        let tmp = TempUsbTestDir::new("v160_wizard_build");
        let launcher_name = if cfg!(target_os = "windows") {
            "launcher.exe"
        } else {
            "launcher"
        };
        let launcher_file = tmp.path.join(launcher_name);
        fs::write(&launcher_file, b"WIZARD_LAUNCHER_BIN").unwrap();

        let doc_file = tmp.path.join("manual_radio.md");
        fs::write(&doc_file, "Canal 16 VHF 156.8 MHz.").unwrap();

        let map_file = tmp.path.join("region.pmtiles");
        fs::write(&map_file, b"PMTiles\x03_WIZARD_MAP").unwrap();

        let dest_dir = tmp.path.join("usb_out");
        let build_req = serde_json::to_vec(&WizardBuildRequest {
            preset: "survival".to_string(),
            dest_dir: dest_dir.to_string_lossy().to_string(),
            launcher_path: Some(launcher_file.to_string_lossy().to_string()),
            docs_paths: vec![doc_file.to_string_lossy().to_string()],
            maps_paths: vec![map_file.to_string_lossy().to_string()],
            ..Default::default()
        })
        .unwrap();

        let (st_build, _, _) = dispatch_request("POST", "/api/wizard/build", &build_req, &state);
        assert_eq!(st_build, 202);

        let mut final_snap: Option<WizardJobSnapshot> = None;
        for _ in 0..1000 {
            let (_, _, job_bytes) = dispatch_request("GET", "/api/wizard/job", &[], &state);
            let snap: WizardJobSnapshot = serde_json::from_slice(&job_bytes).unwrap();
            if snap.state == "done" || snap.state == "error" {
                final_snap = Some(snap);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(30));
        }

        let snap = final_snap.expect("el job del wizard debe finalizar en < 30s");
        assert_eq!(snap.state, "done", "error inesperado: {:?}", snap.error);
        assert_eq!(snap.indexed_docs, Some(1));
        assert!(snap.verified_files.unwrap_or(0) >= 7);
        assert!(dest_dir.join(CHECKSUMS_FILENAME).is_file());
        assert!(run_verify(&dest_dir).is_ok());

        // 6) POST /api/wizard/shutdown activa la bandera de cierre limpio
        let (st_down, _, _) = dispatch_request("POST", "/api/wizard/shutdown", &[], &state);
        assert_eq!(st_down, 200);
        assert!(state.shutdown.load(std::sync::atomic::Ordering::SeqCst));
    }
}
