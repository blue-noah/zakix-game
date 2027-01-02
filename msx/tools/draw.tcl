# Lo script di openMSX di `make draw-check` (msx/Makefile): quanto dura ogni lavoro della sonda del disegno, nel
# tempo della macchina emulata. I segnali sono in draw/src/msx.rs: un numero quando un lavoro comincia, e lo
# stesso con il bit 7 quando finisce.
#
# Si lancia da msx/, dopo `make draw`. Scrive build/draw.txt, build/draw-slab.png e build/draw-zoom.png.

set vsync off
set throttle off

set map [open build/draw.map]
if {![regexp {([0-9A-F]{8})\s+_mark\s} [read $map] -> address]} {
    puts stderr "draw.tcl: _mark non è in build/draw.map"
    exit 1
}
close $map

set ::names {1 "pagina pulita" 9 "pendenze, una volta per taglio" 2 "bordi, 200 righe" 3 "riempimento" 4 "contorno" 5 "lama" 7 "zoom, solo contorno" 6 "zoom, quadro intero"}
foreach {what name} $::names { set ::spans($what) {} }
set ::ended {}
debug set_bp 0x$address {} {
    set what [reg A]
    if {$what == 99} {
        set ::ended finito
    } elseif {$what == 110} {
        set ::ended PANICO
    } elseif {$what & 128} {
        lappend ::spans([expr {$what & 127}]) [expr {1e3 * ([machine_info time] - $::begun)}]
    } elseif {$what == 8} {
        # La sonda lascia ferma per due secondi la lastra intera.
        set ::throttle on
        after time 1 { screenshot -raw build/draw-slab.png; set ::throttle off }
    } else {
        set ::begun [machine_info time]
    }
}

proc report {} {
    set file [open build/draw.txt w]
    puts $file "[machine_info config_name]: $::ended"
    foreach {what name} $::names {
        set all [lsort -real $::spans($what)]
        if {![llength $all]} continue
        set mean [expr {[::tcl::mathop::+ {*}$all] / [llength $all]}]
        puts $file [format "%s: %d, medio %.2f ms, peggiore %.2f ms" $name [llength $all] $mean [lindex $all end]]
    }
    close $file
    screenshot -raw build/draw-zoom.png
    exit
}

# A piena velocità openMSX salta dei quadri: prima di un'immagine si lascia passare un secondo vero.
proc poll {} {
    if {$::ended ne {}} {
        set ::throttle on
        after time 1 report
    } else {
        after time 0.1 poll
    }
}
after time 0.1 poll
after realtime 60 { puts stderr "draw.tcl: troppo tempo"; exit 1 }
