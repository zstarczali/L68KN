; music.s -- a player for ProTracker modules (4 channels, 31 samples)

	var rt_module,4			; the module playing, 0: none
	var rt_modloop,2
	var rt_modpos,2
	var rt_modrow,2
	var rt_modtickn,2
	var rt_modspeed,2
	var rt_modtempo,2
	var rt_modacc,2
	var rt_modbreak,2		; the row to go on with in the next pattern, -1: none
	var rt_modjump,2		; the position to go on with, -1: none
	var rt_modrep,2			; go on with this row of this pattern, -1: none
	var rt_moddelay,2
	var rt_modvol,2			; 64 - the volume: starts as 0
	var rt_modoff,2			; channels the music leaves alone
	var rt_modsmp,128		; where each sample starts
	var rt_modch,232

MCELL	equ 0
MPTR	equ 4				; the sample, its length and its loop
MLOOP	equ 8
MLEN	equ 12
MLLEN	equ 14
MTPTR	equ 16				; what the next trigger starts
MTLEN	equ 20
MTRIG	equ 22
MPER	equ 24
MOUT	equ 26				; what is heard in this tick
MVOL	equ 28
MOVOL	equ 30
MTGT	equ 32				; the slide to a note
MTSPD	equ 34
MVSPD	equ 36				; vibrato: speed, depth, place
MVDEP	equ 38
MVPOS	equ 40
MRSPD	equ 42				; tremolo
MRDEP	equ 44
MRPOS	equ 46
MFINE	equ 48
MOFFS	equ 50
MLROW	equ 52				; the loop in a pattern
MLCNT	equ 54
MCHSIZE	equ 58

	export music_play,(p)v		; a module, over and over
music_play:
	moveq #1,d7
	bra.s rt_music
	export music_once,(p)v
music_once:
	moveq #0,d7
rt_music:
	bsr rt_needwave
	bsr music_stop
	move.l 4(sp),a2
	; the samples are behind the last pattern
	lea 952(a2),a0
	moveq #127,d1
	moveq #0,d2
.p:	move.b (a0)+,d0
	cmp.b d2,d0
	bls.s .q
	move.b d0,d2
.q:	dbra d1,.p
	addq.w #1,d2
	moveq #10,d0
	lsl.l d0,d2
	add.l #1084,d2
	add.l a2,d2
	lea rt_modsmp(a4),a1
	lea 42(a2),a0
	moveq #30,d1
.s:	move.l d2,(a1)+
	moveq #0,d0
	move.w (a0),d0
	add.l d0,d2
	add.l d0,d2
	lea 30(a0),a0
	dbra d1,.s
	lea rt_modch(a4),a0
	moveq #MCHSIZE*4/2-1,d1
.c:	clr.w (a0)+
	dbra d1,.c
	move.w d7,rt_modloop(a4)
	clr.w rt_modpos(a4)
	clr.w rt_modrow(a4)
	clr.w rt_modtickn(a4)
	clr.w rt_modacc(a4)
	clr.w rt_moddelay(a4)
	move.w #6,rt_modspeed(a4)
	move.w #125,rt_modtempo(a4)
	moveq #-1,d0
	move.w d0,rt_modbreak(a4)
	move.w d0,rt_modjump(a4)
	move.w d0,rt_modrep(a4)
	move.l a2,rt_module(a4)		; the interrupt goes on from here
	rts

	export music_stop,()v
music_stop:
	tst.l rt_module(a4)
	beq.s .no
	clr.l rt_module(a4)
	moveq #3,d0
.l:	btst d0,rt_modoff+1(a4)
	bne.s .n
	move.w d0,d1
	bsr rt_chan
	move.w #0,8(a1)
	move.w d1,d0
.n:	dbra d0,.l
.no:	rts

	export music_playing,()b
music_playing:
	moveq #0,d0
	tst.l rt_module(a4)
	beq.s .no
	moveq #1,d0
.no:	rts

	export music_level,(l)l		; how loud a channel is now, 0-64
music_level:
	moveq #0,d0
	tst.l rt_module(a4)
	beq.s .no
	move.l 4(sp),d1
	and.w #3,d1
	mulu #MCHSIZE,d1
	lea rt_modch(a4),a0
	add.w d1,a0
	tst.w MOUT(a0)
	beq.s .no
	move.w MOVOL(a0),d0
