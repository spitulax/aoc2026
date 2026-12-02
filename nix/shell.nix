{ pkgs
, myLib
, craneLib
, rust-analyzer
, cargo-nextest
}:
craneLib.devShell {
  name = "aoc2026-shell";
  buildInputs = [
    (myLib.rustToolchain pkgs)
    rust-analyzer
    cargo-nextest
  ];
}
