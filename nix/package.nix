{
  lib,
  stdenv,
  rustPlatform,
  fetchPnpmDeps,
  pnpmConfigHook,
  pnpm_12,
  nodejs_26,
  cargo-tauri,
  pkg-config,
  wrapGAppsHook3,
  makeBinaryWrapper,
  glib-networking,
  gst_all_1,
  libsoup_3,
  openssl,
  webkitgtk_4_1,
}:

rustPlatform.buildRustPackage (finalAttrs: {
  pname = "splicerr";
  version = (lib.importJSON ../package.json).version;

  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../package.json
      ../pnpm-lock.yaml
      ../pnpm-workspace.yaml
      ../vite.config.js
      ../tsconfig.json
      ../src
      ../static
      (lib.fileset.difference ../src-tauri (
        lib.fileset.unions [
          (lib.fileset.maybeMissing ../src-tauri/target)
          (lib.fileset.maybeMissing ../src-tauri/gen/schemas)
        ]
      ))
    ];
  };

  pnpmDeps = fetchPnpmDeps {
    inherit (finalAttrs) pname version src;
    pnpm = pnpm_12;
    fetcherVersion = 5;
    hash = "sha256-MJeUlQw78HIkqHaZfi5cmFvtAHvVavdoq/+7b2vfqp0=";
  };

  cargoRoot = "src-tauri";
  buildAndTestSubdir = finalAttrs.cargoRoot;

  cargoLock = {
    lockFile = ../src-tauri/Cargo.lock;
    outputHashes = {
      "drag-2.1.1" = "sha256-Seo9NcF5NFY10frVsJgrJQD6jIcIQ3Vwgl7KcROZK6k=";
    };
  };

  nativeBuildInputs = [
    pnpmConfigHook
    pnpm_12
    nodejs_26
    cargo-tauri.hook
    pkg-config
  ]
  ++ lib.optionals stdenv.hostPlatform.isLinux [ wrapGAppsHook3 ]
  ++ lib.optionals stdenv.hostPlatform.isDarwin [ makeBinaryWrapper ];

  buildInputs =
    [ openssl ]
    ++ lib.optionals stdenv.hostPlatform.isLinux [
      glib-networking
      libsoup_3
      webkitgtk_4_1
      gst_all_1.gstreamer
      gst_all_1.gst-plugins-base
      gst_all_1.gst-plugins-good
      gst_all_1.gst-plugins-bad
    ];

  doCheck = false;

  postInstall = lib.optionalString stdenv.hostPlatform.isDarwin ''
    makeWrapper "$out/Applications/Splicerr.app/Contents/MacOS/splicerr" "$out/bin/splicerr"
  '';

  meta = {
    description = "Browse and download samples from Splice";
    homepage = "https://github.com/Robert-K/splicerr";
    mainProgram = "splicerr";
    platforms = lib.platforms.linux ++ lib.platforms.darwin;
  };
})
