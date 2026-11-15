{
  description = "Graphics Lab: reproducible graphics correctness experiments";

  inputs = {
    # Exact public compiler inputs copied from Systems Lab at
    # 19912f1c0e6fab744a11b93b0eb05b94fd19f857; no consumer code is imported.
    nixpkgs.url = "github:NixOS/nixpkgs/ac588ef1c914865dad517b337ea0eb9694a4021c";
    rust-overlay = {
      url = "github:oxalica/rust-overlay/89750a2ef1c6a44db9f4251b16c23deffdcfddff";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, rust-overlay }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" "x86_64-darwin" "aarch64-darwin" ];
      forAllSystems = nixpkgs.lib.genAttrs systems;
      pkgsFor = system: import nixpkgs {
        inherit system;
        overlays = [ rust-overlay.overlays.default ];
      };
      toolchainFor = pkgs: pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
      platformFor = pkgs: pkgs.makeRustPlatform {
        cargo = toolchainFor pkgs;
        rustc = toolchainFor pkgs;
      };
    in {
      packages = forAllSystems (system:
        let
          pkgs = pkgsFor system;
          package = (platformFor pkgs).buildRustPackage {
            pname = "graphics-lab";
            version = "0.1.0";
            src = self;
            cargoLock.lockFile = ./Cargo.lock;
            doCheck = true;
            cargoTestFlags = [ "--all-targets" ];
            meta = {
              description = "Deterministic pixel correctness reference experiment";
              mainProgram = "graphics-lab";
            };
          };
        in {
          default = package;
          graphics-lab = package;
        });

      apps = forAllSystems (system: {
        default = {
          type = "app";
          program = "${self.packages.${system}.default}/bin/graphics-lab";
        };
      });

      devShells = forAllSystems (system:
        let pkgs = pkgsFor system;
        in {
          default = pkgs.mkShell {
            packages = [ (toolchainFor pkgs) pkgs.git pkgs.jq pkgs.ripgrep pkgs.nixfmt ];
          };
        });

      formatter = forAllSystems (system: (pkgsFor system).nixfmt);

      checks = forAllSystems (system:
        let pkgs = pkgsFor system;
        in {
          package-and-tests = self.packages.${system}.default;
          rust-quality = pkgs.runCommand "graphics-lab-rust-quality" {
            nativeBuildInputs = [ (toolchainFor pkgs) pkgs.stdenv.cc ];
          } ''
            cp -R ${self} source
            chmod -R u+w source
            cd source
            export CARGO_HOME="$TMPDIR/cargo-home"
            export CARGO_TARGET_DIR="$TMPDIR/target"
            mkdir -p "$CARGO_HOME"
            cargo fmt --all -- --check
            cargo clippy --offline --locked --all-targets -- -D warnings
            cargo test --offline --locked --doc
            touch "$out"
          '';
        });
    };
}
