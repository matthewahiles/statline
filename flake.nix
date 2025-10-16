{
  description = "Fast streaming statistics calculator for numerical data";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    crane.url = "github:ipetkov/crane";
  };

  outputs =
    {
      self,
      nixpkgs,
      crane,
      ...
    }:
    let
      supportedSystems = [ "x86_64-linux" "aarch64-linux" "x86_64-darwin" "aarch64-darwin" ];
      
      forEachSystem = f: nixpkgs.lib.genAttrs supportedSystems (system: f {
        pkgs = nixpkgs.legacyPackages.${system};
        inherit system;
      });
    in
    {
      packages = forEachSystem ({ pkgs, system }: 
        let
          craneLib = crane.mkLib pkgs;

          commonArgs = {
            src = craneLib.cleanCargoSource ./.; 
            strictDeps = true;

            buildInputs = [] ++ pkgs.lib.optionals pkgs.stdenv.isDarwin [
              pkgs.libiconv
            ];

            nativeBuildInputs = [ pkgs.cacert ];
            SSL_CERT_FILE = "${pkgs.cacert}/etc/ssl/certs/ca-bundle.crt";
          };

          statline = craneLib.buildPackage (
            commonArgs
            // {
              cargoArtifacts = craneLib.buildDepsOnly commonArgs;
            }
          );
        in
        {
          default = statline;
        }
      );

      checks = forEachSystem ({ pkgs, system }: {
        inherit (self.packages.${system}) default;
      });

      apps = forEachSystem ({ pkgs, system }: {
        default = {
          type = "app";
          program = "${self.packages.${system}.default}/bin/statline";
        };
      });

      devShells = forEachSystem ({ pkgs, system }:
        let
          craneLib = crane.mkLib pkgs;
        in
        {
          default = craneLib.devShell {
            checks = self.checks.${system};
            packages = [];
          };
        }
      );
    };
}

