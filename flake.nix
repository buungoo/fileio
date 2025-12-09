{
  description = "fileio development environment";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = nixpkgs.legacyPackages.${system};

        # Fetch YOLOv7 weights
        yolov7-weights = pkgs.fetchurl {
          url = "https://github.com/hank-ai/darknet/releases/download/v2.0/yolov7.weights";
          sha256 = "sha256-Ts98oT7FA57Ht5sPJbFW/aXq+BnWwrtoKLpV/k+SgzI=";
        };

        # Fetch YOLOv7 config
        yolov7-cfg = pkgs.fetchurl {
          url = "https://codeberg.org/CCodeRun/darknet/raw/branch/master/cfg/yolov7.cfg";
          sha256 = "sha256-FuZvp6R7NxvjwfavuaiovNrW7fJEOwNmkYaKJfVrDLI=";
        };
      in
      {
        devShells.default = pkgs.mkShell {
          buildInputs = with pkgs; [
            cargo
            rustc
            rust-analyzer
            rustfmt
            clippy
            llvmPackages.libclang
            llvm
            opencv
            pkg-config
          ];

          RUST_SRC_PATH = "${pkgs.rust.packages.stable.rustPlatform.rustLibSrc}";
          LIBCLANG_PATH = "${pkgs.llvmPackages.libclang.lib}/lib";
          YOLOV7_WEIGHTS = "${yolov7-weights}";
          YOLOV7_CFG = "${yolov7-cfg}";
        };
      }
    );
}
