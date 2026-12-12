[← Back to README](../README.md) · [Templates](templates.md)

# Deno

Crucible packages official `denoland/deno` GitHub release builds.

## Toolchain attributes

| Attribute  | Value                         |
| ---------- | ----------------------------- |
| `.deno`    | The `deno` executable         |
| `.version` | Pinned release version string |

## API

```nix
crucible.lib.${system}.deno.toolchain {
  version ? "latest";  # newest pinned release, major ("2"), or exact pinned release
}
```

- Pinned in `data/deno/deno.json` and refreshed by `crucible update deno`; the pin holds the newest Deno 2, 2.9.9.
- Unpinned majors or releases fail at evaluation time instead of silently substituting another version.
- **No `fromDenoJson`:** `deno.json` / `deno.jsonc` pin dependencies and tasks, not the Deno runtime version itself. Pass `version = "2"` to stay on the 2.x line when newer majors are pinned.

## `devShell`

```nix
devShells.default = pkgs.mkShellNoCC {
  packages = [ (crucible.lib.${system}.deno.toolchain { }) ];
};
```
