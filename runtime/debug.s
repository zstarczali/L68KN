; L68KN runtime: a program that is debugged and the one that debugs it.
;
; The compiler puts a call of rt_step before every statement of a program that is made for
; the debugger. The debugging program (the editor) starts it with debug_program(): both run
; in the same task, each on its own stack. When the program stops, its display, frame
; interrupt and sound are taken away, the stacks change and debug_program() or debug_go()
; returns -2; debug_go() goes on.

; the block of the debugging program; debug_info() returns its address
DB_ENTRY equ 0				; where the program goes when it stops
DB_A4	equ 4				; and with these registers
DB_SP	equ 8
DB_MODE	equ 12				; see debug_go
DB_FRAME equ 16				; the frame when it went on
DB_PC	equ 20				; behind the call of the statement where it stands
DB_A5	equ 24				; the program's registers
DB_CA4	equ 28
DB_CSP	equ 32
DB_N	equ 36				; how many breakpoints
DB_BP	equ 40				; at most 8: like DB_PC
DB_INITSP equ 72			; where the program keeps the stack pointer for its end
DB_BACK	equ 76				; where it goes on
DB_SEG	equ 80				; its first hunk
DB_SIZE	equ 84

	var rt_step,4			; what every statement calls
	var rt_dbg,4			; the block, or 0
	var rt_dma,4
	var rt_dbgint,1			; in the frame interrupt nothing stops
	var rt_dbgon,1
	var rt_dbgblk,DB_SIZE		; our own block

rt_dbgoff:
	rts
; a statement begins, the registers are free
rt_dbgstep:
	tst.b rt_dbgint(a4)
	bne.s .go
	move.l rt_dbg(a4),a0
	move.l DB_MODE(a0),d0
	beq.s .run
	subq.l #1,d0
	beq.s rt_dbgstop
	subq.l #1,d0
	bne.s .out
	cmp.l DB_FRAME(a0),a5
	bcc.s rt_dbgstop
	bra.s .run
.out:	cmp.l DB_FRAME(a0),a5
	bhi.s rt_dbgstop
.run:	cmp.b #$4d,$bfec01		; F10 is pressed
	beq.s rt_dbgstop
	move.l DB_N(a0),d0
	beq.s .go
	move.l (sp),d1
	lea DB_BP(a0),a1
.l:	cmp.l (a1)+,d1
	beq.s rt_dbgstop
	subq.l #1,d0
	bne.s .l
.go:	rts

rt_dbgstop:
	move.l (sp),DB_PC(a0)
	move.l a5,DB_A5(a0)
	move.l a4,DB_CA4(a0)
	move.l a5,-(sp)
.stop:	move.w $dff002,d0
	and.w #15,d0
	move.w d0,rt_dma(a4)
	move.w #15,$dff096
	moveq #-6,d0
	bsr rt_vbiset
	move.b rt_on(a4),rt_dbgon(a4)
	tst.l rt_sysscr(a4)
	bne.s .sys			; a screen of the system can stay
	bsr rt_display_off
.sys:	move.l rt_dbg(a4),a3
	lea rt_initsp(a4),a1
	move.l a1,DB_INITSP(a3)
	lea .back(pc),a1
	move.l a1,DB_BACK(a3)
	move.l 4.w,a6
	jsr -132(a6)			; Forbid
	move.l rt_task(a4),a2
	move.l rt_splow(a4),58(a2)
	move.l rt_spup(a4),62(a2)
	move.l sp,DB_CSP(a3)
	move.l DB_ENTRY(a3),a0
	move.l DB_A4(a3),a4
	move.l DB_SP(a3),sp
	jmp (a0)
; from debug_go, a6 = exec
.back:	move.l rt_task(a4),a2
	move.l rt_stack(a4),d0
	move.l d0,58(a2)
	add.l #STACKSIZE,d0
	move.l d0,62(a2)
	jsr -138(a6)			; Permit
	moveq #0,d0
	bsr rt_vbiset
	move.l rt_dbg(a4),a0
	cmp.l #4,DB_MODE(a0)
	beq.s .end
	tst.b rt_dbgon(a4)
	beq.s .noscr
	tst.l rt_sysscr(a4)
	bne.s .noscr
	bsr rt_display_on
.noscr:	move.w rt_dma(a4),d0
	or.w #$8000,d0
	move.w d0,$dff096
	move.l rt_dbg(a4),a0
	cmp.l #5,DB_MODE(a0)
	bne.s .go
	tst.b rt_on(a4)
	beq .stop
	bsr rt_waitany			; the program's picture until a key is pressed
	bra .stop
.go:	move.l (sp)+,a5
	rts
.end:	clr.l rt_code(a4)
	bra rt_quit

	export debug_program,(s)l	; like run_program, but it stops at the first statement: -2; else its exit code
debug_program:
	st rt_rundbg(a4)
	bra rt_run

	export debug_go,(l)l		; go on: 0 to a breakpoint, 1 one statement, 2 not into functions, 3 out of the function, 4 end it, 5 show its picture
debug_go:
	move.l 4(sp),d4
	bsr rt_runoff
	lea rt_dbgblk(a4),a3
	move.l d4,DB_MODE(a3)
	move.l DB_A5(a3),DB_FRAME(a3)
	movem.l a4/a5,-(sp)
	move.l sp,DB_SP(a3)
	lea rt_ran,a0			; the program ends into this call, not into the one that started it
	move.l a0,-(sp)
	movem.l d2-d7/a2-a6,-(sp)
	move.l DB_INITSP(a3),a0
	move.l sp,(a0)
	move.l 4.w,a6
	jsr -132(a6)
	move.l DB_BACK(a3),a1
	move.l DB_CA4(a3),a4
	move.l DB_CSP(a3),sp
	jmp (a1)

; the program has stopped
rt_stopped:
	movem.l (sp)+,a4/a5
	jsr -138(a6)			; Permit
	bsr rt_runback
	moveq #-2,d0
	rts

	export debug_info,()l		; the address of what is known about the stopped program
debug_info:
	lea rt_dbgblk(a4),a0
	move.l a0,d0
	rts
