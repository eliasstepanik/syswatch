use sysinfo::{System, ProcessesToUpdate, Disks};
use std::time::Instant;
use serde_json::Value;

#[derive(Clone, Debug, PartialEq)]
pub enum Availability {
    Unknown,
    Available,
    Unavailable,
}

impl Default for Availability {
    fn default() -> Self {
        Availability::Unknown
    }
}

#[derive(Clone, Default)]
pub struct RemoteData {
    pub docker_containers: Vec<DockerInfo>,
    pub docker_status: Availability,
    pub llm_servers: Vec<LlmServerInfo>,
}

pub struct App {
    pub system: System,
    pub cpu_usage: Vec<f32>,
    pub cpu_total: f32,
    pub mem_used: u64,
    pub mem_total: u64,
    pub processes: Vec<ProcessInfo>,
    pub disks: Vec<DiskInfo>,
    pub gpus: Vec<GpuInfo>,
    pub remote: std::sync::Arc<std::sync::Mutex<RemoteData>>,
    pub should_quit: bool,
    last_refresh: Instant,
}

pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub cpu_pct: f32,
    pub mem_pct: f32,
}

pub struct DiskInfo {
    pub name: String,
    pub read_rate: u64,
    pub write_rate: u64,
}

#[derive(Clone, Copy, Debug)]
pub enum GpuVendor {
    Nvidia,
    Amd,
    Unknown,
}

pub struct GpuInfo {
    pub name: String,
    pub utilization: u8,
    pub vram_used_mb: u64,
    pub vram_total_mb: u64,
    pub temperature: u32,
    pub vendor: GpuVendor,
    pub gtt_used_mb: u64,
}

#[derive(Debug, Clone)]
pub struct DockerInfo {
    pub name: String,
    pub image: String,
    pub status: String,
    pub cpu_percent: f64,
    pub mem_used_mb: u64,
    pub mem_limit_mb: u64,
}

#[derive(Debug, Clone)]
pub struct ModelInfo {
    pub name: String,
    pub vram_mb: u64,
    pub size_mb: u64,
    pub gtt_mb: u64,
}

#[derive(Debug, Clone)]
pub struct LlmServerInfo {
    pub name: String,
    pub available: bool,
    pub models: Vec<ModelInfo>,
}

impl App {
    pub fn new() -> Self {
        let system: System = System::new_all();

        App {
            system,
            cpu_usage: Vec::new(),
            cpu_total: 0.0,
            mem_used: 0,
            mem_total: 0,
            processes: Vec::new(),
            disks: Vec::new(),
            gpus: Vec::new(),
            remote: std::sync::Arc::new(std::sync::Mutex::new(RemoteData::default())),
            should_quit: false,
            last_refresh: Instant::now(),
        }
    }

    pub fn refresh(&mut self) {
        self.system.refresh_cpu_all();
        self.system.refresh_memory();
        self.system.refresh_processes(ProcessesToUpdate::All, false);

        // Collect per-core CPU usage
        let cpus: Vec<f32> = self
            .system
            .cpus()
            .iter()
            .map(|cpu| cpu.cpu_usage())
            .collect();
        self.cpu_usage = cpus;

        // Calculate overall CPU usage
        let total_cpu: f32 = self.system.global_cpu_usage();
        self.cpu_total = total_cpu;

        // Memory stats
        let mem_used: u64 = self.system.used_memory();
        let mem_total: u64 = self.system.total_memory();
        self.mem_used = mem_used;
        self.mem_total = mem_total;

        // Collect processes and sort by CPU usage
        let mut procs: Vec<ProcessInfo> = self
            .system
            .processes()
            .iter()
            .map(|(pid, process)| {
                let cpu_pct: f32 = process.cpu_usage();
                let mem_pct: f32 = (process.memory() as f32 / self.mem_total.max(1) as f32) * 100.0;
                let name: String = process.name().to_string_lossy().to_string();
                ProcessInfo {
                    pid: pid.as_u32(),
                    name,
                    cpu_pct,
                    mem_pct,
                }
            })
            .collect();

        procs.sort_by(|a: &ProcessInfo, b: &ProcessInfo| {
            b.cpu_pct.partial_cmp(&a.cpu_pct).unwrap_or(std::cmp::Ordering::Equal)
        });
        self.processes = procs.into_iter().take(10).collect();

        // Collect disk info
         let now: Instant = Instant::now();
         let elapsed_secs: f64 = (now - self.last_refresh).as_secs_f64().max(0.001);
 
         let disks_obj: Disks = Disks::new_with_refreshed_list();
         let disks: Vec<DiskInfo> = disks_obj
             .iter()
             .map(|disk| {
                 let name: String = disk.mount_point().to_string_lossy().to_string();
                 let usage = disk.usage();
                 let read_rate: u64 = (usage.read_bytes as f64 / elapsed_secs) as u64;
                 let write_rate: u64 = (usage.written_bytes as f64 / elapsed_secs) as u64;
                 DiskInfo {
                     name,
                     read_rate,
                     write_rate,
                 }
             })
             .collect();
         self.disks = disks;
          self.last_refresh = now;

         // Refresh GPU info
         self.refresh_gpus();
     }

