/// Fixed external destinations accepted by the launcher.
/// Empty URLs are intentionally disabled until a Lemon-VI destination is provided.
pub(crate) const COMMUNITY_LINKS: &[(&str, &str)] = &[
    ("sdk-license", "https://learn.microsoft.com/legal/windows-sdk/license"),
    ("website", "https://lemonvi.com"),
    ("report-issue", ""),
    ("fluxer", ""),
    ("kofi", "https://ko-fi.com/lemonviproject"),
    ("radicle", ""),
    ("discord", ""),
    ("github", ""),
    ("larpcity-releases", "https://github.com/larpcity/larp/releases"),
    ("nvidia-driver", "https://www.nvidia.com/en-us/geforce/drivers/"),
    ("virage", "https://github.com/VIrage-bench/VIrage"),
];
git 