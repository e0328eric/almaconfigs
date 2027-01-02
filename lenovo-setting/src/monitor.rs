//! Read-only system information: temperatures, fans, GPU and battery.

use std::process::{Command, Stdio};

use crate::sysfs::Sysfs;

#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub profile: Option<String>,
    pub cpu_temp: Option<f64>,
    pub cpu_mhz: Option<u64>,
    pub fans: Vec<u32>,
    pub gpu: Gpu,
    pub battery: Option<Battery>,
    pub on_ac: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Gpu {
    #[default]
    Absent,
    /// Runtime-suspended. Querying it would wake it up, so we do not.
    Asleep,
    /// Present, but `nvidia-smi` gave no usable answer.
    Unknown,
    Active {
        temp: Option<f64>,
        watts: Option<f64>,
        watt_limit: Option<f64>,
        mhz: Option<f64>,
        busy: Option<f64>,
        vram_used: Option<f64>,
        vram_total: Option<f64>,
        /// Whether `nvidia-powerd` runs. Without it the GPU stays at its
        /// lowest power limit.
        dynamic_boost: bool,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Battery {
    pub percent: u32,
    pub status: String,
    pub watts: Option<f64>,
    pub cycles: Option<u32>,
    /// Full capacity relative to the design capacity, in percent.
    pub health: Option<f64>,
}

pub struct Model {
    pub name: String,
    pub bios: String,
}

pub fn model(sys: &Sysfs) -> Model {
    let dmi = |file: &str| {
        sys.read(&format!("/sys/class/dmi/id/{file}"))
            .unwrap_or_else(|| "unknown".into())
    };
    Model {
        name: dmi("product_version"),
        bios: dmi("bios_version"),
    }
}

pub fn snapshot(sys: &Sysfs) -> Snapshot {
    Snapshot {
        profile: sys.read("/sys/firmware/acpi/platform_profile"),
        cpu_temp: cpu_temp(sys),
        cpu_mhz: cpu_mhz(sys),
        fans: fans(sys),
        gpu: gpu(sys),
        battery: battery(sys),
        on_ac: on_ac(sys),
    }
}

fn hwmon_dirs(sys: &Sysfs) -> Vec<String> {
    sys.children("/sys/class/hwmon")
        .into_iter()
        .map(|name| format!("/sys/class/hwmon/{name}"))
        .collect()
}

fn cpu_temp(sys: &Sysfs) -> Option<f64> {
    let dir = hwmon_dirs(sys).into_iter().find(|dir| {
        matches!(
            sys.read(&format!("{dir}/name")).as_deref(),
            Some("coretemp" | "k10temp")
        )
    })?;
    Some(sys.read_num::<f64>(&format!("{dir}/temp1_input"))? / 1000.0)
}

/// Clock of the fastest core right now.
fn cpu_mhz(sys: &Sysfs) -> Option<u64> {
    const DIR: &str = "/sys/devices/system/cpu";
    sys.children(DIR)
        .iter()
        .filter_map(|cpu| sys.read_num::<u64>(&format!("{DIR}/{cpu}/cpufreq/scaling_cur_freq")))
        .max()
        .map(|khz| khz / 1000)
}

fn fans(sys: &Sysfs) -> Vec<u32> {
    hwmon_dirs(sys)
        .iter()
        .flat_map(|dir| {
            sys.children(dir)
                .into_iter()
                .filter(|file| file.starts_with("fan") && file.ends_with("_input"))
                .filter_map(|file| sys.read_num(&format!("{dir}/{file}")))
                .collect::<Vec<u32>>()
        })
        .collect()
}

fn battery(sys: &Sysfs) -> Option<Battery> {
    const DIR: &str = "/sys/class/power_supply";
    let dir = sys
        .children(DIR)
        .into_iter()
        .map(|name| format!("{DIR}/{name}"))
        .find(|dir| sys.read(&format!("{dir}/type")).as_deref() == Some("Battery"))?;
    let num = |file: &str| sys.read_num::<f64>(&format!("{dir}/{file}"));
    let health = num("energy_full")
        .zip(num("energy_full_design"))
        .filter(|(_, design)| *design > 0.0)
        .map(|(full, design)| full / design * 100.0);
    Some(Battery {
        percent: sys.read_num(&format!("{dir}/capacity"))?,
        status: sys.read(&format!("{dir}/status"))?,
        watts: num("power_now").map(|uw| uw / 1e6),
        cycles: sys.read_num(&format!("{dir}/cycle_count")),
        health,
    })
}

fn on_ac(sys: &Sysfs) -> Option<bool> {
    const DIR: &str = "/sys/class/power_supply";
    let name = sys
        .children(DIR)
        .into_iter()
        .find(|name| sys.read(&format!("{DIR}/{name}/type")).as_deref() == Some("Mains"))?;
    Some(sys.read(&format!("{DIR}/{name}/online"))? == "1")
}

fn gpu(sys: &Sysfs) -> Gpu {
    const DIR: &str = "/sys/bus/pci/drivers/nvidia";
    let Some(device) = sys
        .children(DIR)
        .into_iter()
        .find(|name| name.contains(':'))
    else {
        return Gpu::Absent;
    };
    if sys
        .read(&format!("{DIR}/{device}/power/runtime_status"))
        .as_deref()
        == Some("suspended")
    {
        return Gpu::Asleep;
    }
    let output = Command::new("nvidia-smi")
        .args([
            "--query-gpu=temperature.gpu,power.draw,enforced.power.limit,clocks.gr,utilization.gpu,memory.used,memory.total",
            "--format=csv,noheader,nounits",
        ])
        .stderr(Stdio::null())
        .output();
    match output {
        Ok(out) if out.status.success() => {
            parse_gpu(&String::from_utf8_lossy(&out.stdout), powerd_running(sys))
        }
        _ => Gpu::Unknown,
    }
}

fn parse_gpu(csv: &str, dynamic_boost: bool) -> Gpu {
    let Some(line) = csv.lines().next() else {
        return Gpu::Unknown;
    };
    // Unsupported fields read "[N/A]" and become None.
    let fields: Vec<Option<f64>> = line.split(',').map(|f| f.trim().parse().ok()).collect();
    let [temp, watts, watt_limit, mhz, busy, vram_used, vram_total] = fields[..] else {
        return Gpu::Unknown;
    };
    Gpu::Active {
        temp,
        watts,
        watt_limit,
        mhz,
        busy,
        vram_used,
        vram_total,
        dynamic_boost,
    }
}

fn powerd_running(sys: &Sysfs) -> bool {
    sys.children("/proc")
        .iter()
        .filter(|name| name.bytes().all(|b| b.is_ascii_digit()))
        .any(|pid| sys.read(&format!("/proc/{pid}/comm")).as_deref() == Some("nvidia-powerd"))
}

impl Snapshot {
    /// Label and text for each line of the monitor, shared by CLI and TUI.
    pub fn lines(&self) -> Vec<(&'static str, String)> {
        let mut lines = Vec::new();

        let cpu = [
            self.cpu_temp.map(|t| format!("{t:.0}°C")),
            self.cpu_mhz.map(|m| format!("{m} MHz peak core")),
        ];
        push_joined(&mut lines, "CPU", cpu);

        match &self.gpu {
            Gpu::Absent => {}
            Gpu::Asleep => lines.push(("GPU", "asleep".into())),
            Gpu::Unknown => lines.push(("GPU", "no answer from nvidia-smi".into())),
            Gpu::Active {
                temp,
                watts,
                watt_limit,
                mhz,
                busy,
                vram_used,
                vram_total,
                dynamic_boost,
            } => {
                let gpu = [
                    temp.map(|t| format!("{t:.0}°C")),
                    mhz.map(|m| format!("{m:.0} MHz")),
                    busy.map(|b| format!("{b:.0}% busy")),
                ];
                push_joined(&mut lines, "GPU", gpu);
                if let (Some(now), Some(limit)) = (watts, watt_limit) {
                    lines.push(("GPU power", format!("{now:.0} / {limit:.0} W")));
                }
                if let (Some(used), Some(total)) = (vram_used, vram_total) {
                    lines.push(("VRAM", format!("{used:.0} / {total:.0} MiB")));
                }
                let boost = if *dynamic_boost {
                    "on"
                } else {
                    "off (nvidia-powerd is not running)"
                };
                lines.push(("Dynamic Boost", boost.into()));
            }
        }

        if !self.fans.is_empty() {
            let fans: Vec<String> = self.fans.iter().map(|rpm| format!("{rpm} RPM")).collect();
            lines.push(("Fan", fans.join(", ")));
        }

        if let Some(battery) = &self.battery {
            let watts = battery.watts.filter(|w| *w > 0.0);
            let state = [
                Some(format!("{}%", battery.percent)),
                Some(battery.status.to_lowercase()),
                watts.map(|w| format!("{w:.1} W")),
            ];
            push_joined(&mut lines, "Battery", state);
            let wear = [
                battery.health.map(|h| format!("{h:.0}% of design")),
                battery.cycles.map(|c| format!("{c} cycles")),
            ];
            push_joined(&mut lines, "Battery health", wear);
        }

        if let Some(on_ac) = self.on_ac {
            let text = if on_ac { "connected" } else { "unplugged" };
            lines.push(("AC adapter", text.into()));
        }
        lines
    }
}

fn push_joined<const N: usize>(
    lines: &mut Vec<(&'static str, String)>,
    label: &'static str,
    parts: [Option<String>; N],
) {
    let parts: Vec<String> = parts.into_iter().flatten().collect();
    if !parts.is_empty() {
        lines.push((label, parts.join(", ")));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nvidia_smi_output_with_missing_fields() {
        let gpu = parse_gpu("49, 3.19, 90.00, 210, [N/A], 417, 8188\n", true);
        assert_eq!(
            gpu,
            Gpu::Active {
                temp: Some(49.0),
                watts: Some(3.19),
                watt_limit: Some(90.0),
                mhz: Some(210.0),
                busy: None,
                vram_used: Some(417.0),
                vram_total: Some(8188.0),
                dynamic_boost: true,
            }
        );
        assert_eq!(parse_gpu("", true), Gpu::Unknown);
        assert_eq!(parse_gpu("garbage", true), Gpu::Unknown);
    }
}
