#!/bin/zsh
# Un openMSX che emula il V9968, per msx/Makefile: quello ufficiale non lo fa. Viene da HiraHira.
#
#   tools/openmsx-v9968.sh <cartella>
#
# Clona il fork di buppu3 (GPL-2.0, ramo msx2pp) in <cartella>/openMSX, al commit provato, e lo compila per
# macOS o Linux, se non c'è già. Su macOS servono gli strumenti di Xcode e `brew install sdl2-compat
# sdl2_ttf tcl-tk libpng freetype glew libogg libvorbis theora`; su Linux le librerie del lavoro msx della
# CI. Su Linux il programma va in <cartella>/linux, e poi <cartella>/openMSX si può cancellare.
# In <cartella>/home scrive le macchine C-BIOS del fork con il V9968: C-BIOS_MSX2+_V9968 (60 Hz) e
# C-BIOS_MSX2+_EU_V9968 (50 Hz). Nulla esce dalla cartella. Stampa le due variabili per make.
set -eu

folder=${1:?usage: openmsx-v9968.sh <folder>}
folder=${folder:A}
commit=aea339bed64a63d851e14747cd2422dc02a02d82
source=$folder/openMSX
if [[ $(uname) == Darwin ]]; then
    app=$source/derived/$(uname -m | sed s/arm64/aarch64/)-darwin-opt/bindist/openMSX.app
    openmsx=$app/Contents/MacOS/openmsx
    machines=$app/Contents/Resources/share/machines
else
    openmsx=$folder/linux/bin/openmsx
    machines=$folder/linux/share/machines
fi

if [[ ! -x $openmsx ]]; then
    [[ -d $source/.git ]] || git clone --filter=blob:none -b msx2pp https://github.com/buppu3/openMSX.git $source
    git -C $source checkout -q $commit
    if [[ $(uname) == Darwin ]]; then
        # Apple's clang needs more constexpr steps than the build gives it for VDPAccessSlots.cc.
        sed -i '' 's/-fconstexpr-steps=2000000$/-fconstexpr-steps=200000000/' $source/build/main.mk
        (cd $source && TCL_CONFIG=$(brew --prefix tcl-tk)/lib ./configure &&
            make -j$(sysctl -n hw.ncpu) OSX_VER=$(sw_vers -productVersion | cut -d. -f1))
    else
        # The program looks for its files in the folder it is built for. No link in /usr/local/bin.
        (cd $source && ./configure &&
            make -j$(nproc) INSTALL_BASE=$folder/linux &&
            make install INSTALL_BASE=$folder/linux SYMLINK_FOR_BINARY=false)
    fi
fi

home=$folder/home
mkdir -p $home/share/machines
for machine in C-BIOS_MSX2+ C-BIOS_MSX2+_EU; do
    # The V9968 answers on five ports, 98h-9Ch; its VRAM is always 256 KB.
    sed -e 's|<version>V9958</version>|<version>V9968</version>|' \
        -e 's|<io base="0x98" num="4" type="O"/>|<io base="0x98" num="5" type="O"/>|' \
        -e 's|<io base="0x98" num="2" type="I"/>|<io base="0x98" num="5" type="I"/>|' \
        $machines/$machine.xml > $home/share/machines/${machine}_V9968.xml
done
# Copies, not links: <folder>/home keeps working when it is moved or the build is deleted. The links of
# an older run go first, or cp would write through them.
rm -f $home/share/machines/cbios_*.rom(N)
cp $machines/cbios_*.rom $home/share/machines/
print "OPENMSX=$openmsx OPENMSX_HOME=$home"
