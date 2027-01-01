#!/usr/bin/env zsh
# Costruisce la versione web, edizione gratuita, in web/dist. I percorsi sono relativi: la stessa cartella
# funziona ovunque (ADR 0012).
# Serve il target wasm32-unknown-unknown, wasm-bindgen della versione che sta in Cargo.lock, wasm-opt
# (binaryen) e brotli.
set -euo pipefail

root=${0:A:h:h}
out=$root/web/dist
target=${CARGO_TARGET_DIR:-$root/target}
limit=$(( 150 * 1024 ))

for tool in wasm-bindgen wasm-opt brotli node; do
  (( $+commands[$tool] )) || { print -u2 "errore: manca $tool"; exit 1 }
done

cargo build --profile web --locked --package zakix_web --target wasm32-unknown-unknown --manifest-path $root/Cargo.toml
build=$(mktemp -d)
trap 'rm -rf $build' EXIT
wasm-bindgen --target web --no-typescript --out-dir $build $target/wasm32-unknown-unknown/web/zakix_web.wasm
wasm-opt -Oz $build/zakix_web_bg.wasm -o $build/small.wasm
mv $build/small.wasm $build/zakix_web_bg.wasm

# I mondi a pagamento non ci sono (ADR 0009): nemmeno i loro nomi.
for name in Erba Vuoto Grass Void; do
  if grep -qa $name $build/zakix_web_bg.wasm; then
    print -u2 "errore: nel wasm c'è $name, che è nell'edizione completa"
    exit 1
  fi
done

# Codice e stile vanno in una cartella con l'impronta della build: si possono tenere per sempre. Solo la
# pagina, che li nomina, si ricontrolla a ogni visita.
cp $root/web/page/{boot.js,style.css} $build/
files=(boot.js style.css zakix_web.js zakix_web_bg.wasm)
version=$(cd $build && cat $files | shasum -a 256 | cut -c1-12)
rm -rf $out
mkdir -p $out/v/$version $out/licenses
for file in $files; do mv $build/$file $out/v/$version/; done
cp $root/web/page/icon.svg $out/
cp $root/assets/fonts/LilitaOne-OFL.txt $out/licenses/
sed "s|\"\./|\"./v/$version/|g" $root/web/page/index.html > $out/index.html

size=0
for file in $out/index.html $out/v/$version/*; do
  (( size += $(brotli --quality=11 --stdout $file | wc -c) ))
done
print "web/dist, versione $version: $(( size / 1024 )) KB in brotli, $(wc -c < $out/v/$version/zakix_web_bg.wasm | tr -d ' ') byte di wasm"
if (( size > limit )); then
  print -u2 "errore: il gioco pesa $size byte in brotli, più di $limit (ADR 0005)"
  exit 1
fi
