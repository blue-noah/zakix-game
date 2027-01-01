# Lo script di openMSX di `make core-check` (msx/Makefile): la ROM gioca la partita di riferimento del core, e
# qui se ne scrivono l'impronta e quanto durano i passi, nel tempo della macchina emulata.
#
# La ROM chiama mark(what) (probe/src/start.s), con `what` in A: i numeri sono in probe/src/msx.rs.
# Si lancia da msx/, dopo `make core`. Scrive build/core.txt e build/core.png.

# Più in fretta che si può, e senza aspettare lo schermo del computer, che può dormire.
set vsync off
set throttle off

proc symbol {name} {
    set map [open build/core.map]
    set text [read $map]
    close $map
    if {![regexp "(\[0-9A-F\]{8})\\s+$name\\s" $text -> address]} {
        puts stderr "core.tcl: $name non è in build/core.map"
        exit 1
    }
    return 0x$address
}

set ::kinds {4 "senza eventi" 5 "con un rimbalzo" 6 "con la lama che parte" 7 "con il taglio"}
array set ::spans {4 {} 5 {} 6 {} 7 {}}
set ::begun 0
set ::ended {}
debug set_bp [symbol _mark] {} {
    switch [reg A] {
        1 { set ::started [machine_info time] }
        2 { set ::ended "giocati in [format %.1f [expr {[machine_info time] - $::started}]] s" }
        3 { set ::begun [machine_info time] }
        4 - 5 - 6 - 7 { lappend ::spans([reg A]) [expr {1e3 * ([machine_info time] - $::begun)}] }
        238 { set ::ended "PANICO" }
    }
}

proc mean {spans} { expr {[llength $spans] ? [::tcl::mathop::+ {*}$spans] / [llength $spans] : 0} }
proc worst {spans} { expr {[llength $spans] ? [lindex [lsort -real $spans] end] : 0} }

proc report {} {
    set file [open build/core.txt w]
    binary scan [debug read_block memory [symbol _RESULT] 4] iu value
    set all [concat $::spans(4) $::spans(5) $::spans(6) $::spans(7)]
    puts $file "[machine_info config_name]: impronta [format %08x $value], [llength $all] passi, $::ended"
    puts $file [format "passo medio %.2f ms" [mean $all]]
    foreach {kind name} $::kinds {
        puts $file [format "%s: %d, medio %.2f ms, peggiore %.2f ms" $name [llength $::spans($kind)] \
            [mean $::spans($kind)] [worst $::spans($kind)]]
    }
    close $file
    screenshot -raw build/core.png
    exit
}

# L'ultimo secondo alla velocità della macchina: a piena velocità openMSX salta dei quadri, e l'immagine ne
# mostrerebbe uno vecchio.
proc finish {} {
    set ::throttle on
    after time 1 report
}
proc poll {} { if {$::ended ne {}} finish else { after time 1 poll } }
after time 1 poll
after time 300 finish
# Se qualcosa si ferma, non si aspetta per sempre.
after realtime 120 { puts stderr "core.tcl: troppo tempo"; exit 1 }
