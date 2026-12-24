{
  description = "TypeScript (Effect 4.x & Effect UI) Architecture Standard devShell & checks";

  inputs = {
    nixpkgs.url = "https://channels.nixos.org/nixos-unstable/nixexprs.tar.xz";
  };

  outputs =
    { self, nixpkgs, ... }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      forAllSystems = nixpkgs.lib.genAttrs systems;
    in
    {
      devShells = forAllSystems (
        system:
        let
          pkgs = import nixpkgs { inherit system; };
        in
        {
          default = pkgs.mkShell {
            packages = [
              pkgs.just
              pkgs.nodejs_22
              pkgs.pnpm
              pkgs.biome
            ];
          };
        }
      );

      checks = forAllSystems (
        system:
        let
          pkgs = import nixpkgs { inherit system; };
        in
        {
          default =
            pkgs.runCommand "check-ts-architecture"
              {
                nativeBuildInputs = [ pkgs.nodejs_22 ];
              }
              ''
                cd ${self}
                node packages/checks/src/check.mjs
                node --test packages/kit/tests/*.test.ts packages/checks/tests/*.test.mjs
                touch "$out"
              '';
        }
      );
    };
}