.no:	rts

	export music_volume,(l)v	; 0-64
music_volume:
	moveq #64,d0
	sub.l 4(sp),d0
	bpl.s .a
	moveq #0,d0
.a:	cmp.w #64,d0
	ble.s .b
	moveq #64,d0
.b:	move.w d0,rt_modvol(a4)
	rts

	export music_channels,(l)v	; 1 + 2 + 4 + 8: the channels it may use
music_channels:
	move.l 4(sp),d0
	not.w d0
	and.w #15,d0
	move.w d0,rt_modoff(a4)
	rts

; in the vertical blank
rt_modtick:
	tst.l rt_module(a4)
	beq.s .no
	move.w rt_modtempo(a4),d0
	add.w d0,rt_modacc(a4)
.l:	cmp.w #125,rt_modacc(a4)
	bcs.s .no
	sub.w #125,rt_modacc(a4)
	bsr.s rt_modstep
	tst.l rt_module(a4)
	bne.s .l
.no:	rts

rt_modstep:
	move.l rt_module(a4),a3
	tst.w rt_modtickn(a4)
	bne.s .fx
	tst.w rt_moddelay(a4)
	bne.s .fx
	; a new row
	lea 952(a3),a0
	add.w rt_modpos(a4),a0
	moveq #0,d0
	move.b (a0),d0
	moveq #10,d1
	lsl.l d1,d0
	lea 1084(a3),a0
	add.l d0,a0
	move.w rt_modrow(a4),d0
	lsl.w #4,d0
	add.w d0,a0
	lea rt_modch(a4),a2
	moveq #3,d7
.r:	move.l (a0)+,(a2)
	movem.l d7/a0,-(sp)
	bsr rt_modnote
	movem.l (sp)+,d7/a0
	lea MCHSIZE(a2),a2
	dbra d7,.r
	bra.s .out
.fx:	lea rt_modch(a4),a2
	moveq #3,d7
.f:	move.w d7,-(sp)
	bsr rt_modfx
	move.w (sp)+,d7
	lea MCHSIZE(a2),a2
	dbra d7,.f
.out:	bsr rt_modout
	move.l rt_module(a4),a3
	addq.w #1,rt_modtickn(a4)
	move.w rt_modtickn(a4),d0
	cmp.w rt_modspeed(a4),d0
	bcs .no
	clr.w rt_modtickn(a4)
	tst.w rt_moddelay(a4)
	beq.s .adv
	subq.w #1,rt_moddelay(a4)
	bne .no
.adv:	moveq #-1,d2
	move.w rt_modrep(a4),d0
	bmi.s .nrep
	move.w d0,rt_modrow(a4)
	move.w d2,rt_modrep(a4)
	rts
.nrep:	move.w rt_modjump(a4),d1
	move.w rt_modbreak(a4),d0
	move.w d2,rt_modjump(a4)
	move.w d2,rt_modbreak(a4)
	tst.w d1
	bpl.s .jump
	tst.w d0
	bpl.s .next
	addq.w #1,rt_modrow(a4)
	cmp.w #64,rt_modrow(a4)
	bcs.s .no
	moveq #0,d0
.next:	move.w d0,rt_modrow(a4)
	addq.w #1,rt_modpos(a4)
	moveq #0,d1
	move.b 950(a3),d1
	cmp.w rt_modpos(a4),d1
	bhi.s .no
	clr.w rt_modpos(a4)
	bra.s .end
.jump:	tst.w d0
	bpl.s .j1
	moveq #0,d0
.j1:	move.w d0,rt_modrow(a4)
	moveq #0,d0
	move.b 950(a3),d0
	cmp.w d0,d1
	bcs.s .j2
	moveq #0,d1
.j2:	move.w rt_modpos(a4),d0
	move.w d1,rt_modpos(a4)
	cmp.w d0,d1			; back: the end of the tune
	bhi.s .no
.end:	tst.w rt_modloop(a4)
	beq music_stop
.no:	rts

