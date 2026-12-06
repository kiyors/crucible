# The public toolchain API: the blaze release pinned in data/blaze/blaze.json.
#
# blaze is a cargo-compatible Rust build tool with its own compiler and
# linker (`blaze build|check|run|test|clean`; other cargo commands are not
# blaze's yet) and its own pinned Rust nightly, not the toolchain it runs
# inside. It is experimental; keep cargo or CI as the final word. Upstream
# publishes no x86_64-linux binary, so blaze is offered only where it ships:
# `systems`. `crucible update blaze` refreshes the pin; no hash is needed.
{
  lib,
  pkgs,
}:
let
  blazeFor = pkgs.callPackage ./blaze.nix { };
  assertNative = import ../common/cross.nix { inherit lib pkgs; };

  # The Nix systems blaze publishes a release binary for, in
  # lib/common/systems.nix order. Not all systems crucible supports.
  systems = import ./systems.nix;

  pinned = lib.importJSON ../../data/blaze/blaze.json;

  # "latest" or the pinned version itself; anything else is an error rather
  # than a silent substitution, like the other pins.
  resolve =
    { version }:
    let
      spec = lib.trim version;
    in
    if spec == "latest" || spec == pinned.version then
      pinned
    else
      throw ''
        crucible: blaze "${spec}" is not pinned; the pin is ${pinned.version}.
        Use version = "latest". Only versions in this flake's pinned data are
        supported: wait for the next scheduled crucible update, or, if you
        maintain the pins yourself, use `#crucible-full` and run
        `crucible update blaze`.
      '';
in
{
  inherit systems;

  toolchain =
    {
      version ? "latest",
    }:
    assert (assertNative "blaze" "");
    blazeFor (resolve {
      inherit version;
    });
}
