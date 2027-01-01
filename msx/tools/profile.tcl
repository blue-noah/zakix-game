# Dove va il tempo di un passo: legge il program counter a intervalli regolari e conta le funzioni.
#
# Si lancia con `make profile`. KIND, nell'ambiente, è il segnale che chiude i passi da contare (probe/src/msx.rs):
# 4 senza eventi, 5 con un rimbalzo, 6 con la lama che parte, 7 con il taglio; vuoto li conta tutti.
# Scrive build/core-profileKIND.txt, dalla funzione più costosa.
set vsync off
set throttle off
set symbols {}
set map [open build/core.sym]
foreach line [split [read $map] "\n"] {
    if {[regexp {^([0-9A-F]{8}) (\S+)} $line -> address name]} {
        lappend symbols [list [expr 0x$address] $name $address]
    }
}
close $map
set symbols [lsort -integer -index 0 $symbols]
set starts [lmap symbol $symbols {lindex $symbol 0}]
array set hits {}
set inside 0
set step {}
debug set_bp 0x[lindex [lsearch -inline -index 1 $symbols _mark] 2] {} {
    switch [reg A] {
        2 { after time 0.001 finish }
        3 { set ::inside 1; set ::step {} }
        4 - 5 - 6 - 7 {
            set ::inside 0
            if {$::env(KIND) eq {} || $::env(KIND) == [reg A]} {
                foreach name $::step { incr ::hits($name) }
            }
        }
    }
}
proc sample {} {
    after time 0.01711 sample
    if {!$::inside} return
    set pc [reg PC]
    set at [lsearch -bisect -integer $::starts $pc]
    lappend ::step [expr {$pc < 0x4000 ? "BIOS" : [lindex $::symbols $at 1]}]
}
proc finish {} {
    set file [open build/core-profile$::env(KIND).txt w]
    set rows {}
    set samples [::tcl::mathop::+ {*}[dict values [array get ::hits]]]
    foreach {name count} [array get ::hits] { lappend rows [list $count $name] }
    foreach row [lsort -integer -decreasing -index 0 $rows] {
        puts $file [format "%5.1f%% %s" [expr {100.0 * [lindex $row 0] / $samples}] [lindex $row 1]]
    }
    close $file
    exit
}
after time 2 sample
# Se qualcosa si ferma, non si aspetta per sempre.
after realtime 90 { puts stderr "profile.tcl: troppo tempo"; exit 1 }
