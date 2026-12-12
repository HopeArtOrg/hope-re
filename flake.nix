{
  description = "Hope:RE - AI art protection desktop app";

  inputs = {
    flake-parts.url = "github:hercules-ci/flake-parts";
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    nixpkgs-intel-mac.url = "github:NixOS/nixpkgs/nixpkgs-26.05-darwin";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = inputs @ {flake-parts, ...}:
    flake-parts.lib.mkFlake {inherit inputs;} {
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];

      perSystem = {system, ...}: let
        pkgs =
          if system == "x86_64-darwin"
          then inputs.nixpkgs-intel-mac.legacyPackages.${system}
          else inputs.nixpkgs.legacyPackages.${system};
        rust = (inputs.rust-overlay.lib.mkRustBin {} pkgs).stable."1.100.1".minimal.override {
          extensions = ["clippy" "rustfmt"];
        };
        platform = pkgs.stdenv.hostPlatform;
        binaryPlatform = "${platform.parsed.kernel.name}-${
          if platform.isAarch64
          then "arm64"
          else "x64"
        }";
        binaryPackage = pkgs.stdenvNoCC.mkDerivation;
        patchHooks = pkgs.lib.optional platform.isLinux pkgs.autoPatchelfHook;
        runtimeLibraries = pkgs.lib.optional platform.isLinux pkgs.stdenv.cc.cc.lib;
        node = binaryPackage rec {
          pname = "nodejs";
          version = "26.15.0";
          src = pkgs.fetchurl {
            url = "https://nodejs.org/dist/v${version}/node-v${version}-${binaryPlatform}.tar.xz";
            hash =
              {
                darwin-arm64 = "sha256-MBulQHrGhQmBRdVC7ry6eZN1lQZNS2WlepQyGCHCzx8=";
                darwin-x64 = "sha256-bqYuGRMVxTwxUeDijqS/fBcLcocndNNPnXF2tfQRqiI=";
                linux-arm64 = "sha256-nluFvPlNAU+heQoyFfnXKXStWDL6n5uUWfoB1BX9MK8=";
                linux-x64 = "sha256-jMouemfo59Ibp5KWOLGMWtHHejIpwRBbaH3RUit8P8Y=";
              }.${
                binaryPlatform
              };
          };
          nativeBuildInputs = patchHooks;
          buildInputs = runtimeLibraries;
          installPhase = ''
            mkdir -p "$out"
            cp -r bin include lib share "$out/"
          '';
        };
        pnpm = binaryPackage rec {
          pname = "pnpm";
          version = "12.29.0";
          src = pkgs.fetchurl {
            url = "https://registry.npmjs.org/@pnpm/exe.${binaryPlatform}/-/exe.${binaryPlatform}-${version}.tgz";
            hash =
              {
                linux-x64 = "sha512-mDruKCmsGUqjfdPn8UuE8f/AyzOnM4jOOcV+biMlUwTZ2JnmZJ2z0Jn0aszNxaMiBR7np8qKvUq+hp+zHYbTQQ==";
                linux-arm64 = "sha512-tejnXtwjwGTI/vmQU5oX5ixkL0EWtLh0Hdi2o+ULaMNxMHMX4nYmV6WXOI4btYxHpC1bz3vx9XhVl4urDg5I3g==";
                darwin-x64 = "sha512-/zm+wzVr5L3KUXobSRf7o2XKKxwF4wuD+b0XiuvvU2vRvRi8QsBgDr1YBkZekaHzl879Rnmqa1KJOxcriby0eA==";
                darwin-arm64 = "sha512-TORKHG9GItCv7/14kQ6zZXSn/bygexOmhQGQnGHNVMjOZnIGO//3tgyXFJGYUhsVCst9F3JllzvWfFikxpE9HA==";
              }.${
                binaryPlatform
              };
          };
          nativeBuildInputs = [pkgs.makeWrapper] ++ patchHooks;
          buildInputs = runtimeLibraries;
          installPhase = ''
            install -Dm755 pnpm "$out/bin/pnpm"
            ln -s pnpm "$out/bin/pn"
            makeWrapper "$out/bin/pnpm" "$out/bin/pnpx" --add-flag dlx
            ln -s pnpx "$out/bin/pnx"
          '';
        };
        libraries = with pkgs;
          [openssl]
          ++ lib.optionals platform.isLinux [
            atk
            cairo
            dbus
            gdk-pixbuf
            glib
            gtk3
            harfbuzz
            libsoup_3
            libx11
            pango
            webkitgtk_4_1
            xz
          ];
      in {
        formatter = pkgs.alejandra;

        devShells.default = pkgs.mkShell {
          name = "hope-re";

          packages = with pkgs; [
            cargo-tauri
            git
            lefthook
            node
            pkg-config
            pnpm
            rust
          ];

          buildInputs = libraries;

          shellHook = pkgs.lib.optionalString platform.isLinux ''
            export XDG_DATA_DIRS="${pkgs.gsettings-desktop-schemas}/share/gsettings-schemas/${pkgs.gsettings-desktop-schemas.name}:''${XDG_DATA_DIRS:-}"
            export LD_LIBRARY_PATH="${pkgs.lib.makeLibraryPath libraries}:''${LD_LIBRARY_PATH:-}"
            export GDK_BACKEND="''${GDK_BACKEND:-wayland,x11}"
            export WEBKIT_DISABLE_DMABUF_RENDERER="''${WEBKIT_DISABLE_DMABUF_RENDERER:-1}"
          '';
        };
      };
    };
}
