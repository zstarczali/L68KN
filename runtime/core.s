; L68KN runtime: start-up, memory, arithmetic, strings, text output.
;
; Conventions:
;   a4 = the small data hunk, a5 = the caller's frame, sp = the stack.
;   Every other register may be changed by any routine that compiled code calls.
;   Exported functions get their arguments on the stack as longs, pushed left to
;   right (the last one is at 4(sp)); a function that returns a string gets the
;   address of the destination pushed before the arguments.

	var rt_initsp,4
	var rt_arglen,4
	var rt_argptr,4
	var rt_task,4
	var rt_wbmsg,4
	var rt_oldwin,4
	var rt_dos,4
	var rt_gfx,4
	var rt_stack,4
	var rt_splow,4
	var rt_spup,4
	var rt_memlist,4
	var rt_frames,4
	var rt_uservbl,4
	var rt_seed,4
	var rt_code,4
	var rt_outh,4
	var rt_outn,4
	var rt_vbi,24
	var rt_child,1
	var rt_vbion,1
	var rt_aga,1
	var rt_console,1
	var rt_num,40
	var rt_outbuf,256
	var rt_cbuf,260
	var rt_col,4
	var rt_row,4
	var rt_ink,4
	var rt_paper,4

	var rt_lent,4			; the stack belongs to the program that started this one
	var rt_give,4			; and this is for the one started next

STACKSIZE	equ 65536

rt_start:
	movem.l d2-d7/a2-a6,-(sp)
	lea rt_data,a4
	move.l sp,rt_initsp(a4)
	move.l d0,rt_arglen(a4)
	move.l a0,rt_argptr(a4)
	cmp.l #'L68C',d6
	bne.s .nochild
	cmp.l #'HILD',d7
	bne.s .nochild
	st rt_child(a4)
	cmp.l #'DBUG',d3
	bne.s .nodbg
	move.l d2,rt_dbg(a4)
.nodbg:
	cmp.l #'STCK',d4
	bne.s .nochild
	move.l d5,rt_lent(a4)		; the parent has memory for the stack
.nochild:
	lea rt_dbgoff,a0
	tst.l rt_dbg(a4)
	beq.s .step
	lea rt_dbgstep,a0
.step:	move.l a0,rt_step(a4)
	moveq #1,d0
	move.l d0,rt_ink(a4)
	moveq #20,d0
	move.l d0,rt_code(a4)
	move.l 4.w,a6
	sub.l a1,a1
	jsr -294(a6)			; FindTask
	move.l d0,a2
	move.l d0,rt_task(a4)
	tst.b rt_child(a4)
	bne.s .cli
	tst.l 172(a2)			; pr_CLI
	bne.s .cli
	lea 92(a2),a0
	jsr -384(a6)			; WaitPort
	lea 92(a2),a0
	jsr -372(a6)			; GetMsg
	move.l d0,rt_wbmsg(a4)
	clr.l rt_arglen(a4)
.cli:
	lea rt_dosname(pc),a1
	moveq #0,d0
	jsr -552(a6)			; OpenLibrary
	move.l d0,rt_dos(a4)
	lea rt_gfxname(pc),a1
	moveq #0,d0
	jsr -552(a6)
	move.l d0,rt_gfx(a4)
	move.l 184(a2),rt_oldwin(a4)
	moveq #-1,d0
	move.l d0,184(a2)		; no requesters behind our screen
	move.l rt_wbmsg(a4),d0
	beq.s .nowb
	move.l d0,a0
	move.l 36(a0),d0		; sm_ArgList
	beq.s .nowb
	move.l d0,a0
	move.l (a0),d1
	move.l rt_dos(a4),a6
	jsr -126(a6)			; CurrentDir
.nowb:
	bsr rt_chkaga
	tst.w rt_target
	beq.s .chipok
	tst.b rt_aga(a4)
	bne.s .chipok
	lea rt_needaga(pc),a0
	bsr rt_conout
	bra rt_leave
.chipok:
	move.l $dff004,d0
	add.l d0,rt_seed(a4)
	move.l 4.w,a6
	move.l rt_lent(a4),d0
	bne.s .lent
	move.l #STACKSIZE,d0
	moveq #0,d1
	jsr -198(a6)			; AllocMem