; the cell of channel a2 in the first tick of a row
rt_modnote:
	move.l (a2),d0
	move.l d0,d1
	swap d0
	move.w d0,d2
	and.w #$f000,d2
	lsr.w #8,d2
	move.w d1,d3
	and.w #$f000,d3
	lsr.w #8,d3
	lsr.w #4,d3
	or.w d3,d2			; the sample
	beq.s .nos
	cmp.w #31,d2
	bhi.s .nos
	subq.w #1,d2
	move.w d2,d3
	add.w d3,d3
	add.w d3,d3
	lea rt_modsmp(a4),a0
	move.l 0(a0,d3.w),d4
	mulu #30,d2
	lea 42(a3),a0
	add.w d2,a0
	move.l d4,MPTR(a2)
	move.w (a0)+,MLEN(a2)
	moveq #0,d3
	move.b (a0)+,d3
	and.w #15,d3
	move.w d3,MFINE(a2)
	moveq #0,d3
	move.b (a0)+,d3
	cmp.w #64,d3
	bls.s .vo
	moveq #64,d3
.vo:	move.w d3,MVOL(a2)
	moveq #0,d3
	move.w (a0)+,d3
	add.l d3,d4
	add.l d3,d4
	move.l d4,MLOOP(a2)
	move.w (a0),MLLEN(a2)
.nos:	moveq #0,d6
	move.b d1,d6			; the parameter
	move.w d1,d5
	lsr.w #8,d5
	and.w #15,d5			; the effect
	and.w #$fff,d0			; the note
	beq .nonote
	lea rt_modfine(pc),a0
	move.w MFINE(a2),d2
	add.w d2,d2
	mulu 0(a0,d2.w),d0
	add.l d0,d0
	swap d0
	cmp.w #3,d5
	beq.s .slide
	cmp.w #5,d5
	beq.s .slide
	move.w d0,MPER(a2)
	clr.w MVPOS(a2)
	clr.w MRPOS(a2)
	move.l MPTR(a2),MTPTR(a2)
	move.w MLEN(a2),MTLEN(a2)
	cmp.w #9,d5
	bne.s .noof
	tst.w d6
	beq.s .samof
	move.w d6,MOFFS(a2)
.samof:	moveq #0,d2
	move.w MOFFS(a2),d2
	lsl.l #7,d2
	moveq #0,d3
	move.w MLEN(a2),d3
	sub.l d2,d3
	ble.s .noof
	add.l d2,d2
	add.l d2,MTPTR(a2)
	move.w d3,MTLEN(a2)
.noof:	move.w d6,d2
	lsr.w #4,d2
	cmp.w #13,d2
	bne.s .trig
	cmp.w #14,d5			; a delayed note
	bne.s .trig
	move.w d6,d2
	and.w #15,d2
	bne.s .nonote
.trig:	st MTRIG(a2)
	bra.s .nonote
.slide:	move.w d0,MTGT(a2)
.nonote:
	move.w MPER(a2),MOUT(a2)
	move.w MVOL(a2),MOVOL(a2)
	move.w d5,d0
	add.w d0,d0
	lea .tab(pc),a0
	add.w 0(a0,d0.w),a0
	bsr.s .do
	move.w MPER(a2),MOUT(a2)
	move.w MVOL(a2),MOVOL(a2)
.none:	rts
.do:	jmp (a0)
.tab:	dc.w .none-.tab,.none-.tab,.none-.tab,.tspd-.tab
	dc.w .vib-.tab,.none-.tab,.none-.tab,.trem-.tab
	dc.w .none-.tab,.none-.tab,.none-.tab,.jump-.tab
	dc.w .vol-.tab,.break-.tab,.ext-.tab,.speed-.tab
.tspd:	tst.w d6
	beq.s .none
	move.w d6,MTSPD(a2)
	rts
.vib:	lea MVSPD(a2),a0
	bra.s .two
.trem:	lea MRSPD(a2),a0
.two:	move.w d6,d0
	lsr.w #4,d0
	beq.s .t1
	move.w d0,(a0)
.t1:	and.w #15,d6
	beq.s .none
	move.w d6,2(a0)
	rts
.jump:	move.w d6,rt_modjump(a4)
	rts
.break:	move.w d6,d0
	lsr.w #4,d0
	mulu #10,d0
	and.w #15,d6
	add.w d6,d0
	cmp.w #63,d0
	bls.s .b1
	moveq #0,d0
.b1:	move.w d0,rt_modbreak(a4)
	rts
.vol:	cmp.w #64,d6
	bls.s .v1
	moveq #64,d6
.v1:	move.w d6,MVOL(a2)
	rts
