use sha2::{Digest, Sha256};
use std::{fs, io::Read, path::PathBuf};
const FILES: [&str; 9] = [
    "xxii_gigabyte.dll",
    "xxii_msi.dll",
    "xxii_logitech.dll",
    "xxii_windows.dll",
    "xxii_steelseries.dll",
    "xxii_wled.dll",
    "xxii_govee.dll",
    "xxii_hue.dll",
    "xxii_coolermaster.dll",
];
const MAX: usize = 5 * 1024 * 1024;
type Result<T> = std::result::Result<T, String>;
fn pin(i: usize) -> Option<&'static str> {
    [
        option_env!("XXII_gigabyte"),
        option_env!("XXII_msi"),
        option_env!("XXII_logitech"),
        option_env!("XXII_windows"),
        option_env!("XXII_steelseries"),
        option_env!("XXII_wled"),
        option_env!("XXII_govee"),
        option_env!("XXII_hue"),
        option_env!("XXII_coolermaster"),
    ]
    .get(i)
    .copied()
    .flatten()
    .filter(|s| s.len() == 64)
}
fn path(i: usize) -> Result<PathBuf> {
    let file = FILES.get(i).ok_or("Unknown adapter")?;
    Ok(dirs::data_local_dir()
        .ok_or("No local app directory")?
        .join("XXII-ARGB")
        .join("Adapters")
        .join(file))
}
fn matches(bytes: &[u8], expected: &str) -> bool {
    !bytes.is_empty() && bytes.len() <= MAX && format!("{:x}", Sha256::digest(bytes)) == expected
}
pub fn checked(i: usize) -> Result<(PathBuf, fs::File)> {
    let p = path(i)?;
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(1);
    }
    let file = options
        .open(&p)
        .map_err(|_| "Adapter missing or locked. Check Settings > Integrations.")?;
    let mut data = Vec::new();
    (&file)
        .take(MAX as u64 + 1)
        .read_to_end(&mut data)
        .map_err(|_| "Adapter read failed")?;
    if !matches(&data, pin(i).unwrap_or("")) {
        return Err("Adapter mismatch. Reinstall from Settings > Integrations.".into());
    }
    Ok((p, file))
}
pub fn states() -> [&'static str; 9] {
    std::array::from_fn(|i| {
        if pin(i).is_none() {
            "unavailable"
        } else if !path(i).is_ok_and(|p| p.exists()) {
            "missing"
        } else if checked(i).is_ok() {
            "installed"
        } else {
            "outdated"
        }
    })
}
#[cfg(windows)]
pub fn change(i: usize, action: &str, input: &str) -> Result<&'static str> {
    use base64::Engine;
    use std::{io::Write, os::windows::process::CommandExt, process::Command};
    let p = path(i)?;
    let root = PathBuf::from(std::env::var_os("SystemRoot").ok_or("Windows folder unavailable")?);
    let sdk = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .with_file_name("SDK");
    let err = |e: std::io::Error| e.to_string();
    let bytes = match action {
        "configure" if (5..=7).contains(&i) && input.len() < 1024 => {
            let data: serde_json::Value =
                serde_json::from_str(input).map_err(|_| "Invalid configuration")?;
            if !data["ip"]
                .as_str()
                .and_then(|s| s.parse::<std::net::Ipv4Addr>().ok())
                .is_some_and(|ip| ip.is_private())
            {
                return Err("Enter a private IPv4 address".into());
            }
            if i == 5
                && !data["count"]
                    .as_u64()
                    .is_some_and(|n| (1..=490).contains(&n))
            {
                return Err("Enter a count between 1 and 490".into());
            }
            if i == 7
                && (!["bridge", "key"].iter().all(|k| {
                    data[*k].as_str().is_some_and(|s| {
                        !s.is_empty()
                            && s.bytes()
                                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
                    })
                }) || data["count"].as_u64().unwrap_or(0) == 0)
            {
                return Err("Enter bridge ID, API key and numeric light ID".into());
            }
            fs::create_dir_all(p.parent().unwrap()).map_err(err)?;
            let tmp = p.with_extension("json.new");
            let encoded = if i == 7 {
                crate::protected::transform(input.as_bytes(), true)?
            } else {
                input.as_bytes().to_vec()
            };
            fs::write(&tmp, encoded)
                .and_then(|_| fs::rename(tmp, p.with_extension("json")))
                .map_err(err)?;
            return Ok("Local connection saved. Enable the adapter to connect.");
        }

        "folder" | "vendor" => {
            let dest = if action == "folder" {
                fs::create_dir_all(&sdk).map_err(err)?;
                sdk
            } else {
                PathBuf::from(
                    *[
                        "https://www.gigabyte.com/mb/rgb/sdk",
                        "https://www.msi.com/Landing/mystic-light-rgb-gaming-pc/download",
                        "https://www.logitechg.com/en-us/programs/partner-developer-lab",
                    ]
                    .get(i)
                    .ok_or("No separate SDK needed")?,
                )
            };
            Command::new(root.join("explorer.exe"))
                .arg(dest)
                .spawn()
                .map_err(err)?;
            return Ok("Opened SDK location");
        }
        "remove" => {
            fs::remove_file(&p).map_err(err)?;
            if (5..=7).contains(&i) && p.with_extension("json").exists() {
                fs::remove_file(p.with_extension("json")).map_err(err)?;
            }
            return Ok("Adapter removed");
        }
        "install" if input.len() <= MAX * 4 / 3 + 4 => base64::engine::general_purpose::STANDARD
            .decode(input)
            .map_err(|_| "Unreadable file")?,
        "download" => {
            let url = format!(
                "https://github.com/leopardface/xxii-argb/releases/download/v{}/{}",
                env!("CARGO_PKG_VERSION"),
                FILES[i]
            );
            let out=Command::new(root.join(r"System32\WindowsPowerShell\v1.0\powershell.exe")).creation_flags(0x08000000).env("XXII_ASSET",url)
 .args(["-NoProfile","-NonInteractive","-Command",r#"$ErrorActionPreference='Stop'; $ProgressPreference='SilentlyContinue'; [Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12; $r=Invoke-WebRequest -UseBasicParsing -TimeoutSec 45 -Uri $env:XXII_ASSET; $r.RawContentStream.Position=0; $r.RawContentStream.CopyTo([Console]::OpenStandardOutput())"#]).output().map_err(err)?;
            if !out.status.success() {
                return Err("Download unavailable. Check the release or use Install file.".into());
            }
            out.stdout
        }
        _ => return Err("Invalid adapter request".into()),
    };
    if !matches(&bytes, pin(i).unwrap_or("")) {
        return Err("File rejected. Select the matching adapter from this exact build.".into());
    }
    fs::create_dir_all(p.parent().unwrap()).map_err(err)?;
    let temp = p.with_extension(format!("{}.tmp", std::process::id()));
    let mut f = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&temp)
        .map_err(err)?;
    let result = f.write_all(&bytes);
    drop(f);
    result.and_then(|_| fs::rename(&temp, &p)).map_err(|e| {
        let _ = fs::remove_file(temp);
        err(e)
    })?;
    Ok("Adapter installed. Enable it when ready.")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn integrity() {
        let hash = format!("{:x}", Sha256::digest(b"expected"));
        assert!(matches(b"expected", &hash));
        assert!(!matches(b"modified", &hash));
        assert!(!matches(b"expected", ""));
        assert!(path(9).is_err());
        assert!(checked(99).is_err());
        assert_eq!(states().len(), 9)
    }
}

#[cfg(windows)]
pub fn sizes() -> [u64; 9] {
    [
        env!("SIZE_gigabyte"),
        env!("SIZE_msi"),
        env!("SIZE_logitech"),
        env!("SIZE_windows"),
        env!("SIZE_steelseries"),
        env!("SIZE_wled"),
        env!("SIZE_govee"),
        env!("SIZE_hue"),
        env!("SIZE_coolermaster"),
    ]
    .map(|s| s.parse().unwrap_or(0))
}