.lent:	move.l #103,rt_code(a4)		; no free store
	move.l d0,rt_stack(a4)
	beq rt_leave
	move.l #20,rt_code(a4)
	lea rt_vbi(a4),a1
	move.b #2,8(a1)			; NT_INTERRUPT
	lea rt_gfxname(pc),a0
	move.l a0,10(a1)
	move.l a4,14(a1)
	lea rt_vblank,a0
	move.l a0,18(a1)
	moveq #5,d0
	jsr -168(a6)			; AddIntServer
	st rt_vbion(a4)
	jsr -132(a6)			; Forbid
	move.l rt_task(a4),a2
	move.l 58(a2),rt_splow(a4)
	move.l 62(a2),rt_spup(a4)
	move.l rt_stack(a4),d0
	move.l d0,58(a2)
	add.l #STACKSIZE,d0
	move.l d0,62(a2)
	move.l d0,sp
	jsr -138(a6)			; Permit
	clr.l rt_code(a4)
rt_callmain:
	jsr rt_start			; the compiler puts the main program's address here
	tst.b rt_on(a4)
	beq.s rt_quit
	bsr rt_waitany

; exit, the code is in rt_code
rt_quit:
	bsr rt_sndoff
	bsr rt_closescreen
	move.l rt_task(a4),a2
	move.l 4.w,a6
	jsr -132(a6)
	move.l rt_splow(a4),58(a2)
	move.l rt_spup(a4),62(a2)
	move.l rt_initsp(a4),sp
	jsr -138(a6)
rt_leave:
	bsr rt_flush
	move.l 4.w,a6
	tst.b rt_vbion(a4)
	beq.s .novb
	lea rt_vbi(a4),a1
	moveq #5,d0
	jsr -174(a6)			; RemIntServer
.novb:
	move.l rt_memlist(a4),d2
.fl:	tst.l d2
	beq.s .fdone
	move.l d2,a1
	move.l (a1),d2
	move.l 4(a1),d0
	jsr -210(a6)			; FreeMem
	bra.s .fl
.fdone:
	move.l rt_stack(a4),d0
	beq.s .nost
	tst.l rt_lent(a4)
	bne.s .nost
	move.l d0,a1
	move.l #STACKSIZE,d0
	jsr -210(a6)
.nost:
	move.l rt_task(a4),a2
	move.l rt_oldwin(a4),184(a2)
	move.l rt_gfx(a4),a1
	jsr -414(a6)			; CloseLibrary
	move.l rt_dos(a4),a1
	jsr -414(a6)
	move.l rt_code(a4),d3
	move.l rt_wbmsg(a4),d2
	beq.s .nomsg
	jsr -132(a6)
	move.l d2,a1
	jsr -378(a6)			; ReplyMsg
.nomsg:
	move.l d3,d0
	movem.l (sp)+,d2-d7/a2-a6
	rts

	export exit,(l)v
exit:
	move.l 4(sp),rt_code(a4)
	bra rt_quit

rt_target:	dc.w 0			; 1: the program needs AGA (set by the compiler)
rt_dosname:	dc.b "dos.library",0
rt_gfxname:	dc.b "graphics.library",0
rt_needaga:	dc.b 40,"This program needs an AGA Amiga (A1200).",10
	even

; is this an AGA machine? Lisa answers $F8 every time, an old Denise does not
rt_chkaga:
	moveq #15,d1
.l:	move.w $dff07c,d0
	cmp.b #$f8,d0
	bne.s .no
	dbra d1,.l
	st rt_aga(a4)
.no:	rts

	export aga,()b
aga:	moveq #0,d0
	move.b rt_aga(a4),d0
	neg.b d0
	rts

	export console,()v
console:
	st rt_console(a4)
	rts

; the vertical blank server, a1 = small data
rt_vblank:
	movem.l d2-d7/a2-a6,-(sp)
	move.l a1,a4
	addq.l #1,rt_frames(a4)
	bsr rt_sndtick
	bsr rt_ptrtick
	move.l rt_uservbl(a4),d0
	beq.s .no
	move.l d0,a0
	st rt_dbgint(a4)
	jsr (a0)
	clr.b rt_dbgint(a4)
