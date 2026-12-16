# Installing bonsai

A complete install is one command. You need Nix on Linux (`x86_64` or
`aarch64`); if you don't have it, install it from
<https://nixos.org/download/>.

```sh
nix profile add github:ineptalchemist/BONSAI
```

(On older Nix without `profile add`, use `nix profile install`.)

That puts all four commands on your `PATH`: `bonsai` (the CLI),
`bonsai-viewer` (the web UI), `bonsai-watch`, and `bonsai-mcp`. If `bonsai`
is not found afterwards, open a new shell or add Nix's profile bin directory
to your `PATH` (`~/.nix-profile/bin`).

## Run the CLI

Every store ("Trunk") is independent. Create one and put something in it:

```sh
bonsai plant demo
bonsai --author human believe "mixing tasks hurts retrieval"
bonsai --author human topic retrieval --name "Retrieval"
bonsai fold
```

Writes always name an author (`--author human`, `agent`, or `root`). `plant`
also makes `demo` the current Trunk, so later commands use it unless you pass
`--trunk <name>`. See `bonsai --help` and `README.md` for the rest.

## Start the viewer

Point the viewer at the Trunk and open it in your browser:

```sh
bonsai-viewer --trunk demo --open
```

It prints `bonsai-viewer listening on http://127.0.0.1:4321/` and stays in the
foreground until you press Ctrl+C. Without `--open`, visit that URL yourself.

- `--trunk <name>` selects a registered Trunk. If omitted, the viewer uses the
  current Trunk (or the only Trunk, if there is just one).
- `--root <path>` opens a store directory directly, bypassing the registry
  (e.g. `--root ~/.local/share/bonsai/demo`).
- `--port <n>` changes the port if 4321 is taken.
- The viewer binds loopback only by default. `--host` with a non-loopback
  address is refused unless you also pass `--allow-remote`; it serves your
  store without authentication.

## Without installing

You can try either binary straight from the flake:

```sh
nix run github:ineptalchemist/BONSAI -- --help
nix run github:ineptalchemist/BONSAI#bonsai-viewer -- --trunk demo --open
```

## Updating or removing

```sh
nix profile upgrade --all     # fetch the latest flake revision
nix profile list              # find the installed element's name
nix profile remove <element>
```
