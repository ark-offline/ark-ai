//! Autodetección 100 % offline de capacidades de hardware (CPU, SIMD, RAM, Vulkan y GPUs).

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};
use sysinfo::{CpuRefreshKind, MemoryRefreshKind, RefreshKind, System};

const BYTES_PER_MB: u64 = 1024 * 1024;
const PCI_VENDOR_NVIDIA: u32 = 0x10de;
const PCI_VENDOR_AMD: u32 = 0x1002;
const PCI_VENDOR_AMD_ALT: u32 = 0x1022;
const PCI_VENDOR_INTEL: u32 = 0x8086;
const PCI_VENDOR_INTEL_ALT: u32 = 0x8087;
const PCI_VENDOR_MICROSOFT: u32 = 0x1414;

/// Fabricante identificado para una GPU detectada en el host.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuVendor {
    Nvidia,
    Amd,
    Intel,
    #[serde(alias = "Unknown")]
    Other,
}

/// Información resumida de un acelerador gráfico disponible.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct GpuInfo {
    pub name: String,
    pub vram_mb: u64,
    pub vendor: GpuVendor,
}

/// Perfil integral de hardware del equipo anfitrión.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct HardwareProfile {
    pub total_ram_mb: u64,
    pub available_ram_mb: u64,
    pub physical_cores: usize,
    pub logical_cores: usize,
    pub has_avx2: bool,
    pub has_avx512: bool,
    pub has_vulkan: bool,
    pub gpus: Vec<GpuInfo>,
}

/// Instantánea ultraligera de memoria RAM actual (sin ejecutar subprocesos como `nvidia-smi`).
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryTelemetry {
    pub available_ram_mb: u64,
    pub total_ram_mb: u64,
}

/// Consulta únicamente la RAM libre y total del host de forma instantánea (< 1 ms).
pub fn probe_memory_fast() -> MemoryTelemetry {
    let refresh = RefreshKind::nothing().with_memory(MemoryRefreshKind::everything());
    let sys = System::new_with_specifics(refresh);
    MemoryTelemetry {
        available_ram_mb: sys.available_memory() / BYTES_PER_MB,
        total_ram_mb: sys.total_memory() / BYTES_PER_MB,
    }
}

/// Inspecciona el hardware del sistema anfitrión de forma local, rápida y sin acceso a red.
pub fn probe_hardware() -> HardwareProfile {
    let refresh = RefreshKind::nothing()
        .with_memory(MemoryRefreshKind::everything())
        .with_cpu(CpuRefreshKind::nothing());
    let sys = System::new_with_specifics(refresh);

    let total_ram_mb = sys.total_memory() / BYTES_PER_MB;
    let available_ram_mb = sys.available_memory() / BYTES_PER_MB;

    let fallback_logical = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    let logical_cores = match sys.cpus().len() {
        0 => fallback_logical,
        count => count,
    };
    let physical_cores = sys
        .physical_core_count()
        .filter(|&count| count >= 1)
        .unwrap_or(logical_cores.max(1));

    let (has_avx2, has_avx512) = detect_x86_simd();
    let has_vulkan = detect_vulkan_runtime();
    let gpus = probe_all_gpus();

    HardwareProfile {
        total_ram_mb,
        available_ram_mb,
        physical_cores,
        logical_cores,
        has_avx2,
        has_avx512,
        has_vulkan,
        gpus,
    }
}

/// Parsea la salida CSV de `nvidia-smi --query-gpu=name,memory.total --format=csv,noheader,nounits`.
///
/// Ignora líneas vacías o malformadas sin entrar en pánico.
pub fn parse_nvidia_smi_output(stdout: &str) -> Vec<GpuInfo> {
    stdout
        .lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                return None;
            }

            let mut parts = trimmed.split(',');
            let name = parts.next()?.trim();
            let vram_raw = parts.next()?.trim();

            // Rechazar líneas con columnas adicionales inesperadas o nombre vacío.
            if name.is_empty() || parts.next().is_some() {
                return None;
            }

            let vram_mb = vram_raw.parse::<u64>().ok()?;
            if vram_mb == 0 {
                return None;
            }

            Some(GpuInfo {
                name: name.to_string(),
                vram_mb,
                vendor: GpuVendor::Nvidia,
            })
        })
        .collect()
}

