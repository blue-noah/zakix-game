| u32 alloc_chip(u32 size): memoria Chip già a zero, o 0 se manca. È AllocMem di exec, che vuole la base in a6.
	.text
	.globl	alloc_chip
alloc_chip:
	move.l	4(%sp), %d0
	move.l	%a6, -(%sp)
	move.l	#0x10002, %d1		| MEMF_CHIP e MEMF_CLEAR
	move.l	4.w, %a6
	jsr	-198(%a6)
	move.l	(%sp)+, %a6
	rts