    fn refresh_gpus(&mut self) {
        self.gpus.clear();

        use nvml_wrapper::enum_wrappers::device::TemperatureSensor;

        if let Ok(nvml) = nvml_wrapper::Nvml::init() {
            if let Ok(device_count) = nvml.device_count() {
                for i in 0..device_count {
                    if let Ok(device) = nvml.device_by_index(i) {
                        let name: String = device.name().unwrap_or_else(|_| "NVIDIA GPU".to_string());
                        let utilization: u8 = device
                            .utilization_rates()
                            .ok()
                            .map(|u| u.gpu as u8)
                            .unwrap_or(0);
                        let memory_info = device.memory_info().ok();
                        let (vram_used_mb, vram_total_mb): (u64, u64) = if let Some(mem) = memory_info {
                            (mem.used / (1024 * 1024), mem.total / (1024 * 1024))
                        } else {
                            (0, 0)
                        };
                        let temperature: u32 = device
                            .temperature(TemperatureSensor::Gpu)
                            .ok()
                            .unwrap_or(0);

                        self.gpus.push(GpuInfo {
                            name,
                            utilization,
                            vram_used_mb,
                            vram_total_mb,
                            temperature,
                            vendor: GpuVendor::Nvidia,
                            gtt_used_mb: 0,
                        });
                    }
                }
            }
        }

        #[cfg(target_os = "linux")]
        {
            self.refresh_amd_gpus();
        }

        #[cfg(target_os = "windows")]
        {
            self.refresh_amd_gpus_windows();
        }
    }

    #[cfg(target_os = "linux")]
    fn refresh_amd_gpus(&mut self) {
        use std::fs;
        use std::path::Path;

        let drm_path: &str = "/sys/class/drm";
        if !Path::new(drm_path).exists() {
            return;
        }

        if let Ok(entries) = fs::read_dir(drm_path) {
            for entry in entries.flatten() {
                let path: std::path::PathBuf = entry.path();
                if let Some(name) = path.file_name() {
                    let name_lossy: std::borrow::Cow<str> = name.to_string_lossy();
                    let name_str: &str = name_lossy.as_ref();
                    if name_str.starts_with("card") && !name_str.contains("-") {
                        let device_path: std::path::PathBuf = path.join("device");
                        if device_path.exists() {
                            if let Some(gpu_info) = self.read_amd_gpu_info(&device_path) {
                                self.gpus.push(gpu_info);
                            }
                        }
                    }
                }
            }
        }
    }

    #[cfg(target_os = "linux")]
    fn read_amd_gpu_info(&self, device_path: &std::path::Path) -> Option<GpuInfo> {
        use std::fs;

        let product_name_path: std::path::PathBuf = device_path.join("product_name");
        let name: String = fs::read_to_string(&product_name_path)
            .ok()
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| "AMD GPU".to_string());

