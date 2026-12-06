# Turning fixed bugs into generative checks

The 35 commits whose subject contains `fix` are not 35 property tests. Many are
a URL, a CI flag, a wording change or a golden file: there is no input space to
quantify over. The ones with a reusable invariant are listed here, with the
check that now holds them. A fix that is better covered by a deterministic test
is marked as such rather than dressed up as a property.

## Now generative (Rust)

| Fixed bug                                           | Invariant                                                                                                                                   |
| --------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| `186da38` npm key rotation / retired-key expiry     | `rfc3339_before` is a strict order; `Z`, `+00:00` and offsets naming one instant compare equal; parsing is total                            |
| `9cff42d` malformed checksum rows silently dropped  | `sum_row` round-trips a generated 64-hex row; lenient and strict parsers agree; the strict parser rejects a bad hex digit at every position |
| `59219c8` channel dates walked back after a bad day | `days_from_civil` and `civil_from_days` are inverses; every rendered date parses; impossible dates are rejected (found `2026-02-29`)        |
| `62345e3` freethreaded/GIL version confusion        | generated archives round-trip through `newest`; `version_key` round-trips numeric parts                                                     |
| `13d8905` Elm `-0` suffix compared as a version     | `compiler_version` strips exactly one `-0` from a generated release                                                                         |
| `9cff42d` release assets trusted without a digest   | `release_url` percent-encodes every `+`; `hash_of` finds its row or names the missing file                                                  |

## Better as deterministic checks

`52210c7` (pnpm major), `067a8cf` (Go minimum line), `dca6d81` (Zig minimum),
`f7f3ebf` (Poetry caret) and `fb966eb` (doctor's semver) all live in Nix
resolution functions or need a differential harness against Nix's parsers.
They are checked by `tests/*/default.nix` and by the text checks in
`crates/init/tests/sync.rs`, not by a Rust generator. `be445aa` (ETXTBSY
retry), `2814e14` (error wording), `e92ee8e` (golden flakes) and the CI/docs
fixes have no meaningful input space.

## Remaining

A stricter claim would need generators for the Nix resolution functions
themselves (`lib/{node,python,go,zig,rust}/toolchain.nix`) and a shared oracle
between the Rust and Nix semver/PEP 440 parsers. Neither is a Rust property
test today, so the table above deliberately does not claim "every bug".