/// Traduce un identificador PCI (`vendor_id`) al [`GpuVendor`] correspondiente.
pub fn vendor_from_pci_id(vendor_id: u32) -> GpuVendor {
    match vendor_id {
        PCI_VENDOR_NVIDIA => GpuVendor::Nvidia,
        PCI_VENDOR_AMD | PCI_VENDOR_AMD_ALT => GpuVendor::Amd,
        PCI_VENDOR_INTEL | PCI_VENDOR_INTEL_ALT => GpuVendor::Intel,
        _ => GpuVendor::Other,
    }
}

/// Evalúa y normaliza un adaptador reportado por enumeradores nativos (DXGI), descartando
/// renderizadores por software (*Microsoft Basic Render Driver*) y adaptadores virtuales sin VRAM.
pub fn normalize_native_adapter(
    raw_name: &str,
    vendor_id: u32,
    dedicated_vram_bytes: u64,
    shared_system_bytes: u64,
    is_software_flag: bool,
) -> Option<GpuInfo> {
    let name = raw_name.trim();
    if name.is_empty() {
        return None;
    }

    if is_software_flag
        || vendor_id == PCI_VENDOR_MICROSOFT
        || name.eq_ignore_ascii_case("Microsoft Basic Render Driver")
    {
        return None;
    }

    let vendor = vendor_from_pci_id(vendor_id);
    let dedicated_mb = dedicated_vram_bytes / BYTES_PER_MB;
    let shared_mb = shared_system_bytes / BYTES_PER_MB;

    // Filtrar adaptadores virtuales/headless sin memoria dedicada ni memoria compartida utilizable.
    let vram_mb = if dedicated_mb > 0 {
        dedicated_mb
    } else if matches!(vendor, GpuVendor::Intel | GpuVendor::Amd) && shared_mb >= 512 {
        // iGPU con carveout dinámico UMA (reportamos cota conservadora para no sobreestimar VRAM dedicada).
        (shared_mb / 4).clamp(256, 2_048)
    } else {
        return None;
    };

    Some(GpuInfo {
        name: name.to_string(),
        vram_mb,
        vendor,
    })
}