.speed:	tst.w d6
	beq.s .none
	cmp.w #32,d6
	bcc.s .tempo
	move.w d6,rt_modspeed(a4)
	rts
.tempo:	move.w d6,rt_modtempo(a4)
	rts
.ext:	move.w d6,d0
	lsr.w #4,d0
	and.w #15,d6
	cmp.w #1,d0
	beq.s .fup
	cmp.w #2,d0
	beq.s .fdown
	cmp.w #6,d0
	beq.s .loop
	cmp.w #10,d0
	beq rt_modvup
	cmp.w #11,d0
	beq rt_modvdown
	cmp.w #14,d0
	bne .none
	addq.w #1,d6
	move.w d6,rt_moddelay(a4)
	rts
.fup:	neg.w d6
.fdown:	add.w d6,MPER(a2)
	rts
.loop:	tst.w d6
	bne.s .l1
	move.w rt_modrow(a4),MLROW(a2)
	rts
.l1:	tst.w MLCNT(a2)
	bne.s .l2
	move.w d6,MLCNT(a2)
	bra.s .l3
.l2:	subq.w #1,MLCNT(a2)
	beq .none
.l3:	move.w MLROW(a2),rt_modrep(a4)
	rts

; the effect of channel a2 in the other ticks
rt_modfx:
	move.w MPER(a2),MOUT(a2)
	move.w MVOL(a2),MOVOL(a2)
	move.w 2(a2),d5
	moveq #0,d6
	move.b d5,d6
	lsr.w #8,d5
	and.w #15,d5
	add.w d5,d5
	lea .tab(pc),a0
	add.w 0(a0,d5.w),a0
	jmp (a0)
.tab:	dc.w .arp-.tab,.up-.tab,.down-.tab,.tone-.tab
	dc.w .vib-.tab,.tonev-.tab,.vibv-.tab,.trem-.tab
	dc.w .none-.tab,.none-.tab,.vols-.tab,.none-.tab
	dc.w .none-.tab,.none-.tab,.ext-.tab,.none-.tab
.arp:	tst.w d6
	beq.s .none
	moveq #0,d0
	move.w rt_modtickn(a4),d0
	divu #3,d0
	swap d0
	tst.w d0
	beq.s .none
	cmp.w #2,d0
	beq.s .a2
	lsr.w #4,d6
.a2:	and.w #15,d6
	beq.s .none
	add.w d6,d6
	lea rt_modarp(pc),a0
	move.w 0(a0,d6.w),d0
	mulu MPER(a2),d0
	swap d0
	move.w d0,MOUT(a2)
.none:	rts
.up:	neg.w d6
.down:	add.w MPER(a2),d6
	cmp.w #113,d6
	bge.s .u1
	moveq #113,d6
.u1:	cmp.w #907,d6
	ble.s .u2
	move.w #907,d6
.u2:	move.w d6,MPER(a2)
	move.w d6,MOUT(a2)
	rts
.tonev:	bsr.s .vols
.tone:	move.w MTGT(a2),d0
	beq.s .none
	move.w MTSPD(a2),d1
	move.w MPER(a2),d2
	cmp.w d0,d2
	beq.s .none
	bhi.s .to
	add.w d1,d2
	cmp.w d0,d2
	bcs.s .t1
	move.w d0,d2
	bra.s .t1
.to:	sub.w d1,d2
	cmp.w d0,d2
	bgt.s .t1
	move.w d0,d2
.t1:	move.w d2,MPER(a2)
	move.w d2,MOUT(a2)
	rts
.vols:	move.w d6,d0
	lsr.w #4,d0
	beq rt_modvdown
	move.w d0,d6
	bra rt_modvup
.vibv:	bsr.s .vols
.vib:	lea MVSPD(a2),a0
	bsr.s .wave
	add.w d0,MOUT(a2)
	rts
.trem:	lea MRSPD(a2),a0
	bsr.s .wave
	add.w d0,d0
	add.w MOVOL(a2),d0
	bpl.s .r1
	moveq #0,d0
.r1:	cmp.w #64,d0
	ble.s .r2
	moveq #64,d0
.r2:	move.w d0,MOVOL(a2)
	rts
