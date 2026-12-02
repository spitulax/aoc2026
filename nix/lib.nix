{ self
, pkgs
, lib
}: {
  rustToolchain = pkgs: pkgs.rust-bin.stable.latest.default;
}