        let hwmon_path: std::path::PathBuf = device_path.join("hwmon");
        let hwmon_dir: Option<std::path::PathBuf> = fs::read_dir(&hwmon_path)
            .ok()
            .and_then(|mut entries| entries.next())
            .and_then(|entry| entry.ok())
            .map(|entry| entry.path());

        let temperature: u32 = if let Some(hwmon) = &hwmon_dir {
            let temp_path: std::path::PathBuf = hwmon.join("temp1_input");
            fs::read_to_string(&temp_path)
                .ok()
                .and_then(|s| s.trim().parse::<u32>().ok())
                .map(|t| t / 1000)
                .unwrap_or(0)
        } else {
            0
        };

        let gpu_busy_path: std::path::PathBuf = device_path.join("gpu_busy_percent");
        let utilization: u8 = fs::read_to_string(&gpu_busy_path)
            .ok()
            .and_then(|s| s.trim().parse::<u8>().ok())
            .unwrap_or(0);

        let vram_used_path: std::path::PathBuf = device_path.join("mem_info_vram_used");
        let vram_total_path: std::path::PathBuf = device_path.join("mem_info_vram_total");

        let vram_used_mb: u64 = fs::read_to_string(&vram_used_path)
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok())
            .map(|b| b / (1024 * 1024))
            .unwrap_or(0);

        let vram_total_mb: u64 = fs::read_to_string(&vram_total_path)
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok())
            .map(|b| b / (1024 * 1024))
            .unwrap_or(0);

        let gtt_used_path: std::path::PathBuf = device_path.join("mem_info_gtt_used");
        let gtt_used_mb: u64 = fs::read_to_string(&gtt_used_path)
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok())
            .map(|b| b / (1024 * 1024))
            .unwrap_or(0);

        Some(GpuInfo {
            name,
            utilization,
            vram_used_mb,
            vram_total_mb,
            temperature,
            vendor: GpuVendor::Amd,
            gtt_used_mb,
        })
    }

    #[cfg(not(target_os = "linux"))]
    fn refresh_amd_gpus(&mut self) {}

    #[cfg(target_os = "windows")]
    fn refresh_amd_gpus_windows(&mut self) {
        use std::process::Command;

        let output: std::process::Output = match Command::new("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "Get-WmiObject Win32_VideoController | Select-Object Name,AdapterRAM | ConvertTo-Json",
            ])
            .output()
        {
            Ok(o) => o,
            Err(_) => return,
        };

        let stdout: &str = match std::str::from_utf8(&output.stdout) {
            Ok(s) => s,
            Err(_) => return,
        };

        let json_str: String = stdout.trim().to_string();
        let value: serde_json::Value = match serde_json::from_str(&json_str) {
            Ok(v) => v,
            Err(_) => return,
        };

        let entries: Vec<serde_json::Value> = if value.is_array() {
            value.as_array().cloned().unwrap_or_default()
        } else {
            vec![value]
        };

        for entry in entries {
            let name: String = entry["Name"]
                .as_str()
                .unwrap_or("")
                .to_string();

            let name_lower: String = name.to_lowercase();
            if !name_lower.contains("amd") && !name_lower.contains("radeon") {
                continue;
            }

            let vram_total_mb: u64 = entry["AdapterRAM"]
                .as_u64()
                .unwrap_or(0)
                .saturating_div(1024 * 1024);

            self.gpus.push(GpuInfo {
                name,
                utilization: 0,
                vram_used_mb: 0,
                vram_total_mb,
                temperature: 0,
                vendor: GpuVendor::Amd,
                gtt_used_mb: 0,
            });
        }
    }
}

#[cfg(unix)]
fn docker_request_unix(path: &str) -> Option<String> {
    use std::io::{Read, Write};
    use std::os::unix::net::UnixStream;

    let mut stream: UnixStream = UnixStream::connect("/var/run/docker.sock").ok()?;
    stream.set_read_timeout(Some(std::time::Duration::from_millis(500))).ok()?;
    stream.set_write_timeout(Some(std::time::Duration::from_millis(500))).ok()?;

    let request: String = format!(
        "GET {} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        path
    );
    stream.write_all(request.as_bytes()).ok()?;

    let mut response: String = String::new();
    stream.read_to_string(&mut response).ok()?;

    // Split headers from body
    let body: &str = response.split("\r\n\r\n").nth(1)?;

    // Handle chunked transfer encoding (Docker API uses it)
    let decoded: String = decode_chunked(body);
    Some(decoded)
}