.no:	movem.l (sp)+,d2-d7/a2-a6
	lea $dff000,a0
	moveq #0,d0
	rts

	export frames,()l
frames:	move.l rt_frames(a4),d0
	rts

	export vsync,()v
vsync:	tst.l rt_sysscr(a4)
	bne.s .sys
	move.l rt_frames(a4),d0
.l:	cmp.l rt_frames(a4),d0
	beq.s .l
	rts
.sys:	move.l rt_gfx(a4),a6
	jmp -270(a6)			; WaitTOF: the other programs work

	export pause,(l)v
pause:	move.l 4(sp),d0
	add.l rt_frames(a4),d0
	move.l d0,d2
.l:	cmp.l rt_frames(a4),d2
	ble.s .done
	tst.l rt_sysscr(a4)
	beq.s .l
	move.l rt_gfx(a4),a6
	jsr -270(a6)			; WaitTOF
	bra.s .l
.done:	rts

; ---- memory ----

; d0 = size, d1 = flags -> d0 = address (cleared memory) or 0
rt_alloc:
	move.l 4.w,a6
	addq.l #8,d0
	move.l d0,d2
	or.l #$10000,d1			; MEMF_CLEAR
	jsr -198(a6)
	tst.l d0
	beq.s .no
	move.l d0,a0
	move.l rt_memlist(a4),(a0)
	move.l d2,4(a0)
	move.l d0,rt_memlist(a4)
	addq.l #8,d0
.no:	rts

; d0 = address from rt_alloc (or 0)
rt_free:
	tst.l d0
	beq.s .no
	subq.l #8,d0
	lea rt_memlist(a4),a0
.l:	move.l (a0),d1
	beq.s .no
	cmp.l d0,d1
	beq.s .found
	move.l d1,a0
	bra.s .l
.found:	move.l d0,a1
	move.l (a1),(a0)
	move.l 4(a1),d0
	move.l 4.w,a6
	jsr -210(a6)
.no:	rts

	export alloc,(l)l
alloc:	move.l 4(sp),d0
	moveq #0,d1
	bra.s rt_alloc

	export alloc_chip,(l)l
alloc_chip:
	move.l 4(sp),d0
	moveq #2,d1
	bra.s rt_alloc

	export free,(l)v
free:	move.l 4(sp),d0
	bra.s rt_free

	export free_memory,()l
free_memory:
	move.l 4.w,a6
	moveq #0,d1
	jmp -216(a6)			; AvailMem

	export peek,(p)l
peek:	move.l 4(sp),a0
	moveq #0,d0
	move.b (a0),d0
	rts
	export peekw,(p)l
peekw:	move.l 4(sp),a0
	moveq #0,d0
	move.w (a0),d0
	rts
	export peekl,(p)l
peekl:	move.l 4(sp),a0
	move.l (a0),d0
	rts
	export poke,(pl)v
poke:	move.l 8(sp),a0
	move.b 7(sp),(a0)
	rts
	export pokew,(pl)v
pokew:	move.l 8(sp),a0
	move.w 6(sp),(a0)
	rts
	export pokel,(pl)v
pokel:	move.l 8(sp),a0
	move.l 4(sp),(a0)
	rts

	export mem_copy,(ppl)v		; from, to, length; the areas may overlap
mem_copy:
	move.l 12(sp),a0
	move.l 8(sp),a1
	move.l 4(sp),d0
; a0 = from, a1 = to, d0 = length
rt_copy:
	tst.l d0
	ble.s .no
	cmp.l a1,a0
	bcs.s .down
	move.l a0,d1
	move.l a1,d2
	or.l d2,d1
	btst #0,d1
	bne.s .bytes
	move.l d0,d1
	lsr.l #2,d1
	beq.s .bytes
.lng:	move.l (a0)+,(a1)+
	subq.l #1,d1
	bne.s .lng
	and.l #3,d0
	beq.s .no
.bytes:	move.b (a0)+,(a1)+
	subq.l #1,d0
	bne.s .bytes
.no:	rts
.down:	add.l d0,a0
	add.l d0,a1
