{ inputs, ... }:
let
  perSystem =
    {
      self',
      inputs',
      lib,
      pkgs,
      ...
    }:
    let
      fenix = inputs'.fenix.packages.stable;
      craneLib = (inputs.crane.mkLib pkgs).overrideToolchain fenix.toolchain;

      src = craneLib.cleanCargoSource ./.;
      inherit (craneLib.crateNameFromCargoToml { inherit src; }) pname version;

      args = {
        inherit src;
        strictDeps = true;
      };

      cargoArtifacts = craneLib.buildDepsOnly args;

      pixelart = craneLib.buildPackage {
        inherit pname version cargoArtifacts;
        inherit (args) src strictDeps;
      };

      fmtt = pkgs.writeShellApplication {
        name = "fmtt";
        text = ''${lib.getExe self'.formatter} "$@"'';
      };
    in
    {
      packages = {
        inherit pixelart;
        default = pixelart;
      };

      checks = {
        lint = craneLib.cargoClippy {
          inherit cargoArtifacts pname version;
          inherit (args) src strictDeps;
          cargoClippyExtraArgs = "--keep-going --all-targets -- -Dwarnings";
        };
      };

      treefmt = {
        projectRootFile = ".git/config";
        programs = {
          alejandra.enable = true;
          rustfmt = {
            enable = true;
            package = inputs'.fenix.packages.minimal.rustfmt;
          };
          typos.enable = true;
          taplo.enable = true;
        };
        settings.excludes = [ ".direnv/*" ];
      };

      devShells.default = craneLib.devShell {
        packages = [
          fmtt
          pkgs.cargo-expand
          pkgs.cargo-sort-derives
          pkgs.just
          fenix.toolchain
          self'.packages.pixelart
        ];
        RUST_SRC_PATH = "${fenix.rust-src}/lib/rustlib/src/rust/library";
      };
    };
in
{
  inherit perSystem;
  imports = [ inputs.treefmt-nix.flakeModule ];
}
