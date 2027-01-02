//! The adjustable settings of the laptop, independent of CLI and TUI.

use std::collections::HashSet;
use std::thread::sleep;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};

use crate::keyboard::{self, Keyboard};
use crate::sysfs::Sysfs;

const PROFILE: &str = "/sys/firmware/acpi/platform_profile";
const PROFILE_CHOICES: &str = "/sys/firmware/acpi/platform_profile_choices";

/// Firmware tunables that are safe to expose. Others the driver may offer,
/// such as `dgpu_enable`, are deliberately left out.
const LIMITS: &[Limit] = &[
    Limit::new("cpu-pl1", "ppt_pl1_spl", "CPU sustained power", "W"),
    Limit::new("cpu-pl2", "ppt_pl2_sppt", "CPU boost power", "W"),
    Limit::new("cpu-tau", "ppt_pl1_tau", "CPU boost duration", "s"),
    Limit::new(
        "cpu-cross-load",
        "ppt_cpu_cl",
        "CPU power under GPU load",
        "W",
    ),
    Limit::new("cpu-temp", "cpu_temp", "CPU temperature limit", "°C"),
    Limit::new("gpu-ctgp", "gpu_nv_ctgp", "GPU base power (cTGP)", "W"),
    Limit::new("gpu-boost", "gpu_nv_ppab", "GPU dynamic boost", "W"),
    Limit::new(
        "gpu-ac-offset",
        "gpu_nv_ac_offset",
        "GPU AC power offset",
        "W",
    ),
    Limit::new("gpu-temp", "gpu_temp", "GPU temperature limit", "°C"),
];

struct Limit {
    id: &'static str,
    attr: &'static str,
    label: &'static str,
    unit: &'static str,
}

impl Limit {
    const fn new(
        id: &'static str,
        attr: &'static str,
        label: &'static str,
        unit: &'static str,
    ) -> Self {
        Self {
            id,
            attr,
            label,
            unit,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Choice(Vec<String>),
    Range {
        min: i64,
        max: i64,
        default: Option<i64>,
        unit: &'static str,
    },
}

#[derive(Clone, Debug)]
pub struct Control {
    pub id: &'static str,
    pub label: &'static str,
    pub group: &'static str,
    pub help: &'static str,
    pub kind: Kind,
    /// `None` when the value cannot be read, usually for lack of root.
    pub value: Option<String>,
    /// The firmware only accepts changes while the `custom` profile is active.
    pub custom_only: bool,
}

impl Control {
    /// Checks `value` and returns it in canonical form.
    pub fn parse(&self, value: &str) -> Result<String> {
        match &self.kind {
            Kind::Choice(choices) => {
                let wanted = value.to_lowercase();
                if choices.contains(&wanted) {
                    return Ok(wanted);
                }
                bail!(
                    "{}: '{value}' is not one of {}",
                    self.id,
                    choices.join(", ")
                )
            }
            Kind::Range { min, max, unit, .. } => {
                let number: i64 = value
                    .parse()
                    .map_err(|_| anyhow!("{}: '{value}' is not a whole number", self.id))?;
                if number < *min || number > *max {
                    bail!("{}: {number}{unit} is outside {min}-{max}{unit}", self.id);
                }
                Ok(number.to_string())
            }
        }
    }

    /// Human-readable list of accepted values.
    pub fn allowed(&self) -> String {
        match &self.kind {
            Kind::Choice(choices) => choices.join(" | "),
            Kind::Range {
                min,
                max,
                default,
                unit,
            } => {
                let default = default.map_or(String::new(), |d| format!(", default {d}{unit}"));
                format!("{min}-{max}{unit}{default}")
            }
        }
    }

    pub fn unit(&self) -> &'static str {
        match self.kind {
            Kind::Range { unit, .. } => unit,
            Kind::Choice(_) => "",
        }
    }
}

/// A validated change, ready to be written.
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub id: &'static str,
    pub value: String,
}

#[derive(Clone, Debug)]
pub struct Device {
    pub sys: Sysfs,
}

impl Device {
    pub fn new(sys: Sysfs) -> Self {
        Self { sys }
    }

    pub fn profile(&self) -> Option<String> {
        self.sys.read(PROFILE)
    }

    /// Every setting this machine supports, with its current value.
    pub fn controls(&self) -> Vec<Control> {
        let mut controls = Vec::new();
        controls.extend(self.profile_control());
        controls.extend(self.battery_control());
        controls.extend(self.switch_controls());
        controls.extend(self.keyboard_controls());
        controls.extend(self.limit_controls());
        controls
    }

    fn profile_control(&self) -> Option<Control> {
        let choices = self.sys.read(PROFILE_CHOICES)?;
        Some(Control {
            id: "profile",
            label: "Performance profile",
            group: "Power",
            help: "Same as Fn+Q. 'custom' unlocks the power limits below.",
            kind: Kind::Choice(choices.split_whitespace().map(str::to_owned).collect()),
            value: self.profile(),
            custom_only: false,
        })
    }

