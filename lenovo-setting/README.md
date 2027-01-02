# lenovo-setting

Lenovo Vantage style settings for Legion laptops on Linux, as a command line
tool and an interactive terminal screen.

Written for a Legion 7 16IRX9. Settings are detected at run time, so other Lenovo
models show whatever their firmware and kernel offer.

Status: reading works on that laptop. Writing, and all keyboard lighting access,
has only been tested against a fake device so far.

## Features

| Vantage feature | Setting | Backend |
|---|---|---|
| Performance mode (Fn+Q) | `profile` | `platform_profile` |
| Conservation mode, rapid charge | `battery` | `charge_types` |
| Always-on USB charging | `usb-charging` | `ideapad_laptop` |
| Fn lock | `fn-lock` | `ideapad_laptop` |
| Keyboard backlight, lid logo | `kbd-brightness`, `kbd-profile`, `logo` | hidraw (ITE `048d:c9xx`, per-key RGB only) |
| Custom mode power and temperature limits | `cpu-*`, `gpu-*` | `lenovo_wmi_other` |
| Hardware monitor, battery health | `status` | hwmon, `nvidia-smi` |

Not available, because the kernel offers no interface for it on this model:
fan curves, hybrid graphics (MUX) switching, display overdrive, per-key colours
and Windows key lock.

## Build and install

```
cargo build --release
doas install -Dm755 target/release/lenovo-setting /usr/local/bin/lenovo-setting
```

Kernel options: `IDEAPAD_LAPTOP`, `LENOVO_WMI_GAMEZONE`, `LENOVO_WMI_TUNING` and
`HIDRAW`.

## Use

```
lenovo-setting                     # interactive screen
lenovo-setting status              # temperatures, fan, GPU, battery
lenovo-setting list                # settings with current and allowed values
lenovo-setting set battery=long-life
lenovo-setting set profile=custom cpu-pl1=90 gpu-ctgp=100
```

Viewing works as a normal user. Changes need root, so the program runs itself
again through `doas`, `sudo` or `pkexec`. Values are checked before that, and
read back from the firmware afterwards.

The keyboard values show as `?` without root. The lighting controller shares its
device node with key events, so opening it up to normal users would let any
program read them.

## Custom profile

The firmware accepts limits only while `profile` is `custom`, and forgets them
when the profile changes, including through Fn+Q.

`custom` starts from its own defaults, which can be *lower* than what
`performance` uses. Raise `gpu-ctgp` and `cpu-pl1` as needed, and keep an eye on
temperatures. Ranges come from the firmware and cannot be exceeded.

On laptops with an NVIDIA GPU, `nvidia-powerd` must be running or the GPU stays
at its lowest power limit. `status` shows this as Dynamic Boost.

## Apply at boot (OpenRC)

```
lenovo-setting export > lenovo-setting.toml
doas install -m644 lenovo-setting.toml /etc/lenovo-setting.toml
doas install -m755 contrib/lenovo-setting.initd /etc/init.d/lenovo-setting
doas rc-update add lenovo-setting default
```

## Tests

`cargo test` runs against a fake sysfs tree and never touches the hardware.

## Credits

The keyboard protocol was documented by
[LenovoLegionToolkit](https://github.com/BartoszCichecki/LenovoLegionToolkit).