#[cfg(windows)]
fn docker_request_windows(path: &str) -> Option<String> {
    use std::io::{Read, Write};
    use std::fs::OpenOptions;

    // Windows named pipes are accessible as files
    let mut pipe = OpenOptions::new()
        .read(true)
        .write(true)
        .open("\\\\.\\pipe\\docker_engine")
        .ok()?;

    let request: String = format!(
        "GET {} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        path
    );
    pipe.write_all(request.as_bytes()).ok()?;

    let mut response: String = String::new();
    pipe.read_to_string(&mut response).ok()?;

    let body: &str = response.split("\r\n\r\n").nth(1)?;
    let decoded: String = decode_chunked(body);
    Some(decoded)
}

fn decode_chunked(body: &str) -> String {
    // If not chunked (no hex size prefix), return as-is
    // Chunked format: <hex_size>\r\n<data>\r\n<hex_size>\r\n<data>\r\n0\r\n\r\n
    let mut result: String = String::new();
    let mut remaining: &str = body;

    loop {
        // Find the chunk size line
        let newline_pos: usize = match remaining.find("\r\n") {
            Some(pos) => pos,
            None => break,
        };
        let size_str: &str = &remaining[..newline_pos];
        let chunk_size: usize = match usize::from_str_radix(size_str.trim(), 16) {
            Ok(s) => s,
            Err(_) => {
                // Not chunked encoding, return body as-is
                return body.to_string();
            }
        };
        if chunk_size == 0 {
            break;
        }
        remaining = &remaining[newline_pos + 2..];
        if remaining.len() < chunk_size {
            break;
        }
        result.push_str(&remaining[..chunk_size]);
        remaining = &remaining[chunk_size..];
        if remaining.starts_with("\r\n") {
            remaining = &remaining[2..];
        }
    }

    if result.is_empty() {
        body.to_string() // fallback: return raw body
    } else {
        result
    }
}

fn docker_request(path: &str) -> Option<String> {
    // Try platform-native socket/pipe first
    #[cfg(unix)]
    if let Some(body) = docker_request_unix(path) {
        return Some(body);
    }

    #[cfg(windows)]
    if let Some(body) = docker_request_windows(path) {
        return Some(body);
    }

    // Fall back to TCP
    let url: String = format!("http://localhost:2375{}", path);
    ureq::get(&url)
        .timeout(std::time::Duration::from_millis(500))
        .call()
        .ok()
        .and_then(|resp| resp.into_string().ok())
}

