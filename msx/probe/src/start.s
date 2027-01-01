; L'avvio della sonda: l'intestazione della cartuccia, lo slot della pagina 2, le variabili a zero; poi le
; chiamate del BIOS che servono a Rust.
;
; La ROM è di 32 KB, in pagina 1 e 2 (0x4000-0xBFFF). Il BIOS chiama INIT con la pagina 1 già sul nostro
; slot: con ENASLT ci mettiamo anche la 2. Gli argomenti arrivano come vuole lo __sdcccall(1) di SDCC: a 8
; bit in A.

	.module start
	.globl	_main
	.globl	l__BSS
	.globl	s__BSS
	.globl	l__INITIALIZER
	.globl	s__INITIALIZER
	.globl	s__INITIALIZED

RSLREG	= 0x0138		; legge il registro degli slot primari
ENASLT	= 0x0024		; mette uno slot su una pagina
CHGMOD	= 0x005F		; cambia modo dello schermo
CHPUT	= 0x00A2		; scrive un carattere
EXPTBL	= 0xFCC1		; per ogni slot primario: il bit 7 se è espanso

	.area	_HEADER (ABS)
	.org	0x4000
	.db	0x41, 0x42		; "AB": una cartuccia
	.dw	init			; INIT
	.dw	0, 0, 0			; STATEMENT, DEVICE, TEXT
	.dw	0, 0, 0			; riservati

	.area	_HOME
	.area	_CODE
init:
	di
	ld	sp, #0xF380		; sotto le variabili del BIOS
	; Lo slot della pagina 1: bit 7 espanso, bit 3-2 secondario, bit 1-0 primario.
	call	RSLREG
	rrca
	rrca
	and	#0x03
	ld	c, a
	ld	b, #0
	ld	hl, #EXPTBL
	add	hl, bc
	ld	a, (hl)
	and	#0x80
	or	c
	ld	c, a
	jp	p, 1$			; non espanso: basta il primario
	inc	hl
	inc	hl
	inc	hl
	inc	hl			; SLTTBL + slot primario
	ld	a, (hl)
	and	#0x0C			; lo slot secondario della pagina 1
	or	c
	ld	c, a
1$:	ld	a, c
	ld	h, #0x80
	call	ENASLT			; la pagina 2 sul nostro slot
	call	gsinit
	di
	jp	_main

; void mark(uint8_t what): non fa nulla, lo script di openMSX si ferma qui a leggere l'ora.
_mark::
	ret

; void text_screen(void): SCREEN 0. Il BIOS può riaccendere le interruzioni.
_text_screen::
	push	ix
	xor	a
	call	CHGMOD
	di
	pop	ix
	ret

; void text_put(uint8_t character)
_text_put::
	push	ix
	call	CHPUT
	di
	pop	ix
	ret

	.area	_INITIALIZER
	.area	_GSINIT
gsinit:
	ld	bc, #l__BSS		; le static a zero di Rust
	ld	a, b
	or	c
	jr	z, 3$
	ld	hl, #s__BSS
	ld	(hl), #0
	dec	bc
	ld	a, b
	or	c
	jr	z, 3$
	ld	de, #s__BSS + 1
	ldir
3$:	ld	bc, #l__INITIALIZER	; e quelle con un valore
	ld	a, b
	or	c
	jr	z, 2$
	ld	de, #s__INITIALIZED
	ld	hl, #s__INITIALIZER
	ldir
2$:
	.area	_GSFINAL
	ret

	.area	_DATA
	.area	_INITIALIZED
	.area	_BSEG
	.area	_BSS
	.area	_HEAP
