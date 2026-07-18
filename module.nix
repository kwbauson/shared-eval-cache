{ lib, config, pkgs, ... }:
let
  name = "shared-eval-cache";
  cfg = config.services.${name};
  mkInternals = lib.mapAttrs (_: value: lib.mkOption {
    type = lib.types.anything;
    internal = true;
    readOnly = true;
    visible = false;
    default = value;
  });
in
{
  options.services.${name} = {
    enable = lib.mkEnableOption name;
    package = lib.mkOption {
      type = lib.types.package;
      default = pkgs.callPackage ./package.nix { };
    };
    settings = lib.mkOption {
      type = lib.types.attrs;
      default = {
        substituters = config.nix.settings.substituters or [ ] ++ config.nix.settings.extra-substituters or [ ];
      };
    };
  } // mkInternals {
    wrapper = pkgs.writeShellScriptBin cfg.package.meta.mainProgram ''
      exec ${lib.getExe cfg.package} ${cfg.cmdline} "$@"
    '';
    cmdline = lib.cli.toCommandLineShellGNU { isLong = _: true; } cfg.settings;
  };
  config = lib.mkIf cfg.enable {
    environment.systemPackages = [ cfg.wrapper ];
    services.redis.servers.${name} = {
      enable = true;
      unixSocketPerm = 666;
    };
    systemd.services."redis-${name}".serviceConfig.RuntimeDirectoryMode = lib.mkForce "755";
  };
}