/// Inspecciona una jerarquía tipo `/sys/class/drm` en Linux extrayendo GPUs AMD (`0x1002`),
/// Intel (`0x8086`) y NVIDIA (`0x10de`), filtrando conectores (`card0-HDMI-1`), nodos `renderD*`
/// y adaptadores virtuales o sin VRAM válida.
///
/// Es una función pura respecto al directorio `drm_root` provisto para permitir tests deterministas
/// con fixtures temporales en cualquier sistema operativo.
pub fn parse_linux_drm_sysfs(drm_root: &Path) -> Vec<GpuInfo> {
    let Ok(read_dir) = std::fs::read_dir(drm_root) else {
        return Vec::new();
    };

    let mut card_dirs: Vec<(String, PathBuf)> = read_dir
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().to_str()?.to_string();
            if is_drm_primary_card_name(&name) {
                Some((name, entry.path()))
            } else {
                None
            }
        })
        .collect();

    card_dirs.sort_by(|a, b| a.0.cmp(&b.0));

    let mut gpus = Vec::new();
    for (card_name, card_path) in card_dirs {
        let device_dir = card_path.join("device");
        let Some(vendor_raw) = read_trimmed_file(&device_dir.join("vendor")) else {
            continue;
        };
        let Some(vendor_id) = parse_hex_or_dec_u32(&vendor_raw) else {
            continue;
        };
        if vendor_id == PCI_VENDOR_MICROSOFT {
            continue;
        }

        let vendor = vendor_from_pci_id(vendor_id);

        // Lectura de VRAM dedicada/carveout (`mem_info_vram_total` en amdgpu/radeon, `lmem_total_bytes` en xe/i915).
        let explicit_vram_bytes = read_trimmed_file(&device_dir.join("mem_info_vram_total"))
            .and_then(|s| s.parse::<u64>().ok())
            .or_else(|| {
                read_trimmed_file(&device_dir.join("lmem_total_bytes"))
                    .and_then(|s| s.parse::<u64>().ok())
            });

        let gtt_bytes = read_trimmed_file(&device_dir.join("mem_info_gtt_total"))
            .and_then(|s| s.parse::<u64>().ok());

        let vram_mb = match explicit_vram_bytes {
            Some(bytes) => {
                let mb = bytes / BYTES_PER_MB;
                if mb == 0 {
                    // El driver reportó explícitamente 0 MB de VRAM -> filtrar adaptador sin VRAM.
                    continue;
                }
                mb
            }
            None => match vendor {
                GpuVendor::Intel => {
                    // Los gráficos integrados Intel (`i915`) en Linux usan memoria unificada (UMA) y
                    // no exponen `mem_info_vram_total`; asignamos perfil conservador de iGPU compartida.
                    1_024
                }
                GpuVendor::Amd => {
                    // Fallback para APUs AMD si solo exponen `mem_info_gtt_total`.
                    match gtt_bytes.map(|b| b / BYTES_PER_MB) {
                        Some(gtt_mb) if gtt_mb >= 512 => (gtt_mb / 4).clamp(256, 2_048),
                        _ => continue,
                    }
                }
                // Adaptadores virtuales (QEMU/bochs/virtio) o NVIDIA sin `nvidia-smi` ni VRAM conocida se descartan.
                GpuVendor::Nvidia | GpuVendor::Other => continue,
            },
        };

        let name = resolve_sysfs_gpu_name(&device_dir, vendor, &card_name);
        gpus.push(GpuInfo {
            name,
            vram_mb,
            vendor,
        });
    }

    gpus
}

fn is_drm_primary_card_name(name: &str) -> bool {
    let Some(rest) = name.strip_prefix("card") else {
        return false;
    };
    !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit())
}

fn read_trimmed_file(path: &Path) -> Option<String> {
    std::fs::read_to_string(path)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn parse_hex_or_dec_u32(raw: &str) -> Option<u32> {
    let trimmed = raw.trim();
    if let Some(hex) = trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))
    {
        u32::from_str_radix(hex, 16).ok()
    } else {
        trimmed.parse::<u32>().ok()
    }
}

fn resolve_sysfs_gpu_name(device_dir: &Path, vendor: GpuVendor, card_name: &str) -> String {
    for candidate in ["product_name", "label"] {
        if let Some(label) = read_trimmed_file(&device_dir.join(candidate)) {
            return label;
        }
    }

    let pci_device_suffix = read_trimmed_file(&device_dir.join("device"))
        .map(|dev_id| format!(" ({dev_id})"))
        .unwrap_or_else(|| format!(" ({card_name})"));

    match vendor {
        GpuVendor::Amd => format!("AMD Radeon GPU{pci_device_suffix}"),
        GpuVendor::Intel => format!("Intel Graphics{pci_device_suffix}"),
        GpuVendor::Nvidia => format!("NVIDIA GPU{pci_device_suffix}"),
        GpuVendor::Other => format!("DRM GPU{pci_device_suffix}"),
    }
}

fn probe_all_gpus() -> Vec<GpuInfo> {
    let nvidia_gpus = probe_nvidia_gpus();
    let native_gpus = probe_platform_gpus();
    merge_detected_gpus(nvidia_gpus, native_gpus)
}

/// Combina las GPUs NVIDIA obtenidas vía `nvidia-smi` (que informan VRAM física exacta)
/// con los adaptadores nativos del SO (DXGI en Windows, `sysfs` en Linux) evitando duplicados.
fn merge_detected_gpus(nvidia_smi_gpus: Vec<GpuInfo>, platform_gpus: Vec<GpuInfo>) -> Vec<GpuInfo> {
    let has_nvidia_from_smi = !nvidia_smi_gpus.is_empty();
    let mut merged = nvidia_smi_gpus;

    for gpu in platform_gpus {
        if has_nvidia_from_smi && gpu.vendor == GpuVendor::Nvidia {
            continue;
        }
        let already_listed = merged
            .iter()
            .any(|existing| existing.vendor == gpu.vendor && existing.name == gpu.name);
        if !already_listed {
            merged.push(gpu);
        }
    }

    merged
}