.dl:	move.b -(a0),-(a1)
	subq.l #1,d0
	bne.s .dl
	rts

	export mem_fill,(pll)v		; address, length, value
mem_fill:
	move.l 12(sp),a0
	move.l 8(sp),d0
	move.l 4(sp),d1
	bra.s rt_fillb
; a0 = address (even), d0 = length (even): clear
rt_clear:
	moveq #0,d1
; a0 = address, d0 = length, d1 = value
rt_fillb:
	tst.l d0
	ble.s .no
.l:	move.b d1,(a0)+
	subq.l #1,d0
	bne.s .l
.no:	rts

; ---- arithmetic ----

; d0 * d1 -> d0
rt_mul:
	move.l d0,d2
	or.l d1,d2
	swap d2
	tst.w d2
	bne.s .long
	mulu d1,d0			; both are small
	rts
.long:	move.l d0,d2
	move.l d1,d3
	swap d2
	swap d3
	mulu d1,d2
	mulu d0,d3
	mulu d1,d0
	add.w d3,d2
	swap d2
	clr.w d2
	add.l d2,d0
	rts

; unsigned d0 / d1 -> d0, the remainder -> d1; d1 is not 0
rt_udiv:
	cmp.l #$10000,d1
	bcc.s .big
	move.l d0,d2
	clr.w d2
	swap d2
	cmp.w d1,d2
	bcc.s .two
	divu d1,d0			; the result has 16 bits
	moveq #0,d1
	swap d0
	move.w d0,d1
	clr.w d0
	swap d0
	rts
.two:	divu d1,d2
	move.w d2,d3
	move.w d0,d2
	divu d1,d2
	swap d3
	move.w d2,d3
	clr.w d2
	swap d2
	move.l d2,d1
	move.l d3,d0
	rts
.big:	move.l d0,d2
	clr.w d2
	swap d2
	swap d0
	clr.w d0
	moveq #15,d3
.l:	add.l d0,d0
	addx.l d2,d2
	cmp.l d1,d2
	bcs.s .s
	sub.l d1,d2
	addq.l #1,d0
.s:	dbra d3,.l
	move.l d2,d1
	rts

; signed division, rounds toward zero; x / 0 = -1
rt_div:
	tst.l d1
	beq.s .zero
	move.l d0,d4
	eor.l d1,d4
	tst.l d0
	bpl.s .a
	neg.l d0
.a:	tst.l d1
	bpl.s .b
	neg.l d1
.b:	bsr.s rt_udiv
	tst.l d4
	bpl.s .c
	neg.l d0
.c:	rts
.zero:	moveq #-1,d0
	rts

; signed remainder with the sign of the dividend; x % 0 = x
rt_mod:
	tst.l d1
	beq.s .c
	bpl.s .a
	neg.l d1
.a:	move.l d0,d4
	bpl.s .b
	neg.l d0
.b:	bsr rt_udiv
	move.l d1,d0
	tst.l d4
	bpl.s .c
	neg.l d0
.c:	rts

; 16.16 fixed point d0 * d1 -> d0
rt_fmul:
	move.l d0,d4
	eor.l d1,d4
	tst.l d0
	bpl.s .a
	neg.l d0
.a:	tst.l d1
	bpl.s .b
	neg.l d1
.b:	move.l d0,d2
	move.l d1,d3
	swap d2
	swap d3
	move.w d2,d5
	mulu d3,d5			; high * high
	swap d5
	clr.w d5
	mulu d1,d2			; high(a) * low(b)
	mulu d0,d3			; low(a) * high(b)
	mulu d1,d0
	clr.w d0
	swap d0
	add.l d2,d0
	add.l d3,d0
	add.l d5,d0
	tst.l d4
	bpl.s .c
	neg.l d0
.c:	rts

; 16.16 fixed point d0 / d1 -> d0
rt_fdiv:
	tst.l d1
	bne.s .ok
	move.l #$7fffffff,d0
	rts
.ok:	move.l d0,d4
	eor.l d1,d4
	tst.l d0
	bpl.s .a
	neg.l d0
.a:	tst.l d1
	bpl.s .b
	neg.l d1
