#!/usr/bin/env zsh
# Il nostro llc per amiga/Makefile: quello di LLVM, con le nostre correzioni al codice per il 68020.
#
#   tools/llc.sh <cartella>
#
# Lo scarica dalle release di blue-noah/llvm-m68k-builds, per un Mac con Apple silicon o per Linux x86-64,
# e ne controlla lo SHA-256. Il suo LLVM è quello della nightly fissata in rust-toolchain.toml: una nightly
# nuova chiede una release nuova.
set -eu

tag=23.1.7-r1
case $(uname -sm) in
    "Darwin arm64")
        host=aarch64-apple-darwin
        sha256=6773083a3858984241cf7a284d72760973826013cbbfc98b7c687183749a0a21
        ;;
    "Linux x86_64")
        host=x86_64-unknown-linux-gnu
        sha256=f0085d4c87a75974010d451e63c78522212688476dd89f5cfddc80fec84aa4c4
        ;;
    *)
        print -u2 "llc.sh: solo per un Mac con Apple silicon o Linux x86-64"
        exit 1
        ;;
esac

folder=${1:?manca la cartella}
folder=${folder:A}
if [[ -f $folder/release && $(<$folder/release) == $tag ]]; then
    print "llc $tag è già in $folder"
    exit 0
fi

mkdir -p $folder
new=$(mktemp -d $folder/new.XXXXXX)
trap 'rm -rf $new' EXIT
name=llvm-m68k-${tag%-r*}-$host
curl -fsSL --retry 3 -o $new/$name.tar.xz \
    https://github.com/blue-noah/llvm-m68k-builds/releases/download/$tag/$name.tar.xz
print "$sha256  $new/$name.tar.xz" | shasum -a 256 -c -
tar -xJf $new/$name.tar.xz -C $new
rm -rf $folder/{bin,patches,LICENSE.TXT,README.md,release}
mv $new/$name/* $folder/
print $tag > $folder/release
print "llc $tag è in $folder"