#[cfg(target_os = "windows")]
fn probe_platform_gpus() -> Vec<GpuInfo> {
    use windows::Win32::Graphics::Dxgi::{
        CreateDXGIFactory1, DXGI_ADAPTER_DESC1, DXGI_ADAPTER_FLAG_SOFTWARE, IDXGIFactory1,
    };

    let Ok(factory) = (unsafe { CreateDXGIFactory1::<IDXGIFactory1>() }) else {
        return Vec::new();
    };

    let software_mask = u32::try_from(DXGI_ADAPTER_FLAG_SOFTWARE.0).unwrap_or(2);
    let mut adapters = Vec::new();

    for idx in 0..64u32 {
        let Ok(adapter) = (unsafe { factory.EnumAdapters1(idx) }) else {
            break;
        };
        let mut desc = DXGI_ADAPTER_DESC1::default();
        if (unsafe { adapter.GetDesc1(&mut desc) }).is_err() {
            continue;
        }

        let nul_pos = desc
            .Description
            .iter()
            .position(|&ch| ch == 0)
            .unwrap_or(desc.Description.len());
        let name = String::from_utf16_lossy(&desc.Description[..nul_pos]);
        let is_software = (desc.Flags & software_mask) != 0;
        let dedicated_bytes = u64::try_from(desc.DedicatedVideoMemory).unwrap_or(0);
        let shared_bytes = u64::try_from(desc.SharedSystemMemory).unwrap_or(0);

        if let Some(info) = normalize_native_adapter(
            &name,
            desc.VendorId,
            dedicated_bytes,
            shared_bytes,
            is_software,
        ) {
            adapters.push(info);
        }
    }

    adapters
}

#[cfg(target_os = "linux")]
fn probe_platform_gpus() -> Vec<GpuInfo> {
    parse_linux_drm_sysfs(Path::new("/sys/class/drm"))
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
fn probe_platform_gpus() -> Vec<GpuInfo> {
    Vec::new()
}

fn detect_x86_simd() -> (bool, bool) {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        (
            std::arch::is_x86_feature_detected!("avx2"),
            std::arch::is_x86_feature_detected!("avx512f"),
        )
    }

    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    {
        (false, false)
    }
}

fn probe_nvidia_gpus() -> Vec<GpuInfo> {
    let candidates = nvidia_smi_candidates();
    for bin in candidates {
        if let Ok(output) = Command::new(&bin)
            .args([
                "--query-gpu=name,memory.total",
                "--format=csv,noheader,nounits",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .output()
            && output.status.success()
        {
            let stdout = String::from_utf8_lossy(&output.stdout);
            return parse_nvidia_smi_output(&stdout);
        }
    }
    Vec::new()
}

fn nvidia_smi_candidates() -> Vec<PathBuf> {
    #[allow(unused_mut)]
    let mut paths = vec![PathBuf::from("nvidia-smi")];

    #[cfg(target_os = "windows")]
    {
        let system_root = std::env::var_os("SystemRoot")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
        paths.push(system_root.join("System32").join("nvidia-smi.exe"));
        paths.push(PathBuf::from(
            r"C:\Program Files\NVIDIA Corporation\NVSMI\nvidia-smi.exe",
        ));
    }

    paths
}

fn detect_vulkan_runtime() -> bool {
    #[cfg(target_os = "windows")]
    {
        let system_root = std::env::var_os("SystemRoot")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));

        if system_root.join("System32").join("vulkan-1.dll").is_file() {
            return true;
        }

        has_library_in_env_paths("PATH", "vulkan-1.dll")
    }

    #[cfg(target_os = "linux")]
    {
        const LINUX_VULKAN_PATHS: &[&str] = &[
            "/usr/lib/x86_64-linux-gnu/libvulkan.so.1",
            "/lib/x86_64-linux-gnu/libvulkan.so.1",
            "/usr/lib64/libvulkan.so.1",
            "/lib64/libvulkan.so.1",
            "/usr/lib/libvulkan.so.1",
            "/lib/libvulkan.so.1",
            "/usr/lib/aarch64-linux-gnu/libvulkan.so.1",
            "/lib/aarch64-linux-gnu/libvulkan.so.1",
        ];

        if LINUX_VULKAN_PATHS.iter().any(|p| Path::new(p).is_file()) {
            return true;
        }

        has_library_in_env_paths("LD_LIBRARY_PATH", "libvulkan.so.1")
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        false
    }
}

