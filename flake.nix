{
  outputs = { self, nixpkgs }:
    let
      forPkgs = f: nixpkgs.lib.mapAttrs f nixpkgs.legacyPackages;
    in
    {
      packages = forPkgs (_: pkgs: {
        default = pkgs.callPackage ./package.nix { };
      });
      devShells = forPkgs (system: pkgs: {
        default = pkgs.mkShell {
          packages = [ pkgs.rustfmt ];
          inputsFrom = [ self.packages.${system}.default ];
        };
      });
    };
}
