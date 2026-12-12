//! `update laravel`: pin the newest Laravel CLI (`laravel/cli`) release
//! from `laravel/cli-releases`.
//!
//! Every release publishes `sha256.sum` alongside per-platform `.tar.xz`
//! archives. The checksum file itself is checked against the sha256 digest
//! GitHub recorded for the asset before any row is trusted.

use std::path::Path;

use anyhow::{bail, Context, Result};
use serde::Serialize;
use serde_json::{Map, Value};

use super::{json, parse_sha256sums_checked, Fetch, Plan};
use crate::http::Http;
use crate::source::{self, hash_of};

const REPO: &str = "laravel/cli-releases";
const SUMS: &str = "sha256.sum";

/// Nix system -> Rust host triple in `laravel-cli-<triple>.tar.xz`, in
/// `lib/common/systems.nix` order.
pub(crate) const PLATFORMS: [(&str, &str); 3] = [
    ("x86_64-linux", "x86_64-unknown-linux-gnu"),
    ("aarch64-linux", "aarch64-unknown-linux-gnu"),
    ("aarch64-darwin", "aarch64-apple-darwin"),
];

// The literal stays for the text-based sync check; `platforms` is the
// canonical system list that the compiler checks it against.
const _: () = assert!(crate::platforms::matches(PLATFORMS));

#[derive(Serialize)]
struct Sources {
    version: String,
    platforms: Map<String, Value>,
}

/// Fetch and validate `data/laravel/laravel.json`, without writing it.
pub(crate) fn plan(http: &Http, root: &Path) -> Result<Plan> {
    let body = http.get(&format!(
        "https://api.github.com/repos/{REPO}/releases/latest"
    ))?;
    let release: Value =
        serde_json::from_slice(&body).context("failed to parse laravel release")?;
    let version = source::tag(&release)?;
    println!("laravel: {version}");

    let sums = checksums(http, &release)?;
    let mut platforms = Map::new();
    for (system, triple) in PLATFORMS {
        let file = archive_name(triple);
        let hash = hash_of(&sums, &file, &format!("{SUMS} of v{version}"))?;
        println!("  {system}: {hash}");

        let platform = Map::from_iter([
            (
                "url".to_string(),
                Value::String(release_url(&version, &file)),
            ),
            ("hash".to_string(), Value::String(hash)),
        ]);
        platforms.insert(system.to_string(), Value::Object(platform));
    }

    let bytes = json(&Sources { version, platforms })?;
    Ok(vec![(root.join("data/laravel/laravel.json"), bytes)])
}

fn archive_name(triple: &str) -> String {
    format!("laravel-cli-{triple}.tar.xz")
}

fn release_url(version: &str, file: &str) -> String {
    format!("https://github.com/{REPO}/releases/download/v{version}/{file}")
}

/// Fetch `sha256.sum`, refusing it unless its bytes match the digest GitHub
/// recorded for the asset, then parse every row strictly.
fn checksums<F: Fetch>(http: &F, release: &Value) -> Result<Vec<(String, String)>> {
    let text = source::checked_asset(http, REPO, release, SUMS)?;
    parse_sha256sums_checked(&text)
}

/// Re-verify `data/laravel/laravel.json` against the pinned tag's `sha256.sum`.
pub(crate) fn verify<F: Fetch>(http: &F, root: &Path) -> Result<()> {
    let pins = source::read_json(root, "data/laravel/laravel.json")?;
    let version = pins
        .get("version")
        .and_then(Value::as_str)
        .context("data/laravel/laravel.json has no version")?;
    let release = source::release_by_tag(http, REPO, &format!("v{version}"))?;
    let sums = checksums(http, &release)?;
    for (system, triple) in PLATFORMS {
        let file = archive_name(triple);
        let upstream = hash_of(&sums, &file, &format!("{SUMS} of v{version}"))?;
        let pinned = source::platform_hash(&pins, system)?;
        if upstream != pinned {
            bail!(
                "laravel {version} {system}: pinned {pinned}, but v{version}'s {SUMS} says {upstream}"
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sri;

    const DIGEST: &str = "06d5891825f32e03628aa1ca607f1403f32b5c5f86ae2b187ca213fb150be094";
    const BODY: &[u8] = b"3207205d52878b3f7b19812bba97a59d03421fe622f075edb4bac94bfcac8de0 *laravel-cli-aarch64-apple-darwin.tar.xz\n5013680355246a3c449afc78cb592e63846208337bd0843025198e2693b85ec0 *laravel-cli-aarch64-unknown-linux-gnu.tar.xz\nc7985534a0aeb10aa105315ea11cab2d4f624cd9b8f8b5148a69bbb4c6f81cc4 *laravel-cli-x86_64-unknown-linux-gnu.tar.xz\n";

    #[test]
    fn parses_verified_star_prefixed_sha256sum() {
        let release = serde_json::json!({
            "tag_name": "v0.5.3",
            "assets": [{ "name": SUMS, "digest": format!("sha256:{DIGEST}") }]
        });
        let text = source::verified_asset(&release, SUMS, BODY).unwrap();
        let sums = parse_sha256sums_checked(&text).unwrap();
        let hash = hash_of(&sums, &archive_name("aarch64-apple-darwin"), SUMS).unwrap();
        assert_eq!(
            hash,
            sri::from_hex("3207205d52878b3f7b19812bba97a59d03421fe622f075edb4bac94bfcac8de0")
                .unwrap()
        );
    }

    #[test]
    fn rejects_tampered_sha256sum() {
        let release = serde_json::json!({
            "tag_name": "v0.5.3",
            "assets": [{ "name": SUMS, "digest": format!("sha256:{}", "0".repeat(64)) }]
        });
        assert!(source::verified_asset(&release, SUMS, BODY).is_err());
    }
}