#[cfg(any(target_os = "windows", target_os = "linux"))]
fn has_library_in_env_paths(env_var: &str, lib_filename: &str) -> bool {
    let Some(raw_paths) = std::env::var_os(env_var) else {
        return false;
    };

    std::env::split_paths(&raw_paths)
        .map(|dir| dir.join(Path::new(lib_filename)))
        .any(|candidate| candidate.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_hardware_detects_valid_ram_and_cores() {
        let profile = probe_hardware();
        println!("Hardware detectado: {profile:?}");

        assert!(
            profile.total_ram_mb > 0,
            "total_ram_mb debe ser mayor a 0, obtenido: {}",
            profile.total_ram_mb
        );
        assert!(
            profile.physical_cores >= 1,
            "physical_cores debe ser al menos 1, obtenido: {}",
            profile.physical_cores
        );
        assert!(
            profile.logical_cores >= 1,
            "logical_cores debe ser al menos 1, obtenido: {}",
            profile.logical_cores
        );

        let mem = probe_memory_fast();
        assert!(mem.total_ram_mb > 0);
        assert!(mem.available_ram_mb <= mem.total_ram_mb);
    }

    #[test]
    fn parse_nvidia_smi_single_gpu() {
        let stdout = "NVIDIA GeForce RTX 4070, 12282\n";
        let gpus = parse_nvidia_smi_output(stdout);

        assert_eq!(
            gpus,
            vec![GpuInfo {
                name: "NVIDIA GeForce RTX 4070".to_string(),
                vram_mb: 12_282,
                vendor: GpuVendor::Nvidia,
            }]
        );
    }

    #[test]
    fn parse_nvidia_smi_multiple_gpus() {
        let stdout = "\
            NVIDIA GeForce RTX 3090, 24576\r\n\
            Tesla T4, 15360\n";
        let gpus = parse_nvidia_smi_output(stdout);

        assert_eq!(
            gpus,
            vec![
                GpuInfo {
                    name: "NVIDIA GeForce RTX 3090".to_string(),
                    vram_mb: 24_576,
                    vendor: GpuVendor::Nvidia,
                },
                GpuInfo {
                    name: "Tesla T4".to_string(),
                    vram_mb: 15_360,
                    vendor: GpuVendor::Nvidia,
                },
            ]
        );
    }

    #[test]
    fn parse_nvidia_smi_empty_output() {
        assert!(parse_nvidia_smi_output("").is_empty());
        assert!(parse_nvidia_smi_output("   \n\r\n  ").is_empty());
    }

    #[test]
    fn parse_nvidia_smi_malformed_lines_are_ignored() {
        let stdout = "\
            NVIDIA-SMI has failed because it couldn't communicate with the NVIDIA driver.\n\
            RTX 3060, not_a_number\n\
            , 8192\n\
            RTX 4060, \n\
            GPU Extra, 8192, unexpected_column\n\
            NVIDIA RTX A2000, 6144\n";

        let gpus = parse_nvidia_smi_output(stdout);

        assert_eq!(
            gpus,
            vec![GpuInfo {
                name: "NVIDIA RTX A2000".to_string(),
                vram_mb: 6_144,
                vendor: GpuVendor::Nvidia,
            }]
        );
    }

    #[test]
    fn parse_linux_sysfs_detects_amd_vram_and_intel_and_filters_zero_vram_adapters() {
        use std::fs;
        use std::time::{SystemTime, UNIX_EPOCH};

        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let fake_drm = std::env::temp_dir().join(format!(
            "ark_hw_probe_sysfs_{}_{}",
            std::process::id(),
            nanos
        ));

        // card0: GPU dedicada AMD Radeon RX 6600 (0x1002) con 8192 MB en mem_info_vram_total
        let card0_dev = fake_drm.join("card0").join("device");
        fs::create_dir_all(&card0_dev).unwrap();
        fs::write(card0_dev.join("vendor"), "0x1002\n").unwrap();
        fs::write(card0_dev.join("product_name"), "AMD Radeon RX 6600\n").unwrap();
        fs::write(
            card0_dev.join("mem_info_vram_total"),
            format!("{}\n", 8_192u64 * BYTES_PER_MB),
        )
        .unwrap();

        // Conector de salida card0-HDMI-A-1 y nodo renderD128 -> deben ser ignorados
        fs::create_dir_all(fake_drm.join("card0-HDMI-A-1").join("device")).unwrap();
        fs::create_dir_all(fake_drm.join("renderD128").join("device")).unwrap();

        // card1: GPU integrada Intel (0x8086) sin mem_info_vram_total (UMA compartida)
        let card1_dev = fake_drm.join("card1").join("device");
        fs::create_dir_all(&card1_dev).unwrap();
        fs::write(card1_dev.join("vendor"), "0x8086\n").unwrap();
        fs::write(card1_dev.join("device"), "0x46a6\n").unwrap();

        // card2: Adaptador con mem_info_vram_total == 0 -> debe filtrarse por no tener VRAM
        let card2_dev = fake_drm.join("card2").join("device");
        fs::create_dir_all(&card2_dev).unwrap();
        fs::write(card2_dev.join("vendor"), "0x1002\n").unwrap();
        fs::write(card2_dev.join("mem_info_vram_total"), "0\n").unwrap();

        // card3: Adaptador virtual QEMU/bochs (0x1234) sin mem_info_vram_total -> debe filtrarse
        let card3_dev = fake_drm.join("card3").join("device");
        fs::create_dir_all(&card3_dev).unwrap();
        fs::write(card3_dev.join("vendor"), "0x1234\n").unwrap();

        let detected = parse_linux_drm_sysfs(&fake_drm);
        let _ = fs::remove_dir_all(&fake_drm);

        assert_eq!(detected.len(), 2);
        assert_eq!(
            detected[0],
            GpuInfo {
                name: "AMD Radeon RX 6600".to_string(),
                vram_mb: 8_192,
                vendor: GpuVendor::Amd,
            }
        );
        assert_eq!(detected[1].vendor, GpuVendor::Intel);
        assert_eq!(detected[1].name, "Intel Graphics (0x46a6)");
        assert!(detected[1].vram_mb > 0);
    }

    #[test]
    fn normalize_native_adapter_filters_microsoft_basic_render_and_zero_vram() {
        // Filtrar Microsoft Basic Render Driver por flag de software o VendorId 0x1414
        assert_eq!(
            normalize_native_adapter(
                "Microsoft Basic Render Driver",
                0x1414,
                0,
                8_192 * BYTES_PER_MB,
                true,
            ),
            None
        );

        // Filtrar adaptador virtual sin VRAM dedicada ni compartida
        assert_eq!(
            normalize_native_adapter("Virtual Display Adapter", 0x1af4, 0, 0, false),
            None
        );

        // Aceptar AMD dedicada con 4096 MB VRAM
        assert_eq!(
            normalize_native_adapter(
                "AMD Radeon RX 6500 XT",
                0x1002,
                4_096 * BYTES_PER_MB,
                8_192 * BYTES_PER_MB,
                false,
            ),
            Some(GpuInfo {
                name: "AMD Radeon RX 6500 XT".to_string(),
                vram_mb: 4_096,
                vendor: GpuVendor::Amd,
            })
        );
    }
}
