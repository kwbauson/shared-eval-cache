{ rustPlatform
, pkg-config
, nix
, lib
}:
let
  cargoTOML = lib.importTOML ./Cargo.toml;
in
rustPlatform.buildRustPackage (finalAttrs: {
  pname = "shared-eval-cache";
  inherit (cargoTOML.package) version;
  src = lib.fileset.toSource {
    root = ./.;
    fileset = lib.fileset.unions [
      ./Cargo.toml
      ./Cargo.lock
      ./src
    ];
  };
  cargoLock.lockFile = "${finalAttrs.src}/Cargo.lock";
  nativeBuildInputs = [ pkg-config rustPlatform.bindgenHook ];
  buildInputs = [ nix ];
  meta.mainProgram = finalAttrs.pname;
})
