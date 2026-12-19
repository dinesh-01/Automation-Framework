#!/usr/bin/env bash
# Builds the Rust Slim server and starts FitNesse.
#
#   ./run-fitnesse.sh                         start the wiki on http://localhost:4443
#   ./run-fitnesse.sh FrontPage.UiCases       run one suite or test page and exit
#                                             (exit code = number of failed pages)
#
# Environment: FITNESSE_PORT (default 4443), JAVA_HOME (JDK 25 or newer),
# HEADLESS=true to run every browser headless.
set -euo pipefail

FITNESSE_VERSION=20261101
FITNESSE_SHA256=f32b484483e639b4a083d29b2f816268288c28ab945bc0ee3b3c1a6820df68a9
THEME_VERSION=2.1.0-BETA-1
THEME_SHA256=ff1cc26e1de560c207afe4a8e6580207fa9ccc97d7974744f63ab0760aa60f23
MAVEN_CENTRAL=https://repo1.maven.org/maven2

cd "$(dirname "$0")"
PORT="${FITNESSE_PORT:-4443}"

echo "Building the Rust Slim server (automation-core)..."
cargo build --release --quiet --manifest-path ../Cargo.toml -p automation-core

fetch() {
  local url="$1" target="$2" sha="$3"
  if [ ! -f "$target" ]; then
    echo "Downloading $(basename "$target")..."
    curl -fsSL -o "$target.part" "$url"
    mv "$target.part" "$target"
  fi
  if ! echo "$sha  $target" | shasum -a 256 -c --status; then
    rm -f "$target"
    echo "Checksum mismatch for $target; deleted it. Run the script again." >&2
    exit 1
  fi
}

mkdir -p lib
fetch "$MAVEN_CENTRAL/org/fitnesse/fitnesse/$FITNESSE_VERSION/fitnesse-$FITNESSE_VERSION-standalone.jar" \
  "lib/fitnesse-$FITNESSE_VERSION-standalone.jar" "$FITNESSE_SHA256"
fetch "$MAVEN_CENTRAL/nl/praegus/fitnesse-bootstrap-plus-theme/$THEME_VERSION/fitnesse-bootstrap-plus-theme-$THEME_VERSION.jar" \
  "lib/fitnesse-bootstrap-plus-theme-$THEME_VERSION.jar" "$THEME_SHA256"

# Cursor discovers agent skills in .cursor/skills when fitnesse-tests is opened as the workspace.
mkdir -p .cursor/skills/automation-core
cp -R ../automation-core/skills/. .cursor/skills/automation-core/

JAVA="java"
if [ -n "${JAVA_HOME:-}" ]; then
  JAVA="$JAVA_HOME/bin/java"
fi
CLASSPATH="lib/fitnesse-$FITNESSE_VERSION-standalone.jar:lib/fitnesse-bootstrap-plus-theme-$THEME_VERSION.jar"

if [ $# -gt 0 ]; then
  page="$1"
  case "$page" in *\?*) ;; *) page="$page?suite&format=text" ;; esac
  exec "$JAVA" -cp "$CLASSPATH" fitnesseMain.FitNesseMain -p "$PORT" -d "$PWD" -l . -c "$page"
fi

echo "Starting FitNesse at http://localhost:$PORT"
exec "$JAVA" -cp "$CLASSPATH" fitnesseMain.FitNesseMain -p "$PORT" -d "$PWD" -l .
