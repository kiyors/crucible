# The public toolchain API: the Laravel CLI release pinned in
# data/laravel/laravel.json.
#
# Upstream ships a single active CLI line (`laravel/cli-releases`), so one pin
# is kept, the latest release.
{
  lib,
  pkgs,
}:
let
  laravelFor = pkgs.callPackage ./laravel.nix { };
  assertNative = import ../common/cross.nix { inherit lib pkgs; };
  pinned = lib.importJSON ../../data/laravel/laravel.json;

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
        crucible: laravel "${spec}" is not pinned; the pin is ${pinned.version}.
        Use version = "latest". Only versions in this flake's pinned data are
        supported: wait for the next scheduled crucible update, or, if you
        maintain the pins yourself, use `#crucible-full` and run
        `crucible update laravel`.
      '';
in
{
  toolchain =
    {
      version ? "latest",
    }:
    assert (assertNative "laravel" "");
    laravelFor (resolve {
      inherit version;
    });
}