    fn battery_control(&self) -> Option<Control> {
        let text = self.sys.read(&self.charge_types_path()?)?;
        Some(Control {
            id: "battery",
            label: "Battery charging",
            group: "Power",
            help: "long-life stops charging early to slow battery wear. fast charges at full speed.",
            kind: Kind::Choice(charge_types(&text).map(charge_type_id).collect()),
            value: current_charge_type(&text).map(charge_type_id),
            custom_only: false,
        })
    }

    fn switch_controls(&self) -> Vec<Control> {
        let Some(dir) = self.ideapad_dir() else {
            return Vec::new();
        };
        let switch = |id, attr: &str, label, group, help| {
            let value = self.sys.read(&format!("{dir}/{attr}"))?;
            Some(Control {
                id,
                label,
                group,
                help,
                kind: on_off(),
                value: Some(if value == "0" { "off" } else { "on" }.to_owned()),
                custom_only: false,
            })
        };
        [
            switch(
                "usb-charging",
                "usb_charging",
                "USB charging when off",
                "Power",
                "Lets the always-on USB port charge devices while the laptop is off.",
            ),
            switch(
                "fn-lock",
                "fn_lock",
                "Fn lock",
                "Keyboard",
                "Same as Fn+Esc. Swaps the hotkey and F1-F12 roles of the top row.",
            ),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    fn keyboard_controls(&self) -> Vec<Control> {
        if keyboard::find(&self.sys).is_none() {
            return Vec::new();
        }
        // Reading needs root. Without it the values are simply unknown.
        let keyboard = Keyboard::open(&self.sys).ok();
        let read = |f: fn(&Keyboard) -> Result<String>| keyboard.as_ref().and_then(|k| f(k).ok());
        let control = |id, label, help, kind, value| Control {
            id,
            label,
            group: "Keyboard",
            help,
            kind,
            value,
            custom_only: false,
        };
        let range = |max: u8| Kind::Range {
            min: 0,
            max: max.into(),
            default: None,
            unit: "",
        };
        vec![
            control(
                "kbd-brightness",
                "Backlight brightness",
                "0 turns the keyboard backlight off.",
                range(keyboard::MAX_BRIGHTNESS),
                read(|k| Ok(k.brightness()?.to_string())),
            ),
            control(
                "kbd-profile",
                "Backlight profile",
                "Lighting profile stored in the keyboard. Same as Fn+Space.",
                range(keyboard::MAX_PROFILE),
                read(|k| Ok(k.profile()?.to_string())),
            ),
            control(
                "logo",
                "Lid logo light",
                "The illuminated logo on the lid.",
                on_off(),
                read(|k| Ok(if k.logo()? { "on" } else { "off" }.to_owned())),
            ),
        ]
    }

    fn limit_controls(&self) -> Vec<Control> {
        let Some(dir) = self.limits_dir() else {
            return Vec::new();
        };
        LIMITS
            .iter()
            .filter_map(|limit| {
                let num = |file: &str| {
                    self.sys
                        .read_num::<i64>(&format!("{dir}/{}/{file}", limit.attr))
                };
                Some(Control {
                    id: limit.id,
                    label: limit.label,
                    group: "Limits (custom profile only)",
                    help: "Takes effect only in the 'custom' profile. Switching profiles discards it.",
                    kind: Kind::Range {
                        min: num("min_value")?,
                        max: num("max_value")?,
                        default: num("default_value"),
                        unit: limit.unit,
                    },
                    value: num("current_value").map(|v| v.to_string()),
                    custom_only: true,
                })
            })
            .collect()
    }

    /// Validates a batch of `(id, value)` pairs without changing anything.
    ///
    /// The profile comes first in the result because the firmware rejects
    /// limits until `custom` is active.
    pub fn plan(&self, pairs: &[(String, String)]) -> Result<Vec<Change>> {
        let controls = self.controls();
        let mut seen = HashSet::new();
        let mut changes = Vec::new();
        let mut needs_custom = Vec::new();

        for (id, value) in pairs {
            let control = controls
                .iter()
                .find(|c| c.id == id)
                .with_context(|| format!("unknown or unsupported setting '{id}'"))?;
            if !seen.insert(control.id) {
                bail!("'{id}' is given more than once");
            }
            if control.custom_only {
                needs_custom.push(control.id);
            }
            changes.push(Change {
                id: control.id,
                value: control.parse(value)?,
            });
        }

        // The value a setting will have once the whole batch is written.
        let after = |id: &str| {
            changes
                .iter()
                .find(|c| c.id == id)
                .map(|c| c.value.clone())
                .or_else(|| controls.iter().find(|c| c.id == id)?.value.clone())
        };

        if !needs_custom.is_empty() && after("profile").as_deref() != Some("custom") {
            bail!(
                "{} can only be changed in the custom profile; add profile=custom",
                needs_custom.join(", ")
            );
        }
        if !needs_custom.is_empty() {
            let watts = |id| after(id).and_then(|v| v.parse::<i64>().ok());
            if let (Some(pl1), Some(pl2)) = (watts("cpu-pl1"), watts("cpu-pl2"))
                && pl1 > pl2
            {
                bail!("cpu-pl1 ({pl1}W) must not exceed cpu-pl2 ({pl2}W)");
            }
        }

        changes.sort_by_key(|c| c.id != "profile");
        Ok(changes)
    }

    /// Writes one change and confirms that the firmware took it.
    pub fn apply(&self, change: &Change) -> Result<()> {
        let Change { id, value } = change;
        match *id {
            "profile" => self.write(PROFILE, value)?,
            "battery" => {
                let path = self.charge_types_path().context("no battery found")?;
                let text = self.sys.read(&path).unwrap_or_default();
                let raw = charge_types(&text)
                    .find(|t| charge_type_id(t) == *value)
                    .with_context(|| format!("battery does not support '{value}'"))?;
                self.write(&path, raw)?;
            }
            "usb-charging" => self.write_switch("usb_charging", value)?,
            "fn-lock" => self.write_switch("fn_lock", value)?,
            "kbd-brightness" => Keyboard::open(&self.sys)?.set_brightness(value.parse()?)?,
            "kbd-profile" => Keyboard::open(&self.sys)?.set_profile(value.parse()?)?,
            "logo" => Keyboard::open(&self.sys)?.set_logo(value == "on")?,
            _ => {
                let limit = LIMITS
                    .iter()
                    .find(|l| l.id == *id)
                    .with_context(|| format!("unknown setting '{id}'"))?;
                let dir = self.limits_dir().context("no firmware limits found")?;
                self.write(&format!("{dir}/{}/current_value", limit.attr), value)?;
            }
        }
        self.verify(change)
    }

    /// The embedded controller may need a moment, so poll before giving up.
    fn verify(&self, change: &Change) -> Result<()> {
        let deadline = Instant::now() + Duration::from_secs(1);
        loop {
            let now = self.value(change.id);
            if now.as_deref() == Some(change.value.as_str()) {
                return Ok(());
            }
            if Instant::now() >= deadline {
                bail!(
                    "{}: wrote {} but the firmware reports {}",
                    change.id,
                    change.value,
                    now.as_deref().unwrap_or("nothing")
                );
            }
            sleep(Duration::from_millis(50));
        }
    }

    fn value(&self, id: &str) -> Option<String> {
        if id == "profile" {
            return self.profile();
        }
        self.controls().into_iter().find(|c| c.id == id)?.value
    }

    fn write(&self, path: &str, value: &str) -> Result<()> {
        self.sys
            .write(path, value)
            .with_context(|| format!("cannot write '{value}' to {path}"))
    }

    fn write_switch(&self, attr: &str, value: &str) -> Result<()> {
        let dir = self.ideapad_dir().context("ideapad_laptop is not loaded")?;
        self.write(
            &format!("{dir}/{attr}"),
            if value == "on" { "1" } else { "0" },
        )
    }

    fn charge_types_path(&self) -> Option<String> {
        const DIR: &str = "/sys/class/power_supply";
        self.sys
            .children(DIR)
            .into_iter()
            .map(|name| format!("{DIR}/{name}/charge_types"))
            .find(|path| self.sys.exists(path))
    }

    fn ideapad_dir(&self) -> Option<String> {
        const DIR: &str = "/sys/bus/platform/devices";
        self.find_dir(DIR, "VPC2004:")
    }

    fn limits_dir(&self) -> Option<String> {
        const DIR: &str = "/sys/class/firmware-attributes";
        Some(self.find_dir(DIR, "lenovo-wmi-other")? + "/attributes")
    }

    fn find_dir(&self, parent: &str, prefix: &str) -> Option<String> {
        let name = self
            .sys
            .children(parent)
            .into_iter()
            .find(|name| name.starts_with(prefix))?;
        Some(format!("{parent}/{name}"))
    }
}

fn on_off() -> Kind {
    Kind::Choice(vec!["off".into(), "on".into()])
}

/// Splits `Fast Standard [Long_Life]` into bare names.
fn charge_types(text: &str) -> impl Iterator<Item = &str> {
    text.split_whitespace()
        .map(|t| t.trim_matches(|c| c == '[' || c == ']'))
}

/// The bracketed entry, or the only one if there is no choice.
fn current_charge_type(text: &str) -> Option<&str> {
    text.split_whitespace()
        .find_map(|t| t.strip_prefix('[')?.strip_suffix(']'))
        .or_else(|| charge_types(text).next().filter(|t| *t == text))
}

/// `Long_Life` becomes `long-life`.
fn charge_type_id(raw: &str) -> String {
    raw.to_lowercase().replace('_', "-")
}
