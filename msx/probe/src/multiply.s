; La moltiplicazione a 32 bit, al posto di quella di z80_rt.lib: il compilatore la chiama per ogni prodotto,
; e nel core i fattori sono quasi sempre numeri a 16 bit con il segno esteso.
;
; uint32_t __mulsi3(uint32_t a, uint32_t b), con lo __sdcccall(1) di SDCC: a in HL (alto) e DE (basso), b
; sulla pila, il risultato in HL e DE. IX e IY restano com'erano.
;
; Dei 32 bit del risultato i 16 bassi dei fattori danno un prodotto intero, in due metà da 8 per 16. Le
; parti alte contano solo nei 16 bit alti: se valgono 0 non aggiungono niente, se valgono -1 tolgono l'altro
; fattore. Solo negli altri casi serve un prodotto in più.

	.module multiply
	.globl	___mulhi3
	.area	_CODE

; A per DE in A:HL, 24 bit. I bit del moltiplicatore escono da A mentre ci entra il prodotto.
	.macro	EIGHT ?zero
	ld	hl, #0
	or	a
	jp	z, zero
	.rept	8
	add	hl, hl
	rla
	.db	0x30, 3			; jr nc, oltre le due istruzioni che seguono
	add	hl, de
	adc	a, #0
	.endm
zero:
	.endm

___mulsi3::
	push	hl			; la parte alta di a
	ld	hl, #4
	add	hl, sp
	ld	c, (hl)
	inc	hl
	ld	b, (hl)			; BC, la parte bassa di b
	inc	hl
	ld	a, (hl)
	inc	hl
	ld	h, (hl)
	ld	l, a			; HL, la parte alta di b
	or	h
	jr	z, 1$
	ld	a, h
	and	l
	inc	a
	jp	nz, 3$
	inc	hl			; era -1: si toglie a
	sbc	hl, de
1$:	ex	(sp), hl		; la correzione sulla pila, la parte alta di a in HL
	ld	a, h
	or	l
	jr	z, 2$
	ld	a, h
	and	l
	inc	a
	jp	nz, 4$
	pop	hl
	sbc	hl, bc
	push	hl
2$:	ld	a, b
	EIGHT
	push	hl
	ld	b, a
	ld	a, c
	EIGHT
	pop	de			; B:DE il prodotto alto, A:HL quello basso
	ld	c, a
	ld	a, h
	add	a, e
	ld	h, a
	ld	a, c
	adc	a, d
	ld	c, a
	ld	a, b
	adc	a, #0
	ld	b, a
	ex	de, hl
	pop	hl
	add	hl, bc
	ret

3$:	push	bc
	push	de
	call	___mulhi3		; HL per DE in DE
	ex	de, hl
	pop	de
	pop	bc
	jp	1$
4$:	push	de
	push	bc
	ld	d, b
	ld	e, c
	call	___mulhi3
	pop	bc
	pop	hl
	ex	(sp), hl
	add	hl, de
	pop	de
	push	hl
	jp	2$
