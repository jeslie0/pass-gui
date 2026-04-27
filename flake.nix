{
  description = "A very basic flake providing a rust dev shell.";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
  };

  outputs =
    { self, nixpkgs }:
    let
      supportedSystems = [
        "aarch64-linux"
        "x86_64-linux"
        "aarch64-darwin"
        "x86_64-darwin"
      ];

      forAllSystems = nixpkgs.lib.genAttrs supportedSystems;

      nixpkgsFor = forAllSystems (
        system:
        import nixpkgs {
          inherit system;
          overlays = [ ];
        }
      );

      cargoFile = builtins.fromTOML (builtins.readFile "${self}/Cargo.toml");
    in
    {
      overlays = { };

      checks = forAllSystems (
        system:
        let
          pkgs = nixpkgsFor.${system};
        in
        { }
      );

      packages = forAllSystems (
        system:
        let
          pkgs = nixpkgsFor.${system};
        in
        {
          default = pkgs.rustPlatform.buildRustPackage (finalAttrs: {
            pname = cargoFile.package.name;
            version = cargoFile.package.version;
            src = ./.;
            cargoLock.lockFile = ./Cargo.lock;
            buildInputs = [
              pkgs.libxkbcommon
              pkgs.wayland
              pkgs.libGL
              pkgs.mesa
            ];
          });

          deb = pkgs.rustPlatform.buildRustPackage (finalAttrs: {
            pname = "pass-gui-deb";
            version = cargoFile.package.version;
            src = ./.;
            cargoLock.lockFile = ./Cargo.lock;
            buildInputs = [
              pkgs.libxkbcommon
              pkgs.wayland
              pkgs.libGL
              pkgs.mesa
            ];
          });
          buildPhase = "cargo build --release; cargo deb";
          installPhase = "mkdir -p $out; cp target/debian/*.deb $out/";
        }
      );

      devShell = forAllSystems (
        system:
        let
          pkgs = nixpkgsFor.${system};
          fhs = pkgs.buildFHSEnv {
            name = "deb-build-env";

            targetPkgs =
              pkgs: with pkgs; [
                cargo
                rustc
                pkg-config

                # runtime deps
                glibc
                libxkbcommon
                libGL
                wayland
              ];
            extraOutputsToInstall = [ "bin" "lib" ];


            runScript = "bash";
          };
          shell = pkgs.mkShell {
            shellHook = ''
              export LD_LIBRARY_PATH=${pkgs.wayland}/lib:$LD_LIBRARY_PATH
              export LD_LIBRARY_PATH=${pkgs.libxkbcommon}/lib:$LD_LIBRARY_PATH
              export LD_LIBRARY_PATH=${pkgs.libGL}/lib:$LD_LIBRARY_PATH
            '';
            inputsFrom = [
              self.outputs.packages.${system}.default
            ]; # Include build inputs from packages in
            # this list
            packages = [
              pkgs.cargo
              pkgs.rustc
              pkgs.rust-analyzer
              pkgs.rustfmt
              pkgs.libxkbcommon
              pkgs.pkg-config
              pkgs.wayland
              pkgs.libGL
              pkgs.mesa
            ]; # Extra packages to go in the shell
          };
        in
        fhs
      );
    };
}