.b:	move.l d1,d5
	bsr rt_udiv
	moveq #15,d3
.l:	add.l d0,d0
	add.l d1,d1
	cmp.l d5,d1
	bcs.s .s
	sub.l d5,d1
	addq.l #1,d0
.s:	dbra d3,.l
	tst.l d4
	bpl.s .c
	neg.l d0
.c:	rts

	export abs,(n)n
abs:	move.l 4(sp),d0
	bpl.s .p
	neg.l d0
.p:	rts
	export min,(nn)n
min:	move.l 8(sp),d0
	cmp.l 4(sp),d0
	ble.s .p
	move.l 4(sp),d0
.p:	rts
	export max,(nn)n
max:	move.l 8(sp),d0
	cmp.l 4(sp),d0
	bge.s .p
	move.l 4(sp),d0
.p:	rts
	export clamp,(nnn)n		; value, low, high
clamp:	move.l 12(sp),d0
	cmp.l 8(sp),d0
	bge.s .a
	move.l 8(sp),d0
.a:	cmp.l 4(sp),d0
	ble.s .b
	move.l 4(sp),d0
.b:	rts

	export sqrt,(l)l
sqrt:	move.l 4(sp),d0
rt_sqrt:
	tst.l d0
	ble.s .zero
	moveq #0,d1			; the root
	move.l #$40000000,d2
.a:	cmp.l d0,d2
	bls.s .b
	lsr.l #2,d2
	bra.s .a
.b:	move.l d1,d3
	add.l d2,d3
	lsr.l #1,d1
	cmp.l d3,d0
	bcs.s .c
	sub.l d3,d0
	add.l d2,d1
.c:	lsr.l #2,d2
	bne.s .b
	move.l d1,d0
	rts
.zero:	moveq #0,d0
	rts

	export cos,(l)x
cos:	move.l 4(sp),d0
	add.w #64,d0
	bra.s rt_sin
	export sin,(l)x			; 256 units are a full turn
sin:	move.l 4(sp),d0
rt_sin:	and.w #255,d0
	move.w d0,d1
	and.w #127,d1
	cmp.w #64,d1
	ble.s .a
	neg.w d1
	add.w #128,d1
.a:	add.w d1,d1
	add.w d1,d1
	lea rt_sine,a0
	move.l 0(a0,d1.w),d1
	tst.b d0
	bpl.s .b
	neg.l d1
.b:	move.l d1,d0
	rts

	export atan2,(ll)l		; down, right: the direction, 0-255
atan2:	move.l 8(sp),d1
	bpl.s .a
	neg.l d1
.a:	move.l 4(sp),d0
	bpl.s .b
	neg.l d0
.b:	cmp.l d0,d1			; d3 = the smaller one, d2 = the bigger one
	sgt d4
	move.l d0,d2
	move.l d1,d3
	tst.b d4
	beq.s .c
	exg d2,d3
.c:	tst.l d2
	beq.s .zero
.s:	cmp.l #16384,d2
	bcs.s .t
	lsr.l #1,d2
	lsr.l #1,d3
	bra.s .s
.t:	lsl.l #6,d3
	move.l d2,d0
	lsr.l #1,d0
	add.l d0,d3
	divu d2,d3
	moveq #0,d0
	lea rt_atan(pc),a0
	move.b 0(a0,d3.w),d0
	tst.b d4
	beq.s .d
	neg.w d0
	add.w #64,d0
.d:	tst.l 4(sp)
	bpl.s .e
	neg.w d0
	add.w #128,d0
.e:	tst.l 8(sp)
	bpl.s .f
	neg.w d0
.f:	and.l #255,d0
	rts
.zero:	moveq #0,d0
	rts
rt_atan:
	dc.b 0,1,1,2,3,3,4,4,5,6,6,7,8,8,9,9
	dc.b 10,11,11,12,12,13,13,14,15,15,16,16,17,17,18,18
	dc.b 19,19,20,20,21,21,22,22,23,23,24,24,25,25,25,26
	dc.b 26,27,27,27,28,28,29,29,29,30,30,30,31,31,31,32
	dc.b 32
	even

	export seed,(l)v
seed:	move.l 4(sp),rt_seed(a4)
	rts
	export random,(l)l		; 0 .. n - 1
