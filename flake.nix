{
  description = "Hope:RE - AI art protection desktop app";

  inputs = {
    flake-parts.url = "github:hercules-ci/flake-parts";
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  outputs = inputs @ {flake-parts, ...}:
    flake-parts.lib.mkFlake {inherit inputs;} {
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];

      perSystem = {pkgs, ...}: let
        libraries = with pkgs; [
          atk
          cairo
          dbus
          gdk-pixbuf
          glib
          gtk3
          harfbuzz
          libsoup_3
          libx11
          openssl
          pango
          webkitgtk_4_1
        ];
      in {
        formatter = pkgs.alejandra;

        devShells.default = pkgs.mkShell {
          name = "hope-re";

          packages = with pkgs; [
            cargo
            cargo-tauri
            clippy
            git
            lefthook
            nodejs_24
            pkg-config
            pnpm_11
            rustc
            rustfmt
          ];

          buildInputs = libraries;

          shellHook = ''
            export XDG_DATA_DIRS="${pkgs.gsettings-desktop-schemas}/share/gsettings-schemas/${pkgs.gsettings-desktop-schemas.name}:''${XDG_DATA_DIRS:-}"
            export LD_LIBRARY_PATH="${pkgs.lib.makeLibraryPath libraries}:''${LD_LIBRARY_PATH:-}"
            export GDK_BACKEND="''${GDK_BACKEND:-wayland,x11}"
            export WEBKIT_DISABLE_DMABUF_RENDERER="''${WEBKIT_DISABLE_DMABUF_RENDERER:-1}"
          '';
        };
      };
    };
}
