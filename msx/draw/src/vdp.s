; I punti caldi del disegno sul V9968, alle porte 98h-9Bh. Chi chiama ha scelto lo stato 2 (registro 15).

	.module vdp
	.globl	_LEFT
	.globl	_RIGHT
	.globl	_PAGE
	.globl	_COLOR

	.area	_CODE

; Aspetta che il motore dei comandi sia libero.
_vdp_wait::
	in	a, (0x99)
	rrca
	jr	c, _vdp_wait
	ret

; A il valore, L il registro con il bit 7.
_vdp_register::
	out	(0x99), a
	ld	a, l
	out	(0x99), a
	ret

; HL gli undici byte dei registri da 36 a 46.
_vdp_command::
	call	_vdp_wait
	ld	a, #36
	out	(0x99), a
	ld	a, #0x91
	out	(0x99), a
	ld	bc, #0x0B9B
	otir
	ret

; Un lato: A righe da BC in poi. HL è la x della prima riga e DE di quanto cambia, in 256-esimi di pixel.
_edge::
	push	iy
	.db	0xFD, 0x6F		; ld iyl, a
1$:	ld	a, h
	ld	(bc), a
	inc	bc
	add	hl, de
	.db	0xFD, 0x2D		; dec iyl
	jr	nz, 1$
	pop	iy
	ret

; B righe da C in poi: una LINE orizzontale ciascuna, da LEFT a RIGHT.
_vdp_rows::
	ld	e, c
	ld	d, #0
	ld	hl, #_RIGHT
	add	hl, de
	push	hl
	ld	hl, #_LEFT
	add	hl, de
	ex	de, hl
	pop	hl
1$:	in	a, (0x99)
	rrca
	jr	c, 1$
	ld	a, #36
	out	(0x99), a
	ld	a, #0x91
	out	(0x99), a
	ld	a, (de)
	out	(0x9B), a		; DX
	xor	a
	out	(0x9B), a
	ld	a, c
	out	(0x9B), a		; DY
	ld	a, (_PAGE)
	out	(0x9B), a
	ex	de, hl
	ld	a, (de)
	sub	(hl)
	ex	de, hl
	out	(0x9B), a		; NX
	xor	a
	out	(0x9B), a
	out	(0x9B), a		; NY
	out	(0x9B), a
	ld	a, (_COLOR)
	out	(0x9B), a		; CLR
	xor	a
	out	(0x9B), a		; ARG
	ld	a, #0x70
	out	(0x9B), a		; CMD: LINE
	inc	de
	inc	hl
	inc	c
	djnz	1$
	ret
