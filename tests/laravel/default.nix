# Runs the pinned Laravel CLI and checks version resolution.
{ pkgs, crucible }:
let
  inherit (crucible.laravel) toolchain;
  inherit (pkgs) lib;
  pins = lib.importJSON ../../data/laravel/laravel.json;
  laravel = toolchain { };
  rejected = toolchain: !(builtins.tryEval toolchain.drvPath).success;

  # tryEval reports failure but not the thrown text, so assert the wording in
  # the source that throws it; the rejection below covers the error path.
  says =
    phrase:
    let
      source = builtins.readFile ../../lib/laravel/toolchain.nix;
      flat = lib.concatStringsSep " " (
        builtins.filter builtins.isString (builtins.split "[[:space:]]+" source)
      );
    in
    lib.strings.hasInfix phrase flat;
in
{
  laravel =
    pkgs.runCommand "crucible-check-laravel"
      {
        nativeBuildInputs = [ laravel ];
      }
      ''
        export HOME=$TMPDIR
        laravel --version | grep -qF "Laravel CLI ${pins.version}"
        laravel --help | grep -qF "Create a Laravel application"
        laravel new --help | grep -qF -- "--php"
        laravel new --help | grep -qF -- "--rust"
        laravel new --help | grep -qF -- "--go"
        touch $out
      '';

  # "latest" and the pinned version give the pin; nothing else does.
  laravel-resolve =
    assert laravel.version == pins.version;
    assert (toolchain { inherit (pins) version; }).version == pins.version;
    assert rejected (toolchain {
      version = "0.0.0";
    });
    assert says "Only versions in this flake's pinned data are supported";
    assert says "wait for the next scheduled crucible update";
    assert says "#crucible-full";
    assert says "crucible update laravel";
    pkgs.runCommand "crucible-check-laravel-resolve" { } "touch $out";
}
