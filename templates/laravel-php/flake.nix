{
  description = "Laravel CLI (PHP stack) and Node.js pinned from crucible, with PHP and Composer from nixpkgs";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
    crucible = {
      url = "github:kiyors/crucible";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    { nixpkgs, crucible, ... }:
    let
      # crucible pins toolchains for these systems; x86_64-darwin is not one.
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "aarch64-darwin"
      ];
      forAllSystems = nixpkgs.lib.genAttrs systems;
    in
    {
      devShells = forAllSystems (
        system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
        in
        {
          # laravel (laravel/cli) creates and runs PHP, Rust, and Go Laravel apps;
          # Node.js is pinned from crucible, with PHP and Composer from nixpkgs.
          default = pkgs.mkShellNoCC {
            packages = [
              (crucible.lib.${system}.laravel.toolchain { })
              (crucible.lib.${system}.node.toolchain { vitePlus = false; })
              pkgs.php
              pkgs.phpPackages.composer
            ];
          };
        }
      );
    };
}
