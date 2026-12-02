{ self, lib, crane }:
{
  libs = final: prev: rec {
    myLib = import ./lib.nix { inherit self lib; pkgs = final; };
    craneLib = (crane.mkLib prev).overrideToolchain myLib.rustToolchain;
  };
}
