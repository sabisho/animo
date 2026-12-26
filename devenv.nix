{
  pkgs,
  lib,
  ...
}:

let
  # Runtime shared libraries loaded dynamically (`dlopen`) by anomalyco/rune on Linux.
  # Rune has zero link-time -dev dependencies on Linux for windowing/GPU/input.
  runeRuntimeLibs = with pkgs; [
    wayland
    libxkbcommon
    libxcb
    vulkan-loader
    fontconfig
    icu
    dbus
    libpulseaudio
    alsa-lib
    openssl
  ];

  runeRev = "fe9b5cfd5409a32d66958d3ecad4645197ae2c75";
  runeUrl = "https://github.com/anomalyco/rune";
  runeKitDir = "/home/sabisho/Projects/UI-Styles/NeoBrutalism/Rust-Library(RuneKit)";
in
{
  env = {
    RUNE_REPO_URL = runeUrl;
    RUNE_REV = runeRev;
    RUNE_REV_SHORT = builtins.substring 0 7 runeRev;
    RUNE_KIT_DIR = runeKitDir;
    LD_LIBRARY_PATH = lib.makeLibraryPath runeRuntimeLibs;
  };

  packages =
    with pkgs;
    [
      git
      pkg-config
      clang
      python3
      jq
      cargo-watch
    ]
    ++ runeRuntimeLibs;

  # Match anomalyco/rune + neo_brutalism_rune (Rust 1.99.1).
  languages.rust = {
    enable = true;
    channel = "stable";
    version = "1.99.1";
    components = [
      "rustc"
      "cargo"
      "clippy"
      "rustfmt"
      "rust-analyzer"
      "rust-src"
    ];
    targets = [
      "wasm32-unknown-unknown"
      "aarch64-linux-android"
      "armv7-linux-androideabi"
      "x86_64-linux-android"
    ];
  };

  scripts = {
    rune-apis.exec = ''
      if [ -n "''${RUNE_CHECKOUT_DIR:-}" ] && [ -d "$RUNE_CHECKOUT_DIR/crates" ]; then
        echo "=== Downloaded Rune checkout: $RUNE_CHECKOUT_DIR ==="
        ls -1 "$RUNE_CHECKOUT_DIR/crates" | paste -sd '  ' -
        echo ""
        echo "Docs: docs/RUNE_NATIVE_APIS.md | RuneKit: $RUNE_KIT_DIR/COMPONENT_CATALOG.md"
      else
        echo "Rune checkout for rev $RUNE_REV_SHORT not found in ~/.cargo/git/checkouts yet."
        echo "Run 'cargo fetch' or 'cargo check' once, then re-run 'rune-apis'."
      fi
    '';

    animo-check-deps.exec = ''
      echo "=== Workspace Dependencies (Golden Rule: 100% Rune-Native First) ==="
      cargo tree --workspace --depth 1
      echo ""
      echo "=== animo-core Isolation Check (MUST have zero rune UI / neo_brutalism_rune) ==="
      cargo tree -p animo-core
    '';
  };

  enterShell = ''
    export PATH="$HOME/.cargo/bin:$PATH"
    if [ -d /run/opengl-driver/lib ]; then
      export LD_LIBRARY_PATH="/run/opengl-driver/lib''${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
    fi
    if [ -z "''${SSL_CERT_FILE:-}" ] && [ -f /etc/ssl/certs/ca-bundle.crt ]; then
      export SSL_CERT_FILE="/etc/ssl/certs/ca-bundle.crt"
    fi
    RUNE_FOUND=$(ls -d "$HOME/.cargo/git/checkouts"/rune-*/"$RUNE_REV_SHORT" 2>/dev/null | head -n 1 || true)
    if [ -n "$RUNE_FOUND" ]; then
      export RUNE_CHECKOUT_DIR="$RUNE_FOUND"
    fi
    echo "Animo dev shell ready (Rust $(rustc --version | cut -d' ' -f2) · Rune @$RUNE_REV_SHORT)."
    echo "Golden Rule: check docs/RUNE_NATIVE_APIS.md or run 'rune-apis' before adding any crate."
  '';
}