random:
	move.l rt_seed(a4),d0
	move.l #1103515245,d1
	bsr rt_mul
	add.l #12345,d0
	move.l d0,rt_seed(a4)
	lsr.l #8,d0
	move.l 4(sp),d1
	ble.s .zero
	bsr rt_udiv
	move.l d1,d0
	rts
.zero:	moveq #0,d0
	rts

; ---- strings: a length byte and up to 127 characters ----

; copy a0 -> a1
rt_strcpy:
	moveq #0,d0
	move.b (a0)+,d0
	bpl.s .ok
	moveq #127,d0
.ok:	move.b d0,(a1)+
	bra.s .in
.l:	move.b (a0)+,(a1)+
.in:	dbra d0,.l
	rts

rt_cat_bool:
	bsr rt_fmt_bool
	bra.s rt_cat_str
rt_cat_fixed:
	bsr rt_fmt_fixed
	bra.s rt_cat_str
rt_cat_int:
	bsr rt_fmt_int
; append a0 to a1
rt_cat_str:
	moveq #0,d0
	moveq #0,d1
	move.b (a0)+,d0
	move.b (a1),d1
	move.w d0,d2
	add.w d1,d2
	cmp.w #127,d2
	ble.s .ok
	moveq #127,d2
	move.w d2,d0
	sub.w d1,d0
.ok:	move.b d2,(a1)
	lea 1(a1,d1.w),a1
	bra.s .in
.l:	move.b (a0)+,(a1)+
.in:	dbra d0,.l
	rts

; compare a0 with a1 -> d0 = -1, 0, 1
rt_strcmp:
	moveq #0,d0
	moveq #0,d1
	move.b (a0)+,d0
	move.b (a1)+,d1
	move.w d0,d2
	cmp.w d1,d2
	ble.s .in
	move.w d1,d2
	bra.s .in
.l:	cmp.b (a1)+,(a0)+
	bne.s .diff
.in:	dbra d2,.l
	cmp.w d1,d0
	beq.s .eq
.diff:	bcs.s .lo
	moveq #1,d0
	rts
.lo:	moveq #-1,d0
	rts
.eq:	moveq #0,d0
	rts

; d0 -> a0 = the number as text; keeps a1
rt_fmt_int:
	tst.l d0
	smi d3
	bpl.s .p
	neg.l d0
.p:	lea rt_num+16(a4),a0
	bsr.s rt_digits
	lea rt_num+16(a4),a2
rt_sign:
	tst.b d3
	beq.s .ns
	move.b #'-',-(a0)
.ns:	move.l a2,d0
	sub.l a0,d0
	move.b d0,-(a0)
	rts
; write the digits of d0 before a0
rt_digits:
	move.l d0,d1
	clr.w d1
	swap d1
	divu #10,d1
	move.w d1,d2
	swap d2
	move.w d0,d1
	divu #10,d1
	move.w d1,d2
	swap d1
	add.b #'0',d1
	move.b d1,-(a0)
	move.l d2,d0
	bne.s rt_digits
	rts

rt_fmt_fixed:
	tst.l d0
	smi d3
	bpl.s .p
	neg.l d0
.p:	move.w d0,d4
	mulu #10000,d4
	add.l #$8000,d4
	clr.w d4
	swap d4				; four decimals
	clr.w d0
	swap d0
	cmp.w #10000,d4
	bne.s .nc
	addq.l #1,d0
	moveq #0,d4
.nc:	lea rt_num+16(a4),a0
	bsr.s rt_digits
	lea rt_num+16(a4),a2
	tst.w d4
	beq.s rt_sign
	move.b #'.',(a2)+
	move.w #1000,d1
.d:	ext.l d4
	divu d1,d4
	add.b #'0',d4
	move.b d4,(a2)+
	clr.w d4
	swap d4
	beq.s rt_sign
	ext.l d1
	divu #10,d1
	bra.s .d

rt_fmt_bool:
	lea rt_false(pc),a0
	tst.b d0
	beq.s .f
	lea rt_true(pc),a0
.f:	rts
rt_true:	dc.b 4,"true"
rt_false:	dc.b 5,"false"
	even

	export sub,(sll)s		; text, first position (from 0), count
