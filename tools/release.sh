#!/usr/bin/env bash
set -euo pipefail
. "$(dirname "$0")/env.sh"

VERSION="$(tr -d '[:space:]' < "$IIW/VERSION")"
SRC="$IIW/dist/ii-windows"
OUT="$IIW/dist/release"
SETUP="${SETUP_EXE:-$IIW/installer/target/x86_64-pc-windows-msvc/release/riceport-setup.exe}"
[ -d "$SRC" ] || { echo "no dist/ii-windows - run tools/deploy-ii.sh first" >&2; exit 1; }

CARGO_VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' "$IIW/installer/Cargo.toml" | head -n1)"
if [ "$CARGO_VERSION" != "$VERSION" ]; then
	echo "installer/Cargo.toml says $CARGO_VERSION, VERSION says $VERSION" >&2
	exit 1
fi

if [ "${GITHUB_REF_TYPE:-}" = tag ] && [ "$GITHUB_REF_NAME" != "v$VERSION" ]; then
	echo "VERSION says $VERSION, expected tag v$VERSION instead of $GITHUB_REF_NAME" >&2
	exit 1
fi

if [ "${SKIP_SETUP_BUILD:-}" != 1 ]; then
	(cd "$IIW/installer" && cargo xwin build --release --target x86_64-pc-windows-msvc -p riceport-setup)
fi
[ -f "$SETUP" ] || { echo "no $SETUP" >&2; exit 1; }
for entry in qsw.exe qs.exe qs-window-helper.exe qs-window-park.dll config/ii/shell.qml; do
	[ -f "$SRC/$entry" ] || { echo "no $SRC/$entry" >&2; exit 1; }
done
if [ "$ARCH" = x64 ]; then
	for entry in qs-dwm-clip-host.exe qs-dwm-clip.dll; do
		[ -f "$SRC/$entry" ] || { echo "no $SRC/$entry" >&2; exit 1; }
	done
fi

STAGE="$IIW/build/release-stage"
rm -rf "$STAGE"
mkdir -p "$STAGE" "$OUT"

(cd "$SRC" && find . -mindepth 1 -maxdepth 1 ! -name testconfigs ! -name install.ps1 ! -name uninstall.ps1 -print0) |
	while IFS= read -r -d '' entry; do
		cp -a "$SRC/${entry#./}" "$STAGE/"
	done
printf '%s\n' "$VERSION" > "$STAGE/VERSION"
cp -f "$SETUP" "$STAGE/riceport-setup.exe"

if [ "$ARCH" = x64 ]; then
	ZIP="riceport-$VERSION.zip"
else
	ZIP="riceport-$VERSION-$ARCH.zip"
fi
rm -f "$OUT/$ZIP" "$OUT/$ZIP.sha256"
if command -v zip >/dev/null; then
	(cd "$STAGE" && zip -rqX "$OUT/$ZIP" .)
else
	"${PYTHON:-python3}" "$IIW/tools/zipdir.py" "$STAGE" "$OUT/$ZIP"
fi
(cd "$OUT" && sha256sum "$ZIP" > "$ZIP.sha256")
cp -f "$SETUP" "$OUT/riceport-setup.exe"

echo "release $VERSION ($ARCH) in $OUT:"
(cd "$OUT" && ls -l "$ZIP" "$ZIP.sha256" riceport-setup.exe)
