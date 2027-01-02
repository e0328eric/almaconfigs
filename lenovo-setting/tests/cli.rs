//! Runs the real binary against a fake sysfs tree modelled on a Legion 7 16IRX9.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use tempfile::TempDir;

const PROFILE: &str = "sys/firmware/acpi/platform_profile";
const BATTERY: &str = "sys/class/power_supply/BAT1/charge_types";
const FN_LOCK: &str = "sys/bus/platform/devices/VPC2004:00/fn_lock";
const LIMITS: &str = "sys/class/firmware-attributes/lenovo-wmi-other-0/attributes";

struct Laptop(TempDir);

impl Laptop {
    fn new(profile: &str) -> Self {
        let laptop = Self(TempDir::new().unwrap());
        laptop.put(PROFILE, profile);
        laptop.put(
            "sys/firmware/acpi/platform_profile_choices",
            "low-power balanced performance max-power custom",
        );
        laptop.put(BATTERY, "Fast Standard [Long_Life]");
        laptop.put(FN_LOCK, "1");
        laptop.put("sys/bus/platform/devices/VPC2004:00/usb_charging", "1");
        laptop.limit("ppt_pl1_spl", 70, 50, 105);
        laptop.limit("ppt_pl2_sppt", 119, 60, 167);
        laptop.limit("gpu_nv_ctgp", 60, 55, 115);
        laptop.limit("dgpu_enable", 1, 0, 1);
        laptop
    }

    fn put(&self, path: &str, text: &str) {
        let path = self.0.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, format!("{text}\n")).unwrap();
    }

    fn limit(&self, attr: &str, value: i64, min: i64, max: i64) {
        for (file, number) in [
            ("current_value", value),
            ("default_value", value),
            ("min_value", min),
            ("max_value", max),
        ] {
            self.put(&format!("{LIMITS}/{attr}/{file}"), &number.to_string());
        }
    }

    fn read(&self, path: &str) -> String {
        let text = fs::read_to_string(self.0.path().join(path)).unwrap();
        text.trim().to_owned()
    }

    fn limit_value(&self, attr: &str) -> String {
        self.read(&format!("{LIMITS}/{attr}/current_value"))
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_lenovo-setting"))
            .arg("--sysroot")
            .arg(self.0.path())
            .args(args)
            .output()
            .unwrap()
    }

    fn ok(&self, args: &[&str]) -> String {
        let out = self.run(args);
        assert!(out.status.success(), "{args:?} failed: {}", stderr(&out));
        String::from_utf8(out.stdout).unwrap()
    }

    fn fails(&self, args: &[&str]) -> String {
        let out = self.run(args);
        assert!(!out.status.success(), "{args:?} should have failed");
        stderr(&out)
    }

    fn file(&self, name: &str, text: &str) -> String {
        self.put(name, text);
        self.0.path().join(name).to_str().unwrap().to_owned()
    }
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn changes_simple_settings() {
    let laptop = Laptop::new("performance");
    laptop.ok(&["set", "profile=balanced", "fn-lock=off", "battery=standard"]);
    assert_eq!(laptop.read(PROFILE), "balanced");
    assert_eq!(laptop.read(FN_LOCK), "0");
    assert_eq!(laptop.read(BATTERY), "Standard");
}

#[test]
fn battery_names_map_to_the_kernel_spelling() {
    let laptop = Laptop::new("performance");
    assert_eq!(laptop.ok(&["get", "battery"]), "long-life\n");
    laptop.put(BATTERY, "[Fast] Standard Long_Life");
    laptop.ok(&["set", "battery=long-life"]);
    assert_eq!(laptop.read(BATTERY), "Long_Life");
}

#[test]
fn limits_need_the_custom_profile() {
    let laptop = Laptop::new("performance");
    let error = laptop.fails(&["set", "cpu-pl1=90"]);
    assert!(error.contains("profile=custom"), "{error}");
    assert_eq!(laptop.limit_value("ppt_pl1_spl"), "70");
}

