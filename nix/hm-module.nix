# Home-manager module for Monteblanc speech-to-text
#
# Provides a systemd user service for autostart.
# Usage: imports = [ monteblanc.homeManagerModules.default ];
#        services.monteblanc.enable = true;
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.services.monteblanc;
in
{
  options.services.monteblanc = {
    enable = lib.mkEnableOption "Monteblanc speech-to-text user service";

    package = lib.mkOption {
      type = lib.types.package;
      defaultText = lib.literalExpression "monteblanc.packages.\${system}.monteblanc";
      description = "The Monteblanc package to use.";
    };
  };

  config = lib.mkIf cfg.enable {
    systemd.user.services.monteblanc = {
      Unit = {
        Description = "Monteblanc speech-to-text";
        After = [ "graphical-session.target" ];
        PartOf = [ "graphical-session.target" ];
      };
      Service = {
        ExecStart = "${cfg.package}/bin/monteblanc";
        Restart = "on-failure";
        RestartSec = 5;
      };
      Install.WantedBy = [ "graphical-session.target" ];
    };
  };
}
