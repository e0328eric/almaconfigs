//! Per-key RGB ("Spectrum") keyboard controller found in recent Legion laptops.
//!
//! The kernel has no driver for its lighting, so this talks to the ITE
//! controller through hidraw feature reports. The packet layout was worked out
//! by the LenovoLegionToolkit project: every request and response is a 960-byte
//! feature report that starts with `07 <operation> C0 03`, followed by the
//! payload.

use std::fs::{File, OpenOptions};
use std::io;
use std::os::fd::AsRawFd;

use anyhow::{Context, Result, bail};

use crate::sysfs::Sysfs;

const REPORT_LEN: usize = 960;
const REPORT_ID: u8 = 0x07;
const VALUE: usize = 4;

pub const MAX_BRIGHTNESS: u8 = 9;
pub const MAX_PROFILE: u8 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
enum Op {
    GetLogo = 0xA5,
    SetLogo = 0xA6,
    SetProfile = 0xC8,
    GetProfile = 0xCA,
    GetBrightness = 0xCD,
    SetBrightness = 0xCE,
    Compatibility = 0xD1,
}

fn packet(op: Op, value: u8) -> [u8; REPORT_LEN] {
    let mut buf = [0; REPORT_LEN];
    buf[..4].copy_from_slice(&[REPORT_ID, op as u8, 0xC0, 0x03]);
    buf[VALUE] = value;
    buf
}

/// Finds the hidraw node of the lighting controller, e.g. `hidraw1`.
///
/// This only reads sysfs, so it works without root.
pub fn find(sys: &Sysfs) -> Option<String> {
    sys.children("/sys/class/hidraw").into_iter().find(|node| {
        let device = format!("/sys/class/hidraw/{node}/device");
        let is_ite = sys
            .read(&format!("{device}/uevent"))
            .is_some_and(|uevent| uevent.lines().any(is_ite_lighting_id));
        is_ite
            && std::fs::read(sys.path(&format!("{device}/report_descriptor")))
                .is_ok_and(|desc| has_spectrum_report(&desc))
    })
}

/// Matches `HID_ID=0003:0000048D:0000C9xx`.
fn is_ite_lighting_id(line: &str) -> bool {
    let Some(id) = line.strip_prefix("HID_ID=") else {
        return false;
    };
    let mut parts = id
        .split(':')
        .skip(1)
        .map(|part| u32::from_str_radix(part, 16).unwrap_or(0));
    parts.next() == Some(0x048D) && parts.next().is_some_and(|pid| pid & 0xFF00 == 0xC900)
}

/// Four-zone keyboards share the vendor and product range but lack report 7
/// with its 959-byte payload.
fn has_spectrum_report(descriptor: &[u8]) -> bool {
    let contains = |needle: &[u8]| descriptor.windows(needle.len()).any(|w| w == needle);
    contains(&[0x85, REPORT_ID]) && contains(&[0x96, 0xBF, 0x03])
}

pub struct Keyboard {
    file: File,
}

impl Keyboard {
    /// Opens the controller and checks that it speaks the expected protocol.
    pub fn open(sys: &Sysfs) -> Result<Self> {
        let node = find(sys).context("no supported keyboard lighting controller found")?;
        let path = sys.path(&format!("/dev/{node}"));
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&path)
            .with_context(|| format!("cannot open {}", path.display()))?;
        let keyboard = Self { file };
        if keyboard.query(Op::Compatibility)? != 0 {
            bail!("the keyboard controller reports an unsupported protocol version");
        }
        Ok(keyboard)
    }

    pub fn brightness(&self) -> Result<u8> {
        in_range(self.query(Op::GetBrightness)?, MAX_BRIGHTNESS, "brightness")
    }

    pub fn set_brightness(&self, value: u8) -> Result<()> {
        self.send(Op::SetBrightness, value)
    }

    pub fn profile(&self) -> Result<u8> {
        in_range(self.query(Op::GetProfile)?, MAX_PROFILE, "profile")
    }

    pub fn set_profile(&self, value: u8) -> Result<()> {
        self.send(Op::SetProfile, value)
    }

    pub fn logo(&self) -> Result<bool> {
        Ok(in_range(self.query(Op::GetLogo)?, 1, "logo state")? == 1)
    }

    pub fn set_logo(&self, on: bool) -> Result<()> {
        self.send(Op::SetLogo, on.into())
    }

    fn send(&self, op: Op, value: u8) -> Result<()> {
        let mut buf = packet(op, value);
        feature_ioctl(&self.file, 0x06, &mut buf)
            .with_context(|| format!("keyboard rejected {op:?}"))
    }

    fn query(&self, op: Op) -> Result<u8> {
        self.send(op, 0)?;
        let mut buf = [0; REPORT_LEN];
        buf[0] = REPORT_ID;
        feature_ioctl(&self.file, 0x07, &mut buf)
            .with_context(|| format!("keyboard did not answer {op:?}"))?;
        Ok(buf[VALUE])
    }
}

fn in_range(value: u8, max: u8, what: &str) -> Result<u8> {
    if value > max {
        bail!("keyboard returned an unexpected {what} ({value})");
    }
    Ok(value)
}

/// `HIDIOCSFEATURE` (nr 6) and `HIDIOCGFEATURE` (nr 7) for a buffer of `buf.len()`.
fn feature_request(nr: u32, len: usize) -> u32 {
    const READ_WRITE: u32 = 3;
    (READ_WRITE << 30) | ((len as u32) << 16) | ((b'H' as u32) << 8) | nr
}

fn feature_ioctl(file: &File, nr: u32, buf: &mut [u8]) -> io::Result<()> {
    let request = feature_request(nr, buf.len());
    // SAFETY: the request encodes the exact length of `buf`, which stays
    // borrowed for the duration of the call.
    let ret = unsafe { libc::ioctl(file.as_raw_fd(), request as _, buf.as_mut_ptr()) };
    if ret < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packets_have_the_expected_header_and_size() {
        let buf = packet(Op::SetBrightness, 5);
        assert_eq!(buf.len(), 960);
        assert_eq!(buf[..5], [0x07, 0xCE, 0xC0, 0x03, 5]);
        assert!(buf[5..].iter().all(|b| *b == 0));
    }

    #[test]
    fn ioctl_numbers_match_the_kernel_macros() {
        // _IOC(_IOC_WRITE | _IOC_READ, 'H', 0x06, 960) and 0x07
        assert_eq!(feature_request(0x06, 960), 0xC3C0_4806);
        assert_eq!(feature_request(0x07, 960), 0xC3C0_4807);
    }

    #[test]
    fn recognises_the_controller_id() {
        assert!(is_ite_lighting_id("HID_ID=0003:0000048D:0000C997"));
        assert!(!is_ite_lighting_id("HID_ID=0003:0000048D:0000C100"));
        assert!(!is_ite_lighting_id("HID_ID=0003:000017EF:0000F006"));
        assert!(!is_ite_lighting_id(
            "HID_NAME=ITE Tech. Inc. ITE Device(8258)"
        ));
    }

    #[test]
    fn four_zone_descriptors_are_not_spectrum() {
        assert!(has_spectrum_report(&[
            0x85, 0x07, 0x75, 0x08, 0x96, 0xBF, 0x03, 0xB1
        ]));
        assert!(!has_spectrum_report(&[
            0x85, 0xCC, 0x75, 0x08, 0x95, 0x20, 0xB1
        ]));
    }
}
