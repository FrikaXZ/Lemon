//! Untracked local configuration for title-specific build identities,
//! executable names, and hook signatures (`title-hooks.local.ini`).
//!
//! When absent, in-memory ultrawide patches stay disabled so no title-specific
//! build hashes, executable names, or signatures are compiled into the binary.

use std::path::PathBuf;
use std::sync::OnceLock;

use crate::sys::dll_dir;

#[derive(Debug, Clone)]
pub struct BuildId {
    pub timestamp: u32,
    pub size_of_image: u32,
    pub version: String,
}

#[derive(Debug, Clone)]
pub struct TitleHooks {
    pub builds: Vec<BuildId>,
    pub exe_name: String,
    pub sidebar_id: (u32, u32),
    pub hud_hashes: [u32; 2],
    pub hud_sites: Vec<(usize, String)>,
}

fn parse_u32(s: &str) -> Option<u32> {
    let s = s.trim();
    if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        u32::from_str_radix(hex, 16).ok()
    } else {
        s.parse::<u32>().ok()
    }
}

fn parse_usize(s: &str) -> Option<usize> {
    let s = s.trim();
    if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        usize::from_str_radix(hex, 16).ok()
    } else {
        s.parse::<usize>().ok()
    }
}

pub fn parse(text: &str) -> Option<TitleHooks> {
    let mut builds = Vec::new();
    let mut exe_name = String::new();
    let mut sidebar_id = None;
    let mut hud_hashes = Vec::new();
    let mut hud_sites = Vec::new();

    for raw in text.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() || line.starts_with("//") || line.starts_with('[') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else { continue };
        let key = k.trim();
        let val = v.trim();
        match key {
            "build" => {
                let mut parts = val.split(',').map(str::trim);
                if let (Some(ts), Some(sz), Some(ver)) = (parts.next(), parts.next(), parts.next())
                    && let (Some(timestamp), Some(size_of_image)) = (parse_u32(ts), parse_u32(sz))
                    && !ver.is_empty()
                {
                    builds.push(BuildId {
                        timestamp,
                        size_of_image,
                        version: ver.to_owned(),
                    });
                }
            }
            "exe_name" => {
                exe_name = val.trim_matches(|c| c == '"' || c == '\'').to_owned();
            }
            "sidebar_id" => {
                let mut parts = val.split(',').map(str::trim);
                if let (Some(a), Some(b)) = (parts.next(), parts.next())
                    && let (Some(a), Some(b)) = (parse_u32(a), parse_u32(b))
                {
                    sidebar_id = Some((a, b));
                }
            }
            "hud_hashes" => {
                for item in val.split(',') {
                    if let Some(h) = parse_u32(item) {
                        hud_hashes.push(h);
                    }
                }
            }
            "hud_site" => {
                if let Some((rva, bytes)) = val.split_once(':')
                    && let Some(rva) = parse_usize(rva)
                {
                    let bytes = bytes.trim().to_ascii_lowercase();
                    if !bytes.is_empty() && bytes.len() % 2 == 0 {
                        hud_sites.push((rva, bytes));
                    }
                }
            }
            _ => {}
        }
    }

    if builds.is_empty() || exe_name.is_empty() {
        return None;
    }
    let hud_hashes = [
        *hud_hashes.first()?,
        *hud_hashes.get(1)?,
    ];
    Some(TitleHooks {
        builds,
        exe_name,
        sidebar_id: sidebar_id?,
        hud_hashes,
        hud_sites,
    })
}

fn candidates() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(p) = std::env::var_os("LARP_TITLE_HOOKS") {
        out.push(PathBuf::from(p));
    }
    let dir = dll_dir();
    if !dir.as_os_str().is_empty() {
        out.push(dir.join("title-hooks.local.ini"));
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(parent) = exe.parent()
    {
        out.push(parent.join("title-hooks.local.ini"));
    }
    out.push(PathBuf::from("title-hooks.local.ini"));
    out
}

pub fn load() -> Option<&'static TitleHooks> {
    static LOADED: OnceLock<Option<TitleHooks>> = OnceLock::new();
    LOADED
        .get_or_init(|| {
            for path in candidates() {
                if let Ok(text) = std::fs::read_to_string(&path)
                    && let Some(hooks) = parse(&text)
                {
                    return Some(hooks);
                }
            }
            None
        })
        .as_ref()
}

#[cfg(test)]
pub fn fixture() -> TitleHooks {
    TitleHooks {
        builds: vec![BuildId {
            timestamp: 0x0102_0304,
            size_of_image: 0xB06D_000,
            version: "test".to_owned(),
        }],
        exe_name: "test_title.exe".to_owned(),
        sidebar_id: (0x10, 0x7b),
        hud_hashes: [0x1111_1111, 0x2222_2222],
        hud_sites: Vec::new(),
    }
}
