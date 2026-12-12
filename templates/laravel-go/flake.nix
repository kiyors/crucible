{
  description = "Laravel CLI (Go stack), Go, and Node.js pinned from crucible";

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
          # `laravel new --go`, `laravel dev`, and `laravel <command>` need Go and Node.js.
          default = pkgs.mkShell {
            packages = [
              (crucible.lib.${system}.laravel.toolchain { })
              (crucible.lib.${system}.go.toolchain { })
              (crucible.lib.${system}.node.toolchain { vitePlus = false; })
            ];
          };
        }
      );
    };
}