#[test]
fn custom_profile_is_written_before_limits() {
    let laptop = Laptop::new("performance");
    let out = laptop.ok(&["set", "gpu-ctgp=100", "cpu-pl1=90", "profile=custom"]);
    assert!(out.starts_with("profile = custom\n"), "{out}");
    assert_eq!(laptop.read(PROFILE), "custom");
    assert_eq!(laptop.limit_value("ppt_pl1_spl"), "90");
    assert_eq!(laptop.limit_value("gpu_nv_ctgp"), "100");
}

#[test]
fn leaving_custom_while_setting_limits_is_rejected() {
    let laptop = Laptop::new("custom");
    laptop.fails(&["set", "profile=balanced", "cpu-pl1=90"]);
    assert_eq!(laptop.read(PROFILE), "custom");
}

#[test]
fn one_bad_value_stops_the_whole_batch() {
    let laptop = Laptop::new("custom");
    for bad in [
        "cpu-pl1=106",
        "cpu-pl1=49",
        "cpu-pl1=-1",
        "cpu-pl1=lots",
        "profile=turbo",
        "nonsense=1",
        "fn-lock=on",
    ] {
        laptop.fails(&["set", "fn-lock=off", bad]);
        assert_eq!(laptop.read(FN_LOCK), "1", "{bad}");
    }
}

#[test]
fn sustained_power_may_not_exceed_boost_power() {
    let laptop = Laptop::new("custom");
    let error = laptop.fails(&["set", "cpu-pl1=100", "cpu-pl2=80"]);
    assert!(error.contains("must not exceed"), "{error}");
    laptop.ok(&["set", "cpu-pl1=80", "cpu-pl2=80"]);
}

#[test]
fn risky_firmware_attributes_are_hidden() {
    let laptop = Laptop::new("custom");
    assert!(!laptop.ok(&["list"]).contains("dgpu"));
    laptop.fails(&["set", "dgpu-enable=0"]);
}

#[test]
fn export_can_be_applied_again() {
    let laptop = Laptop::new("custom");
    laptop.ok(&["set", "cpu-pl1=88", "battery=standard"]);
    // The real kernel keeps listing all types, with brackets on the active one.
    laptop.put(BATTERY, "Fast [Standard] Long_Life");
    let file = laptop.file("saved.toml", &laptop.ok(&["export"]));

    let other = Laptop::new("performance");
    other.ok(&["apply", &file]);
    assert_eq!(other.read(PROFILE), "custom");
    assert_eq!(other.limit_value("ppt_pl1_spl"), "88");
    assert_eq!(other.read(BATTERY), "Standard");
}

#[test]
fn export_leaves_out_limits_outside_custom() {
    let out = Laptop::new("balanced").ok(&["export"]);
    assert!(out.contains("profile = \"balanced\""), "{out}");
    assert!(!out.contains("cpu-pl1"), "{out}");
}

#[test]
fn bad_files_are_reported() {
    let laptop = Laptop::new("performance");
    for text in ["", "profile = ", "profile = true", "[profile]\nx = 1"] {
        let file = laptop.file("bad.toml", text);
        laptop.fails(&["apply", &file]);
    }
    laptop.fails(&["apply", "/nonexistent.toml"]);
    assert_eq!(laptop.read(PROFILE), "performance");
}

#[test]
fn works_on_a_machine_without_any_controls() {
    let empty = TempDir::new().unwrap();
    assert!(Path::new(empty.path()).exists());
    for command in ["status", "list", "export"] {
        let out = Command::new(env!("CARGO_BIN_EXE_lenovo-setting"))
            .arg("--sysroot")
            .arg(empty.path())
            .arg(command)
            .output()
            .unwrap();
        assert!(out.status.success(), "{command}: {}", stderr(&out));
    }
}