sub:	move.l 12(sp),a0
	move.l 16(sp),a1
	move.l 8(sp),d1
	move.l 4(sp),d0
	moveq #0,d2
	move.b (a0)+,d2
	tst.l d1
	bpl.s .p
	add.l d1,d0
	moveq #0,d1
.p:	sub.l d1,d2			; what is left of the text
	ble.s .none
	cmp.l d2,d0
	ble.s .fit
	move.l d2,d0
.fit:	tst.l d0
	ble.s .none
	add.l d1,a0
	move.b d0,(a1)+
	subq.w #1,d0
.l:	move.b (a0)+,(a1)+
	dbra d0,.l
	rts
.none:	clr.b (a1)
	rts

	export find,(ss)l		; the first position of the second text, or NOT_FOUND
	const NOT_FOUND,-1
find:	move.l 8(sp),a0
	move.l 4(sp),a1
	moveq #0,d1
	moveq #0,d2
	move.b (a0)+,d1
	move.b (a1)+,d2
	moveq #0,d0
.pos:	move.w d1,d3
	sub.w d0,d3
	cmp.w d2,d3
	blt.s .none
	lea 0(a0,d0.w),a2
	move.l a1,a3
	move.w d2,d3
	bra.s .in
.cmp:	cmp.b (a2)+,(a3)+
	bne.s .next
.in:	dbra d3,.cmp
	rts
.next:	addq.w #1,d0
	bra.s .pos
.none:	moveq #-1,d0
	rts

	export val,(s)l
val:	move.l 4(sp),a0
	moveq #0,d3
	move.b (a0)+,d3
	moveq #0,d0
	moveq #0,d4
	bra.s .sp
.skip:	addq.l #1,a0
.sp:	dbra d3,.chk
	rts
.chk:	cmp.b #' ',(a0)
	beq.s .skip
	cmp.b #'-',(a0)
	bne.s .in
	moveq #1,d4
	addq.l #1,a0
	bra.s .nx
.in:	moveq #0,d1
	move.b (a0)+,d1
	sub.b #'0',d1
	cmp.b #9,d1
	bhi.s .end
	move.l d0,d2
	lsl.l #3,d0
	add.l d2,d0
	add.l d2,d0
	add.l d1,d0
.nx:	dbra d3,.in
.end:	tst.w d4
	beq.s .pos
	neg.l d0
.pos:	rts

	export chr,(l)s
chr:	move.l 8(sp),a0
	move.b #1,(a0)+
	move.b 7(sp),(a0)
	rts

	export asc,(sl)l		; the character at a position, 0 outside
asc:	move.l 8(sp),a0
	move.l 4(sp),d1
	moveq #0,d0
	move.b (a0),d0
	cmp.l d0,d1
	bcc.s .out
	move.b 1(a0,d1.w),d0
	rts
.out:	moveq #0,d0
	rts

	export hex,(ll)s		; number, digits
hex:	move.l 12(sp),a0
	move.l 8(sp),d0
	move.l 4(sp),d1
	and.w #15,d1
	move.b d1,(a0)+
	add.w d1,a0
	bra.s .in
.l:	move.w d0,d2
	and.w #15,d2
	move.b rt_hexd(pc,d2.w),-(a0)
	lsr.l #4,d0
.in:	dbra d1,.l
	rts
rt_hexd: dc.b "0123456789ABCDEF"

	export upper,(s)s
upper:	moveq #'a',d2
	bra.s rt_case
	export lower,(s)s
lower:	moveq #'A',d2
rt_case:
	move.l 4(sp),a0
	move.l 8(sp),a1
	bsr rt_strcpy
	move.l 8(sp),a1
	moveq #0,d0
	move.b (a1)+,d0
	bra.s .in
.l:	move.b (a1),d1
	sub.b d2,d1
	cmp.b #25,d1
	bhi.s .n
	bchg #5,(a1)
.n:	addq.l #1,a1
.in:	dbra d0,.l
	rts

	export args,()s			; the command line
args:	move.l 4(sp),a1
	move.l a1,a2
	addq.l #1,a1
	moveq #0,d2
	move.l rt_arglen(a4),d0
	move.l rt_argptr(a4),a0
	bra.s .in
