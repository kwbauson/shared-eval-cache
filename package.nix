{ rustPlatform
, lib
}:
let
  cargoTOML = lib.importTOML ./Cargo.toml;
in
rustPlatform.buildRustPackage (finalAttrs: {
  pname = "shared-eval-cache";
  inherit (cargoTOML.package) version;
  src = ./.;
  cargoLock.lockFile = "${finalAttrs.src}/Cargo.lock";
})
