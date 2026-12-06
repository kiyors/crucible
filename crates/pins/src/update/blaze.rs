//! `update blaze`: pin a blaze release, from its published checksums.
//!
//! blaze (indexable-inc/blaze, not nixpkgs' unrelated `blaze` C++ math
//! library) publishes per-system `.tar.xz` archives on GitHub releases and on
//! `https://blaze-releases.ix.dev`, with one `SHA256SUMS` listing every
//! asset. The `SHA256SUMS` itself is checked against the sha256 GitHub
//! recorded for it when it was uploaded; neither upstream nor GitHub signs
//! the checksums beyond TLS. blaze ships no binary for every system crucible
//! supports: only `aarch64-linux` and `aarch64-darwin` are pinned.
//!
//! `Scope::Blaze` is deliberately not part of `Scope::All`: blaze is young
//! and picks upstream's latest release only when asked; pass
//! `--version <x.y.z>` to pin a specific release.

use std::path::Path;

use anyhow::{bail, Context, Result};
use indexmap::IndexMap;
use serde::Serialize;
use serde_json::Value;

use super::{json, parse_sha256sums_checked, Fetch, Plan};
use crate::http::Http;
use crate::source::{self, Source};

/// blaze's GitHub repository.
pub(crate) const REPO: &str = "indexable-inc/blaze";

/// Nix system -> the release triple in the archive name, in
/// lib/common/systems.nix order. Not every crucible system has a build.
pub(crate) const PLATFORMS: [(&str, &str); 2] = [
    ("aarch64-linux", "aarch64-unknown-linux-gnu"),
    ("aarch64-darwin", "aarch64-apple-darwin"),
];

/// The pinned format of `data/blaze/blaze.json`.
#[derive(Debug, Serialize)]
struct Pins {
    version: String,
    platforms: IndexMap<String, Source>,
}

/// Fetch and validate `data/blaze/blaze.json`, without writing it. `version`
/// pins a specific release; `None` pins the one GitHub tags latest.
pub(crate) fn plan(http: &Http, version: Option<String>, root: &Path) -> Result<Plan> {
    let release = match version {
        Some(version) => {
            let tag = format!("v{}", version.strip_prefix('v').unwrap_or(&version));
            source::release_by_tag(http, REPO, &tag)?
        }
        None => source::latest_release(http, REPO)?,
    };
    let version = source::tag(&release)?;
    let tag = format!("v{version}");
    println!("blaze: {version}");

    let sums = source::checked_asset(http, REPO, &release, "SHA256SUMS")?;
    let sums = parse_sha256sums_checked(&sums)?;

    let mut platforms = IndexMap::new();
    for (system, triple) in PLATFORMS {
        let file = archive(&version, triple);
        let hash = source::hash_of(&sums, &file, "SHA256SUMS")?;
        platforms.insert(
            system.to_string(),
            Source {
                url: source::release_url(REPO, &tag, &file),
                hash,
            },
        );
    }
    Ok(vec![(
        root.join("data/blaze/blaze.json"),
        json(&Pins { version, platforms })?,
    )])
}

/// Re-verify the pinned release's checksums still match what upstream serves
/// for that exact release; a newer release does not invalidate this pin.
pub(crate) fn verify<F: Fetch>(http: &F, root: &Path) -> Result<()> {
    let pins = source::read_json(root, "data/blaze/blaze.json")?;
    let version = pins
        .get("version")
        .and_then(Value::as_str)
        .context("data/blaze/blaze.json has no version")?;
    let tag = format!("v{version}");

    let release = source::release_by_tag(http, REPO, &tag)?;
    let sums = source::checked_asset(http, REPO, &release, "SHA256SUMS")?;
    let sums = parse_sha256sums_checked(&sums)?;

    let mut failures = Vec::new();
    for (system, triple) in PLATFORMS {
        let file = archive(version, triple);
        let expected = match source::hash_of(&sums, &file, "SHA256SUMS") {
            Ok(expected) => expected,
            Err(err) => {
                failures.push(format!("blaze {version} {system}: {err:#}"));
                continue;
            }
        };
        match source::platform_hash(&pins, system) {
            Ok(pinned) if pinned == expected => {}
            Ok(pinned) => failures.push(format!(
                "blaze {version} {system}: pinned {pinned}, upstream serves {expected}"
            )),
            Err(err) => failures.push(format!("blaze {version} {system}: {err:#}")),
        }
        let pinned_url = pins
            .get("platforms")
            .and_then(|platforms| platforms.get(system))
            .and_then(|source| source.get("url"))
            .and_then(Value::as_str)
            .unwrap_or("");
        let expected_url = source::release_url(REPO, &tag, &file);
        if pinned_url != expected_url {
            failures.push(format!(
                "blaze {version} {system}: pinned {pinned_url}, expected {expected_url}"
            ));
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        bail!("{}", failures.join("; "))
    }
}

/// `blaze-v<version>-<triple>.tar.xz`, the `.tar.xz` asset name.
fn archive(version: &str, triple: &str) -> String {
    format!("blaze-v{version}-{triple}.tar.xz")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn archive_names_match_upstream() {
        assert_eq!(
            archive("0.20261127.0", "aarch64-unknown-linux-gnu"),
            "blaze-v0.20261127.0-aarch64-unknown-linux-gnu.tar.xz"
        );
    }

    #[test]
    fn platforms_are_arm64_only() {
        assert_eq!(
            PLATFORMS.map(|(system, _)| system),
            ["aarch64-linux", "aarch64-darwin"]
        );
    }
}