pub fn fetch_docker_data() -> (Availability, Vec<DockerInfo>) {
    let mut docker_containers: Vec<DockerInfo> = Vec::new();

    // Try to get list of containers
    let containers_response: Option<String> = docker_request("/containers/json?all=true");

    let containers_json: Value = match containers_response {
        Some(json_str) => {
            match serde_json::from_str::<Value>(&json_str) {
                Ok(val) => val,
                Err(_) => {
                    return (Availability::Unavailable, docker_containers);
                }
            }
        }
        None => {
            return (Availability::Unavailable, docker_containers);
        }
    };

    let containers_array: &Vec<Value> = match containers_json.as_array() {
        Some(arr) => arr,
        None => {
            return (Availability::Unavailable, docker_containers);
        }
    };

    for container in containers_array {
        let id: String = container
            .get("Id")
            .and_then(|v| v.as_str())
            .map(|s| s.chars().take(12).collect())
            .unwrap_or_else(|| "unknown".to_string());

        let names: Vec<String> = container
            .get("Names")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|n| n.as_str())
                    .map(|s| s.trim_start_matches('/').to_string())
                    .collect()
            })
            .unwrap_or_default();

        let name: String = names.first().cloned().unwrap_or_else(|| id.clone());

        let image: String = container
            .get("Image")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
            .to_string();

        let status: String = container
            .get("State")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
            .to_string();

        let mut cpu_percent: f64 = 0.0;
        let mut mem_used_mb: u64 = 0;
        let mut mem_limit_mb: u64 = 0;

        // Only fetch stats for running containers
        if status == "running" {
            let stats_path: String = format!("/containers/{}/stats?stream=false", id);
            if let Some(stats_str) = docker_request(&stats_path) {
                if let Ok(stats_json) = serde_json::from_str::<Value>(&stats_str) {
                    // Parse CPU percentage
                    if let (Some(cpu_stats), Some(precpu_stats)) = (
                        stats_json.get("cpu_stats"),
                        stats_json.get("precpu_stats"),
                    ) {
                        let cpu_delta: u64 = cpu_stats
                            .get("cpu_usage")
                            .and_then(|cu| cu.get("total_usage"))
                            .and_then(|v| v.as_u64())
                            .unwrap_or(0)
                            - precpu_stats
                                .get("cpu_usage")
                                .and_then(|cu| cu.get("total_usage"))
                                .and_then(|v| v.as_u64())
                                .unwrap_or(0);

                        let system_delta: u64 = cpu_stats
                            .get("system_cpu_usage")
                            .and_then(|v| v.as_u64())
                            .unwrap_or(0)
                            - precpu_stats
                                .get("system_cpu_usage")
                                .and_then(|v| v.as_u64())
                                .unwrap_or(0);

                        let num_cpus: u64 = cpu_stats
                            .get("online_cpus")
                            .and_then(|v| v.as_u64())
                            .unwrap_or(1);

                        if system_delta > 0 {
                            cpu_percent = (cpu_delta as f64 / system_delta as f64) * num_cpus as f64 * 100.0;
                        }
                    }

                    // Parse memory usage
                    if let Some(memory_stats) = stats_json.get("memory_stats") {
                        let mem_used_bytes: u64 = memory_stats
                            .get("usage")
                            .and_then(|v| v.as_u64())
                            .unwrap_or(0);
                        let mem_limit_bytes: u64 = memory_stats
                            .get("limit")
                            .and_then(|v| v.as_u64())
                            .unwrap_or(0);

                        mem_used_mb = mem_used_bytes / (1024 * 1024);
                        mem_limit_mb = mem_limit_bytes / (1024 * 1024);
                    }
                }
            }
        }

        docker_containers.push(DockerInfo {
            name,
            image,
            status,
            cpu_percent,
            mem_used_mb,
            mem_limit_mb,
        });
    }

    (Availability::Available, docker_containers)
}

