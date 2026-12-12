{ inputs, ... }:
{
  perSystem =
    { pkgs, ... }:
    let
      # NOTE: Duplicated because this is in a separate flake-parts partition
      # than ./packages.nix
      mkZed = import ../toolchain.nix { inherit inputs; };
      zed-editor = mkZed pkgs;

      # Fork: no docs tooling (mdBook, docs-preprocessor), a11y tooling, musl
      # cross-compilation, corgi or build-timings wrapper. docs-preprocessor in
      # particular is built from zed-editor's crane artifacts, which embed the
      # commit, so every new commit recompiled all dependencies on shell load.
      rustBin = inputs.rust-overlay.lib.mkRustBin { } pkgs;
      rustToolchain = rustBin.fromRustupToolchainFile ../../rust-toolchain.toml;

      baseEnv =
        (zed-editor.overrideAttrs (attrs: {
          passthru.env = attrs.env;
        })).env; # exfil `env`; it's not in drvAttrs

      defaultShell = (pkgs.mkShell.override { inherit (zed-editor) stdenv; }) {
        name = "zed-editor-dev";
        inputsFrom = [ zed-editor ];

        # The cc-wrapper setup hook exports CC=clang, but rust-overlay's toolchain
        # puts gcc first on PATH, so rustc links through gcc. Build scripts that
        # add clang-only flags when CC is exactly "clang" (e.g. alloca's -flto)
        # then produce objects gcc can't link. A full path avoids that.
        shellHook = ''
          export CC="${zed-editor.stdenv.cc}/bin/clang"
        '';

        packages = with pkgs; [
          rustToolchain # cargo, rustc, and rust-toolchain.toml components included
          cargo-nextest
          cargo-shear

          # `build.nix` adds this to the `zed-editor` wrapper (see `postFixup`)
          # we'll just put it on `$PATH`:
          nodejs_22
        ];

        env =
          (removeAttrs baseEnv [
            "LK_CUSTOM_WEBRTC" # download the staticlib during the build as usual
            "ZED_UPDATE_EXPLANATION" # allow auto-updates
            "CARGO_PROFILE" # let you specify the profile
            "TARGET_DIR"
          ])
          // {
            # note: different than `$FONTCONFIG_FILE` in `build.nix` – this refers to relative paths
            # outside the nix store instead of to `$src`
            FONTCONFIG_FILE = pkgs.makeFontsConf {
              fontDirectories = [
                "./assets/fonts/lilex"
                "./assets/fonts/ibm-plex-sans"
              ];
            };
            PROTOC = "${pkgs.protobuf}/bin/protoc";
          }
          // pkgs.lib.optionalAttrs pkgs.stdenv.hostPlatform.isLinux {
            # Dev shells have no installed output; its rpath would embed the checkout.
            NIX_NO_SELF_RPATH = "1";
          };
      };
    in
    {
      devShells.default = defaultShell;
    };
}