.l:	move.b (a0)+,d1
	cmp.b #' ',d1
	bcs.s .end
	move.b d1,(a1)+
	addq.w #1,d2
	cmp.w #127,d2
	beq.s .end
.in:	subq.l #1,d0
	bpl.s .l
.end:	tst.w d2
	beq.s .z
	cmp.b #' ',-(a1)
	bne.s .z
	subq.w #1,d2
	bra.s .end
.z:	move.b d2,(a2)
	rts

	export program_name,()s		; how the program was started: its name, or that of the icon
program_name:
	move.l 4(sp),a1
	clr.b (a1)
	tst.b rt_child(a4)
	bne.s .no
	move.l rt_wbmsg(a4),d0
	beq.s .cli
	move.l d0,a0
	move.l 28(a0),d0		; sm_NumArgs
	beq.s .no
	lsl.l #3,d0
	move.l 36(a0),a0
	move.l -4(a0,d0.l),a0		; the last one: a project comes after its tool
	move.l a0,a2
	moveq #-1,d0
.l:	addq.l #1,d0
	tst.b (a2)+
	bne.s .l
	bra.s .copy
.cli:	move.l rt_task(a4),a0
	move.l 172(a0),d0
	lsl.l #2,d0
	beq.s .no
	move.l d0,a0
	move.l 16(a0),d0		; cli_CommandName
	lsl.l #2,d0
	beq.s .no
	move.l d0,a0
	moveq #0,d0
	move.b (a0)+,d0
.copy:	cmp.l #127,d0
	bls.s .fit
	moveq #127,d0
.fit:	move.b d0,(a1)+
	bra.s .in
.c:	move.b (a0)+,(a1)+
.in:	dbra d0,.c
.no:	rts

; ---- text output ----

rt_print_bool:
	bsr rt_fmt_bool
	bra.s rt_print_str
rt_print_fixed:
	bsr rt_fmt_fixed
	bra.s rt_print_str
rt_print_int:
	bsr rt_fmt_int
rt_print_str:
	tst.b rt_console(a4)
	bne.s rt_conout
	bsr rt_need_screen
	moveq #0,d7
	move.b (a0)+,d7
	bra rt_text
rt_print_nl:
	moveq #10,d0
	bra.s rt_emit
rt_print_sp:
	moveq #' ',d0
rt_emit:
	tst.b rt_console(a4)
	bne.s rt_conc
	move.l d0,-(sp)
	bsr rt_need_screen
	move.l (sp)+,d0
	bra rt_putc

	export write_mem,(pl)v		; print characters from memory
write_mem:
	move.l 8(sp),a0
	move.l 4(sp),d7
	tst.b rt_console(a4)
	bne.s .con
	bsr rt_need_screen
	bra rt_text
.l:	move.b (a0)+,d0
	movem.l d7/a0,-(sp)
	bsr.s rt_conc
	movem.l (sp)+,d7/a0
.con:	subq.l #1,d7
	bpl.s .l
	rts

; console output, buffered up to the end of the line
rt_conout:
	moveq #0,d6
	move.b (a0)+,d6
	bra.s .in
.l:	move.b (a0)+,d0
	move.l a0,-(sp)
	bsr.s rt_conc
	move.l (sp)+,a0
.in:	dbra d6,.l
	rts
rt_conc:
	lea rt_outbuf(a4),a0
	move.l rt_outn(a4),d1
	move.b d0,0(a0,d1.l)
	addq.l #1,rt_outn(a4)
	cmp.b #10,d0
	beq.s rt_flush
	cmp.w #250,d1
	bcc.s rt_flush
	rts
rt_flush:
	move.l rt_outn(a4),d3
	beq.s .no
	clr.l rt_outn(a4)
	movem.l d6/d7,-(sp)
	move.l rt_dos(a4),a6
	jsr -60(a6)			; Output
	move.l d0,d1
	beq.s .nh
	lea rt_outbuf(a4),a0
	move.l a0,d2
	jsr -48(a6)			; Write
.nh:	movem.l (sp)+,d6/d7
.no:	rts