; a0 = speed, depth, place: d0 = the wave * 2 * depth
.wave:	move.w 4(a0),d0
	move.w (a0),d1
	add.w d0,d1
	and.w #63,d1
	move.w d1,4(a0)
	move.w 2(a0),d2
	add.w d0,d0
	add.w d0,d0
	bsr rt_sin
	asr.l #2,d0			; +-16384
	muls d2,d0
	add.l d0,d0
	add.l d0,d0
	add.l d0,d0
	swap d0
	rts
.ext:	move.w d6,d0
	lsr.w #4,d0
	and.w #15,d6
	moveq #0,d1
	move.w rt_modtickn(a4),d1
	cmp.w #9,d0
	beq.s .again
	cmp.w #12,d0
	beq.s .cut
	cmp.w #13,d0
	bne.s .x
	cmp.w d6,d1
	bne.s .x
	tst.w MCELL(a2)			; delayed: only if there is a note
	beq.s .x
.trig:	st MTRIG(a2)
.x:	rts
.again:	tst.w d6
	beq.s .x
	divu d6,d1
	swap d1
	tst.w d1
	beq.s .trig
	rts
.cut:	cmp.w d6,d1
	bne.s .x
	clr.w MVOL(a2)
	clr.w MOVOL(a2)
	rts

rt_modvdown:
	neg.w d6
rt_modvup:
	add.w MVOL(a2),d6
	bpl.s .a
	moveq #0,d6
.a:	cmp.w #64,d6
	ble.s .b
	moveq #64,d6
.b:	move.w d6,MVOL(a2)
	move.w d6,MOVOL(a2)
	rts

; to the chip
rt_modout:
	moveq #0,d5			; channels that start a sample
	moveq #0,d0
	lea rt_modch(a4),a2
.l:	btst d0,rt_modoff+1(a4)
	bne.s .n
	tst.b MTRIG(a2)
	beq.s .n
	bset d0,d5
.n:	clr.b MTRIG(a2)
	lea MCHSIZE(a2),a2
	addq.w #1,d0
	cmp.w #4,d0
	bne.s .l
	tst.w d5
	beq.s .vol
	move.w d5,$dff096
	bsr rt_pwait
.vol:	move.l rt_wave(a4),a3
	lea 16(a3),a3			; silence
	lea $dff0a0,a1
	lea rt_modch(a4),a2
	moveq #0,d0
.v:	btst d0,rt_modoff+1(a4)
	bne.s .vn
	move.w MOUT(a2),d1
	beq.s .vn			; no note yet
	cmp.w #108,d1
	bcc.s .p
	moveq #108,d1
.p:	move.w d1,6(a1)
	moveq #64,d1
	sub.w rt_modvol(a4),d1
	mulu MOVOL(a2),d1
	lsr.w #6,d1
	move.w d1,8(a1)
	btst d0,d5
	beq.s .vn
	bsr rt_nosample
	lea rt_tone(a4),a0
	clr.b 0(a0,d0.w)
	move.l MTPTR(a2),(a1)
	move.w MTLEN(a2),4(a1)
	bne.s .vn
	move.l a3,(a1)
	move.w #2,4(a1)
.vn:	lea 16(a1),a1
	lea MCHSIZE(a2),a2
	addq.w #1,d0
	cmp.w #4,d0
	bne.s .v
	tst.w d5
	beq.s .done
	move.w d5,d0
	or.w #$8200,d0
	move.w d0,$dff096
	bsr rt_pwait
	; the part that repeats, or silence
	lea $dff0a0,a1
	lea rt_modch(a4),a2
	moveq #0,d0
.w:	btst d0,d5
	beq.s .wn
	cmp.w #1,MLLEN(a2)
	bls.s .quiet
	move.l MLOOP(a2),(a1)
	move.w MLLEN(a2),4(a1)
	bra.s .wn
.quiet:	move.l a3,(a1)
	move.w #2,4(a1)
.wn:	lea 16(a1),a1
	lea MCHSIZE(a2),a2
	addq.w #1,d0
	cmp.w #4,d0
	bne.s .w
.done:	rts

; 32768 * 2 ^ (-finetune / 96)
rt_modfine:
	dc.w 32768,32532,32298,32066,31835,31606,31379,31153
	dc.w 34716,34467,34219,33973,33728,33486,33245,33005
; 65536 * 2 ^ (-semitones / 12)
rt_modarp:
	dc.w 65535,61858,58386,55109,52016,49097,46341,43740
	dc.w 41285,38968,36781,34716,32768,30929,29193,27554