pub fn fetch_llm_data() -> Vec<LlmServerInfo> {
    let mut ollama_info: LlmServerInfo = LlmServerInfo {
        name: "Ollama".to_string(),
        available: false,
        models: Vec::new(),
    };

    let mut llamacpp_info: LlmServerInfo = LlmServerInfo {
        name: "llama.cpp".to_string(),
        available: false,
        models: Vec::new(),
    };

    // Refresh Ollama (port 11434)
    let ollama_ps_url: &str = "http://localhost:11434/api/ps";
    if let Ok(response) = ureq::get(ollama_ps_url).timeout(std::time::Duration::from_millis(500)).call() {
        if let Ok(body) = response.into_string() {
            if let Ok(json) = serde_json::from_str::<Value>(&body) {
                if let Some(models_array) = json.get("models").and_then(|v| v.as_array()) {
                    ollama_info.available = true;
                    for model in models_array {
                        let name: String = model
                            .get("name")
                            .and_then(|v| v.as_str())
                            .unwrap_or("unknown")
                            .to_string();
                        let vram_mb: u64 = model
                            .get("size_vram")
                            .and_then(|v| v.as_u64())
                            .unwrap_or(0)
                            / (1024 * 1024);
                        let size_mb: u64 = model
                            .get("size")
                            .and_then(|v| v.as_u64())
                            .unwrap_or(0)
                            / (1024 * 1024);
                        ollama_info.models.push(ModelInfo {
                            name,
                            vram_mb,
                            size_mb,
                            gtt_mb: 0,
                        });
                    }
                }
            }
        }
    } else {
        // Try fallback endpoint: /api/tags
        let ollama_tags_url: &str = "http://localhost:11434/api/tags";
        if let Ok(response) = ureq::get(ollama_tags_url).timeout(std::time::Duration::from_millis(500)).call() {
            if let Ok(body) = response.into_string() {
                if let Ok(json) = serde_json::from_str::<Value>(&body) {
                    if let Some(models_array) = json.get("models").and_then(|v| v.as_array()) {
                        ollama_info.available = true;
                        for model in models_array {
                            let name: String = model
                                .get("name")
                                .and_then(|v| v.as_str())
                                .unwrap_or("unknown")
                                .to_string();
                            let size_mb: u64 = model
                                .get("size")
                                .and_then(|v| v.as_u64())
                                .unwrap_or(0)
                                / (1024 * 1024);
                            ollama_info.models.push(ModelInfo {
                                name,
                                vram_mb: 0,
                                size_mb,
                                gtt_mb: 0,
                            });
                        }
                    }
                }
            }
        }
    }

    // Refresh llama.cpp server (port 8081)
    let llamacpp_health_url: &str = "http://localhost:8081/health";
    if let Ok(response) = ureq::get(llamacpp_health_url).timeout(std::time::Duration::from_millis(500)).call() {
        if response.status() == 200 {
            if let Ok(body) = response.into_string() {
                if let Ok(json) = serde_json::from_str::<Value>(&body) {
                    if let Some(status) = json.get("status").and_then(|v| v.as_str()) {
                        if status == "ok" {
                            llamacpp_info.available = true;

                            // Fetch models list
                            let llamacpp_models_url: &str = "http://localhost:8081/v1/models";
                            if let Ok(models_response) = ureq::get(llamacpp_models_url).timeout(std::time::Duration::from_millis(500)).call() {
                                if let Ok(models_body) = models_response.into_string() {
                                    if let Ok(models_json) = serde_json::from_str::<Value>(&models_body) {
                                        if let Some(data_array) = models_json.get("data").and_then(|v| v.as_array()) {
                                             // Read GPU VRAM and GTT from sysfs (llama.cpp API has no VRAM endpoint)
                                             #[cfg(target_os = "linux")]
                                             let gpu_vram_mb: u64 = std::fs::read_to_string(
                                                 "/sys/class/drm/card1/device/mem_info_vram_used"
                                             )
                                             .ok()
                                             .and_then(|s| s.trim().parse::<u64>().ok())
                                             .map(|b| b / (1024 * 1024))
                                             .unwrap_or(0);
                                             #[cfg(not(target_os = "linux"))]
                                             let gpu_vram_mb: u64 = 0;

                                             #[cfg(target_os = "linux")]
                                             let gpu_gtt_mb: u64 = std::fs::read_to_string(
                                                 "/sys/class/drm/card1/device/mem_info_gtt_used"
                                             )
                                             .ok()
                                             .and_then(|s| s.trim().parse::<u64>().ok())
                                             .map(|b| b / (1024 * 1024))
                                             .unwrap_or(0);
                                             #[cfg(not(target_os = "linux"))]
                                             let gpu_gtt_mb: u64 = 0;

                                              for (idx, model) in data_array.iter().enumerate() {
                                                  let name: String = model
                                                      .get("id")
                                                      .and_then(|v| v.as_str())
                                                      .unwrap_or("unknown")
                                                      .to_string();
                                                  // Assign VRAM and GTT to first model only (single GPU consumer)
                                                  let vram_mb: u64 = if idx == 0 { gpu_vram_mb } else { 0 };
                                                  let gtt_mb: u64 = if idx == 0 { gpu_gtt_mb } else { 0 };
                                                  llamacpp_info.models.push(ModelInfo {
                                                      name,
                                                      vram_mb,
                                                      size_mb: 0,
                                                      gtt_mb,
                                                  });
                                              }
                                          }
                                     }
                                 }
                             }
                         }
                     }
                 }
             }
         }
     }

    vec![ollama_info, llamacpp_info]
}
