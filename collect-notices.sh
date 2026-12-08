#!/bin/bash
# Collect original notices from the same build environment as the binaries.
set -euo pipefail
export LC_ALL=C
cd /app
out=/out/THIRD_PARTY_NOTICES.txt
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
for target in i686-pc-windows-gnu x86_64-pc-windows-gnu; do
  cargo tree --locked --offline --target "$target" -e normal,build -f '{p} | {l}' > "$tmp/$target"
done
sed -nE 's/.*([[:space:]])([a-zA-Z0-9_-]+) v([^[:space:]]+).*/\2-\3/p' "$tmp/"*-pc-windows-gnu | sort -u > "$tmp/packages"
test -s "$tmp/packages"
{
  printf 'Editor XML APLIC — avisos de terceiros coletados no ambiente de compilação\n'
  printf 'Código próprio: The Unlicense; componentes externos mantêm suas licenças.\n'
  printf 'Inventário conservador; nem todo componente do toolchain integra os EXEs.\n'
  rustc -vV
  dpkg-query -W | grep -E 'mingw|^gcc|^libgcc|^binutils'
  cat "$tmp/"*-pc-windows-gnu
} > "$out"
append() {
  test -s "$1"
  printf '\n========== %s =========\n' "$2" >> "$out"
  sha256sum "$1" | cut -d' ' -f1 >> "$out"
  cat "$1" >> "$out"
  printf '\n' >> "$out"
}
while IFS= read -r package; do
  [[ "$package" == editor-xml-* ]] && continue
  shopt -s nullglob
  dirs=("$CARGO_HOME"/registry/src/*/"$package")
  test "${#dirs[@]}" -eq 1
  dir="${dirs[0]}"
  find "$dir" -type f \( -iname 'license*' -o -iname 'licence*' -o -iname 'copying*' -o -iname 'copyright*' -o -iname 'notice*' -o -iname 'unlicense*' -o -iname 'authors*' \) -print0 | sort -z > "$tmp/files"
  test -s "$tmp/files"
  while IFS= read -r -d '' file; do append "$file" "crates/$package/${file#"$dir"/}"; done < "$tmp/files"
done < "$tmp/packages"
sysroot=$(rustc --print sysroot)
for name in COPYRIGHT LICENSE-APACHE LICENSE-MIT; do
  append "$sysroot/share/doc/rust/$name" "Rust/$name"
done
for pkg in $(dpkg-query -W -f='${Package}\n' | grep -E 'mingw|^gcc|^libgcc|^binutils'); do
  append "/usr/share/doc/$pkg/copyright" "Debian/$pkg/copyright"
done
for file in /usr/share/common-licenses/*; do
  append "$file" "Debian/common-licenses/${file##*/}"
done
test -s "$out"
