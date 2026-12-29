; L68KN runtime: keyboard, mouse, joystick, sound, files.

; ---- input: a handler in front of the system's ----

	var rt_inport,36
	var rt_inio,48
	var rt_conio,48
	var rt_inint,24
	var rt_event,24
	var rt_keyq,128			; 32 * (code.w, qualifier.w)
	var rt_qin,4
	var rt_qout,4
	var rt_mx,4			; the pointer in screen pixels
	var rt_my,4
	var rt_mclick,4
	var rt_keydown,128
	var rt_mbut,4			; button states: left, right, middle
	var rt_lastq,4
	var rt_conv,16
	var rt_inon,1
	var rt_ptron,1

rt_inname:	dc.b "input.device",0
rt_conname:	dc.b "console.device",0
	even

rt_input_on:
	tst.b rt_inon(a4)
	bne .no
	move.l 4.w,a6
	moveq #-1,d0
	jsr -330(a6)			; AllocSignal
	lea rt_inport(a4),a0
	move.b #4,8(a0)
	clr.b 14(a0)
	move.b d0,15(a0)
	move.l rt_task(a4),16(a0)
	lea 20(a0),a1			; an empty message list
	move.l a1,8(a1)
	addq.l #4,a1
	clr.l (a1)
	move.l a1,-4(a1)
	lea rt_inio(a4),a1
	bsr.s .io
	lea rt_conio(a4),a1
	bsr.s .io
	lea rt_conname(pc),a0
	moveq #-1,d0
	moveq #0,d1
	lea rt_conio(a4),a1
	jsr -444(a6)			; OpenDevice
	tst.l rt_sysscr(a4)
	bne.s .only			; the window gets the input
	lea rt_inname(pc),a0
	moveq #0,d0
	moveq #0,d1
	lea rt_inio(a4),a1
	jsr -444(a6)
	tst.l d0
	bne.s .no
	lea rt_inint(a4),a0
	move.b #2,8(a0)
	move.b #100,9(a0)
	move.l a4,14(a0)
	lea rt_handler,a1
	move.l a1,18(a0)
	moveq #9,d0			; IND_ADDHANDLER
	bsr.s rt_inputcmd
.only:	st rt_inon(a4)
.no:	rts
.io:	move.b #5,8(a1)
	lea rt_inport(a4),a0
	move.l a0,14(a1)
	move.w #48,18(a1)
	rts

rt_inputcmd:
	lea rt_inio(a4),a1
	move.w d0,28(a1)
	lea rt_inint(a4),a0
	move.l a0,40(a1)
	move.l 4.w,a6
	jmp -456(a6)			; DoIO

rt_input_off:
	tst.b rt_inon(a4)
	beq.s .no
	clr.b rt_inon(a4)
	move.l 4.w,a6
	tst.l rt_sysscr(a4)
	bne.s .only
	moveq #10,d0			; IND_REMHANDLER
	bsr.s rt_inputcmd
	lea rt_inio(a4),a1
	jsr -450(a6)			; CloseDevice
.only:	lea rt_conio(a4),a1
	jsr -450(a6)
	moveq #0,d0
	move.b rt_inport+15(a4),d0
	jsr -336(a6)			; FreeSignal
	lea rt_keydown(a4),a0
	move.l #128,d0
	bsr rt_clear
.no:	rts

; a0 = events, a1 = small data; nothing is passed on
rt_handler:
	movem.l d2-d4/a2-a4,-(sp)
	move.l a1,a4
.next:	move.l a0,d0
	beq .end
	move.b 4(a0),d0
	move.w 6(a0),d1			; ie_Code
	move.w 8(a0),d2			; ie_Qualifier
	cmp.b #1,d0
	beq .key
	cmp.b #2,d0
	bne .skip
	; the mouse
	cmp.b #$68,d1
	bne.s .m1
	addq.l #1,rt_mclick(a4)
	bset #0,rt_mbut+3(a4)
.m1:	cmp.b #$e8,d1
	bne.s .m2
	bclr #0,rt_mbut+3(a4)
.m2:	cmp.b #$69,d1
	bne.s .m3
	bset #1,rt_mbut+3(a4)
.m3:	cmp.b #$e9,d1
	bne.s .m4
	bclr #1,rt_mbut+3(a4)
.m4:	move.w 10(a0),d3
	ext.l d3
	move.w 12(a0),d4
	ext.l d4
	cmp.l #640,rt_vw(a4)
	bne.s .lo
	add.l d3,d3
.lo:	add.l rt_mx(a4),d3
	bpl.s .x0
	moveq #0,d3
.x0:	cmp.l rt_vw(a4),d3
	blt.s .x1
	move.l rt_vw(a4),d3
	subq.l #1,d3
.x1:	move.l d3,rt_mx(a4)
	add.l rt_my(a4),d4
	bpl.s .y0
	moveq #0,d4
.y0:	cmp.l rt_vh(a4),d4
	blt.s .y1
	move.l rt_vh(a4),d4
	subq.l #1,d4
.y1:	move.l d4,rt_my(a4)
	bra.s .skip
.key:	move.w d1,d3
	and.w #127,d3
	lea rt_keydown(a4),a2
	add.w d3,a2
	btst #7,d1
	sne d4
	not.b d4
	move.b d4,(a2)
	beq.s .skip			; a key going up is not queued
	cmp.w #$60,d3
	bcc.s .skip			; nor are Shift, Ctrl, Alt, Amiga
	move.l rt_qin(a4),d3
	move.l d3,d4
	addq.l #4,d4
	and.w #127,d4
	cmp.l rt_qout(a4),d4
	beq.s .skip			; full
	lea rt_keyq(a4),a2
	add.l d3,a2
	move.w d1,(a2)+
	move.w d2,(a2)
	move.l d4,rt_qin(a4)
.skip:	move.l (a0),a0
	bra .next
.end:	moveq #0,d0
	movem.l (sp)+,d2-d4/a2-a4
	rts

	export inkey,()l		; the next key: a character, 256 + raw code of a special key, or 0
inkey:	bsr rt_need_screen
	bsr rt_poll
	st rt_wasked(a4)
	bsr rt_event_get		; from a menu, a button, the window
	beq.s .keys
	clr.l rt_lastq(a4)
	rts
.keys:
	move.l rt_qout(a4),d0
	cmp.l rt_qin(a4),d0
	beq.s .none
	lea rt_keyq(a4),a0
	add.l d0,a0
	addq.l #4,d0
	and.w #127,d0
	move.l d0,rt_qout(a4)
	moveq #0,d1
	move.w (a0)+,d1
	moveq #0,d2
	move.w (a0),d2
	move.l d2,rt_lastq(a4)
	cmp.w #$46,d1			; Del
	beq.s .special
	cmp.w #$4c,d1			; cursor keys, F1-F10, Help
	bcs.s .conv
.special:
	move.l d1,d0
	add.w #256,d0
	rts
.conv:	lea rt_event(a4),a0
	clr.l (a0)
	move.w #$0100,4(a0)		; IECLASS_RAWKEY
	move.w d1,6(a0)
	move.w d2,8(a0)
	clr.l 10(a0)
	lea rt_conv(a4),a1
	move.b #0,(a1)
	moveq #16,d1
	sub.l a2,a2
	move.l rt_conio+20(a4),a6
	jsr -48(a6)			; RawKeyConvert
	cmp.l #1,d0
	blt inkey			; a dead key
	moveq #0,d0
	move.b rt_conv(a4),d0
	rts
.none:	bsr rt_idle
	moveq #0,d0
	rts

	export wait_key,()l
wait_key:
	bsr inkey
	tst.l d0
	bne.s .key
	bsr rt_sleep			; let the others work
	bra.s wait_key
.key:	rts

	export key_shift,()b		; was Shift held with the last key of inkey()?
key_shift:
	moveq #3,d1
	bra.s rt_qual
	export key_ctrl,()b
key_ctrl:
	moveq #8,d1
	bra.s rt_qual
	export key_amiga,()b
key_amiga:
	move.w #$c0,d1
rt_qual:
	and.w rt_lastq+2(a4),d1
	sne d0
	neg.b d0
	and.l #1,d0
	rts

	export key,(l)b			; is the key with this raw code held?
key:	bsr rt_need_screen
	bsr rt_poll
	move.l 4(sp),d1
	and.w #127,d1
	lea rt_keydown(a4),a0
	moveq #0,d0
	move.b 0(a0,d1.w),d0
	neg.b d0
	rts
	const KEY_SPACE,$40
	const KEY_RETURN,$44
	const KEY_ESC,$45
	const KEY_TAB,$42
	const KEY_BACKSPACE,$41
	const KEY_DEL,$46
	const KEY_UP,$4c
	const KEY_DOWN,$4d
	const KEY_RIGHT,$4e
	const KEY_LEFT,$4f
	const KEY_F1,$50
	const KEY_HELP,$5f
	const KEY_1,$01
	const KEY_2,$02
	const KEY_3,$03
	const KEY_4,$04
	const KEY_5,$05
	const KEY_6,$06
	const KEY_7,$07
	const KEY_8,$08
	const KEY_9,$09
	const KEY_0,$0a
	const KEY_Q,$10
	const KEY_W,$11
	const KEY_E,$12
	const KEY_R,$13
	const KEY_T,$14
	const KEY_Y,$15
	const KEY_U,$16
	const KEY_I,$17
	const KEY_O,$18
	const KEY_P,$19
	const KEY_A,$20
	const KEY_S,$21
	const KEY_D,$22
	const KEY_F,$23
	const KEY_G,$24
	const KEY_H,$25
	const KEY_J,$26
	const KEY_K,$27
	const KEY_L,$28
	const KEY_Z,$31
	const KEY_X,$32
	const KEY_C,$33
	const KEY_V,$34
	const KEY_B,$35
	const KEY_N,$36
	const KEY_M,$37
	const KEY_F2,$51
	const KEY_F3,$52
	const KEY_F4,$53
	const KEY_F5,$54
	const KEY_F6,$55
	const KEY_F7,$56
	const KEY_F8,$57
	const KEY_F9,$58
	const KEY_F10,$59
	const KEY_SHIFT,$60
	const KEY_CTRL,$63
	const KEY_ALT,$64
	export any_key,()b		; is any key held?
any_key:
	bsr rt_need_screen
	bsr rt_poll
	lea rt_keydown(a4),a0
	moveq #31,d1
	moveq #0,d0
.l:	or.l (a0)+,d0
	dbra d1,.l
	tst.l d0
	beq.s .no
	moveq #1,d0
.no:	rts
	const KEY_LSHIFT,$60
	const KEY_RSHIFT,$61
	const KEY_LALT,$64
	const KEY_RALT,$65
	const KEY_LAMIGA,$66
	const KEY_RAMIGA,$67

; wait until a key, the left mouse button or the fire button is pressed
rt_waitany:
	tst.l rt_wbwin(a4)
	beq.s .wait
	tst.b rt_wasked(a4)
	bne.s .done
.wait:	move.l rt_qin(a4),rt_qout(a4)
	clr.l rt_mclick(a4)
.l:	bsr rt_poll
	bsr rt_idle
	move.l rt_qin(a4),d0
	cmp.l rt_qout(a4),d0
	bne.s .go
	tst.l rt_mclick(a4)
	bne.s .go
	bsr rt_event_get
	bne.s .go
	btst #7,$bfe001
	bne.s .l
.go:	move.l rt_qin(a4),rt_qout(a4)
.done:	rts

	export joy,(l)l			; port 1 (joystick) or 0 (mouse port)
	const JOY_UP,1
	const JOY_DOWN,2
	const JOY_LEFT,4
	const JOY_RIGHT,8
	const JOY_FIRE,16
joy:	moveq #7,d2
	lea $dff00c,a0
	tst.l 4(sp)
	bne.s .p
	moveq #6,d2
	subq.l #2,a0
.p:	move.w (a0),d1
	moveq #0,d0
	btst #1,d1
	beq.s .a
	addq.w #8,d0
.a:	btst #9,d1
	beq.s .b
	addq.w #4,d0
.b:	move.w d1,d3
	lsr.w #1,d3
	eor.w d1,d3
	btst #0,d3
	beq.s .c
	addq.w #2,d0
.c:	btst #8,d3
	beq.s .d
	addq.w #1,d0
.d:	btst d2,$bfe001
	bne.s .e
	add.w #16,d0
.e:	rts

	export mouse_x,()l
mouse_x:
	move.l rt_mx(a4),d0
	rts
	export mouse_y,()l
mouse_y:
	move.l rt_my(a4),d0
	rts
	export mouse_button,(l)b	; 0 left, 1 right: is it held?
mouse_button:
	bsr rt_need_screen
	bsr rt_poll
	bsr rt_idle
	move.l rt_mbut(a4),d1
	move.l 4(sp),d2
	moveq #0,d0
	btst d2,d1
	beq.s .no
	moveq #1,d0
.no:	rts
	export mouse_clicks,()l		; left clicks since the last call
mouse_clicks:
	bsr rt_poll
	move.l rt_mclick(a4),d0
	sub.l d0,rt_mclick(a4)
	rts

	export mouse_show,(b)v		; the pointer (hardware sprite 0)
mouse_show:
	bsr rt_nosys			; the system has its own
	move.b 7(sp),rt_ptron(a4)
	bne.s .on
	moveq #0,d0
	bra rt_sproff
.on:
rt_ptrset:
	clr.l -(sp)
	pea rt_pointer(pc)
	clr.l -(sp)
	bsr sprite_set
	lea 12(sp),sp
	rts
rt_pointer:
	dc.w 11,1,2,3
	dc.l $ffffff,$000000,$ff8800,0,0,0,0,0,0,0,0,0,0,0,0
	dc.w $c000,$0000,$a000,$4000,$9000,$6000,$8800,$7000,$8400,$7800,$8200,$7c00
	dc.w $8700,$7800,$9400,$6800,$a200,$4400,$c200,$0400,$0100,$0000

; in the vertical blank: put the pointer sprite where the mouse is
rt_ptrtick:
	tst.b rt_ptron(a4)
	beq.s .no
	tst.b rt_on(a4)
	beq.s .no
	move.l rt_mx(a4),d1
	cmp.l #640,rt_vw(a4)
	bne.s .lo
	lsr.l #1,d1
.lo:	move.l rt_my(a4),d2
	moveq #0,d0
	bra rt_sprmove
.no:	rts

; ---- sound: Paula's four channels ----

	var rt_wave,4			; chip memory: square wave 16, silence 16, noise 1024
	var rt_beept,8			; frames left of beep, by channel
	var rt_tunes,608		; 4 * 152: the background tunes
	var rt_samn,8			; frames left of a sample, -1: for ever
	var rt_tone,4			; per channel: 1 = the square wave is playing

TUNE	equ 152
TPOS	equ 0				; the next character
TLEN	equ 2				; default length
TOCT	equ 4
TVOL	equ 6
TWAIT	equ 8				; frames left of this note
TLOOP	equ 10
TOFF	equ 12				; the note stops when TWAIT gets here
TTEXT	equ 16				; length byte and text; 0 = not playing

rt_needwave:
	tst.l rt_wave(a4)
	bne.s .ok
	movem.l d0-d7/a0-a3,-(sp)
	move.l #1056,d0
	moveq #2,d1
	bsr rt_alloc
	move.l d0,a0
	move.l #$60606060,(a0)
	move.l #$60606060,4(a0)
	move.l #$a0a0a0a0,8(a0)
	move.l #$a0a0a0a0,12(a0)
	lea 32(a0),a1
	move.w #1023,d2
	moveq #1,d1
.n:	lsr.l #1,d1			; a shift register makes the noise
	bcc.s .z
	eor.l #$d0000001,d1
.z:	move.b d1,(a1)+
	dbra d2,.n
	move.l a0,rt_wave(a4)
	movem.l (sp)+,d0-d7/a0-a3
.ok:	rts

; a1 = the registers of channel d0; keeps the rest
rt_chan:
	and.w #3,d0
	move.w d0,a1
	add.w a1,a1
	add.w a1,a1
	add.w a1,a1
	add.w a1,a1
	add.l #$dff0a0,a1
	rts

; restart channel d0: a0 = samples, d1 = words, d2 = period, d3 = volume, d4 = 1: repeat
rt_start_sample:
	bsr.s rt_chan
	moveq #1,d5
	lsl.w d0,d5
	move.w d5,$dff096		; DMA off
	bsr rt_pwait
	move.l a0,(a1)
	move.w d1,4(a1)
	move.w d2,6(a1)
	move.w d3,8(a1)
	move.w d5,d6
	or.w #$8200,d6
	move.w d6,$dff096
	tst.w d4
	bne.s .rep
	bsr rt_pwait
	move.l rt_wave(a4),a0		; then silence
	lea 16(a0),a0
	move.l a0,(a1)
	move.w #2,4(a1)
.rep:	lea rt_tone(a4),a0
	clr.b 0(a0,d0.w)
rt_nosample:
	lea rt_samn(a4),a0
	add.w d0,a0
	add.w d0,a0
	clr.w (a0)
	rts
; Paula needs a moment to notice: seven raster lines
rt_pwait:
	moveq #6,d7
.wl:	move.b $dff006,d6
.wv:	cmp.b $dff006,d6
	beq.s .wv
	dbra d7,.wl
	rts

; the square wave on channel d0 with period d2 and volume d3
rt_square:
	bsr rt_needwave
	cmp.w #113,d2
	bcc.s .p
	moveq #113,d2
.p:	lea rt_tone(a4),a0
	tst.b 0(a0,d0.w)
	bne.s .on
	move.l a0,-(sp)
	move.l rt_wave(a4),a0
	moveq #8,d1
	moveq #1,d4
	bsr rt_start_sample
	move.l (sp)+,a0
	st 0(a0,d0.w)
	rts
.on:	bsr rt_chan
	move.w d2,6(a1)
	move.w d3,8(a1)
	rts

	export tone,(lll)v		; channel 0-3, frequency in Hz, volume 0-64
tone:	move.l #221681,d0		; PAL clock / 16
	move.l 8(sp),d1
	ble.s sound_off_12
	bsr rt_udiv
	move.l d0,d2
	move.l 12(sp),d0
	and.w #3,d0
	move.l 4(sp),d3
	bra.s rt_square
sound_off_12:
	move.l 12(sp),d0
	bra.s rt_silence

	export sound_off,(l)v
sound_off:
	move.l 4(sp),d0
rt_silence:
	bsr rt_chan
	move.w #0,8(a1)
	bsr rt_nosample
	lea rt_tunes(a4),a0
	mulu #TUNE,d0
	clr.b TTEXT(a0,d0.w)
	rts

	export volume,(ll)v		; channel, 0-64
volume:	move.l 8(sp),d0
	bsr rt_chan
	move.w 6(sp),8(a1)
	rts

	export noise,(lll)v		; channel, period (124 is the highest), volume
noise:	bsr rt_needwave
	move.l 12(sp),d0
	and.w #3,d0
	move.l rt_wave(a4),a0
	lea 32(a0),a0
	move.w #512,d1
	move.l 8(sp),d2
	move.l 4(sp),d3
	moveq #1,d4
	bra rt_start_sample

; A sample asset: rate.l, length in words.l, the samples
	export sample_play,(lpl)v	; channel, sample, volume
sample_play:
	moveq #0,d4
	bra.s rt_sample
	export sample_loop,(lpl)v
sample_loop:
	moveq #1,d4
rt_sample:
	bsr rt_needwave
	move.l 8(sp),a0
	move.l #3546895,d0
	move.l (a0)+,d1
	bsr rt_udiv
	move.l d0,d2
	move.l (a0)+,d1
	move.l 12(sp),d0
	and.w #3,d0
	move.l 4(sp),d3
	move.l d1,-(sp)
	bsr rt_start_sample
	move.l (sp)+,d2
	moveq #-1,d1
	tst.w d4
	bne.s .set
	move.l 8(sp),a0			; words * 100 / rate = frames
	move.w d0,d5
	moveq #100,d0
	mulu d2,d0
	move.l (a0),d1
	bsr rt_udiv
	move.l d0,d1
	addq.l #1,d1
	move.w d5,d0
.set:	lea rt_samn(a4),a0
	add.w d0,a0
	add.w d0,a0
	move.w d1,(a0)
	rts

	export sample_stop,(l)v
sample_stop:
	bra sound_off
	export sample_playing,(l)b
sample_playing:
	move.l 4(sp),d1
	and.w #3,d1
	add.w d1,d1
	lea rt_samn(a4),a0
	moveq #0,d0
	tst.w 0(a0,d1.w)
	beq.s .no
	moveq #1,d0
.no:	rts

	export note_hertz,(l)l		; the frequency of a note, for tone()
note_hertz:
	move.l 4(sp),d1
	bsr.s rt_note
	moveq #0,d1
	move.w d2,d1
	move.l #221681,d0
	bra rt_udiv

; the period of note d1 (octave * 12 + semitone) -> d2
rt_note:
	ext.l d1
	divu #12,d1
	move.l d1,d2
	swap d2
	add.w d2,d2
	lea rt_periods,a0
	move.w 0(a0,d2.w),d2
	and.w #15,d1
	lsr.w d1,d2
	rts

	export beep,(lll)v		; channel, note (57 = 440 Hz), frames; does not wait
beep:	move.l 8(sp),d1
	bsr.s rt_note
	move.l 12(sp),d0
	and.w #3,d0
	lea rt_beept(a4),a0
	add.w d0,a0
	add.w d0,a0
	move.w 6(sp),(a0)
	moveq #48,d3
	bra rt_square

	export play_loop,(ls)v		; channel, tune: repeats
play_loop:
	moveq #1,d2
	bra.s rt_play
	export play,(ls)v		; channel, tune: "o4 l10 c d e8 r >c<"
play:	moveq #0,d2
rt_play:
	bsr rt_needwave
	move.l 8(sp),d0
	and.w #3,d0
	mulu #TUNE,d0
	lea rt_tunes(a4),a2
	add.w d0,a2
	clr.b TTEXT(a2)
	move.w d2,TLOOP(a2)
	clr.w TPOS(a2)
	clr.w TWAIT(a2)
	clr.w TOFF(a2)
	move.w #10,TLEN(a2)
	move.w #4,TOCT(a2)
	move.w #48,TVOL(a2)
	move.l 4(sp),a0
	lea TTEXT(a2),a1
	move.b (a0)+,d1			; the length last: the interrupt looks at it
	bpl.s .ok
	moveq #127,d1
.ok:	moveq #0,d0
	move.b d1,d0
	addq.l #1,a1
	bra.s .in
.l:	move.b (a0)+,(a1)+
.in:	dbra d0,.l
	move.b d1,TTEXT(a2)
	rts

	export playing,(l)b
playing:
	move.l 4(sp),d0
	and.w #3,d0
	move.w d0,d1
	mulu #TUNE,d0
	lea rt_tunes(a4),a0
	tst.b TTEXT(a0,d0.w)
	bne.s .yes
	lea rt_beept(a4),a0
	add.w d1,d1
	tst.w 0(a0,d1.w)
	bne.s .yes
	moveq #0,d0
	rts
.yes:	moveq #1,d0
	rts

; the sound driver, in the vertical blank
rt_sndtick:
	tst.l rt_wave(a4)
	beq .no
	bsr rt_modtick
	moveq #0,d7			; channel
.ch:	lea rt_beept(a4),a0
	add.w d7,a0
	add.w d7,a0
	tst.w (a0)
	beq.s .nb
	subq.w #1,(a0)
	bne.s .nb
	bsr.s .quiet
.nb:	lea rt_samn(a4),a0
	add.w d7,a0
	add.w d7,a0
	tst.w (a0)
	ble.s .ns
	subq.w #1,(a0)
.ns:	move.w d7,d0
	mulu #TUNE,d0
	lea rt_tunes(a4),a2
	add.w d0,a2
	tst.b TTEXT(a2)
	beq.s .nx
	move.w TWAIT(a2),d0
	beq.s .parse
	subq.w #1,d0
	move.w d0,TWAIT(a2)
	beq.s .parse
	cmp.w TOFF(a2),d0
	bne.s .nx
	bsr.s .quiet
	bra.s .nx
.parse:	move.l d7,-(sp)
	bsr.s rt_tune
	move.l (sp)+,d7
.nx:	addq.w #1,d7
	cmp.w #4,d7
	bne.s .ch
.no:	rts
.quiet:	move.w d7,d0
	bsr rt_chan
	move.w #0,8(a1)
	rts

; read the tune a2 of channel d7 up to the next note
rt_tune:
	moveq #0,d6			; protects against a loop without notes
.next:	bsr .get
	beq .end
	moveq #11,d1
	lea rt_notes(pc),a0
	cmp.b #'r',d0
	beq.s .rest
	cmp.b #'>',d0
	beq .up
	cmp.b #'<',d0
	beq .down
	cmp.b #'o',d0
	beq .oct
	cmp.b #'l',d0
	beq .len
	cmp.b #'v',d0
	beq .vol
	sub.b #'a',d0
	cmp.b #6,d0
	bhi.s .next
	ext.w d0
	moveq #0,d5
	move.b 0(a0,d0.w),d5
	bsr .get
	beq.s .nat
	cmp.b #'#',d0
	beq.s .sharp
	cmp.b #'+',d0
	beq.s .sharp
	cmp.b #'-',d0
	bne.s .back
	subq.w #1,d5
	bra.s .nat
.sharp:	addq.w #1,d5
	bra.s .nat
.back:	subq.w #1,TPOS(a2)
.nat:	move.w TOCT(a2),d0
	mulu #12,d0
	add.w d0,d5
	bsr .num
	move.w d5,d1
	bsr rt_note
	move.w d7,d0
	move.w TVOL(a2),d3
	bra rt_square
.rest:	bsr .num
	move.w d7,d0
	bsr rt_chan
	move.w #0,8(a1)
	rts
.up:	addq.w #1,TOCT(a2)
	bra .next
.down:	subq.w #1,TOCT(a2)
	bra .next
.oct:	bsr.s .value
	move.w d1,TOCT(a2)
	bra .next
.len:	bsr.s .value
	move.w d1,TLEN(a2)
	bra .next
.vol:	bsr.s .value
	move.w d1,TVOL(a2)
	bra .next
.end:	tst.w TLOOP(a2)
	beq.s .stop
	tst.w d6
	bne.s .stop
	moveq #1,d6
	clr.w TPOS(a2)
	bra .next
.stop:	clr.b TTEXT(a2)
	move.w d7,d0
	bsr rt_chan
	move.w #0,8(a1)
	rts
; the length after a note, or the default one
.num:	bsr.s .value
	tst.w d1
	bne.s .n1
	move.w TLEN(a2),d1
.n1:	move.w d1,TWAIT(a2)
	moveq #1,d0
	cmp.w #1,d1
	bne.s .n2
	moveq #0,d0
.n2:	move.w d0,TOFF(a2)		; the last frame is silent
	rts
; a number -> d1, 0 if there is none
.value:	moveq #0,d1
.v:	bsr.s .get
	beq.s .vd
	sub.b #'0',d0
	cmp.b #9,d0
	bhi.s .vb
	mulu #10,d1
	add.w d0,d1
	bra.s .v
.vb:	subq.w #1,TPOS(a2)
.vd:	rts
; the next character -> d0, Z at the end
.get:	moveq #0,d0
	move.w TPOS(a2),d2
	cmp.b TTEXT(a2),d2
	bcc.s .g0
	lea TTEXT+1(a2),a1
	move.b 0(a1,d2.w),d0
	addq.w #1,TPOS(a2)
	tst.w d0
	rts
.g0:	moveq #0,d0
	rts
rt_notes:	dc.b 9,11,0,2,4,5,7
	even

	export sound_reset,()v
sound_reset:
rt_sndoff:
	tst.l rt_wave(a4)
	beq.s .no
	move.w #15,$dff096
	lea rt_tunes(a4),a0
	clr.b TTEXT(a0)
	clr.b TUNE+TTEXT(a0)
	clr.b 2*TUNE+TTEXT(a0)
	clr.b 3*TUNE+TTEXT(a0)
	clr.l rt_module(a4)
	clr.l rt_samn(a4)
	clr.l rt_samn+4(a4)
	clr.l rt_tone(a4)
	clr.l rt_beept(a4)
	clr.l rt_beept+4(a4)
.no:	rts

; ---- files ----
; The floppy driver of Kickstart 1.x needs the blitter, so it is given back
; during DOS calls.

	var rt_fib,264
	var rt_dirlock,4
	var rt_cbuf2,260
	var rt_dirkind,4
	var rt_drives,260
	var rt_drivep,4			; the next one for dir_next, 0: it lists a directory

rt_dos_in:
	tst.b rt_on(a4)
	beq.s .no
	tst.l rt_sysscr(a4)
	bne.s .no
	move.l rt_gfx(a4),a6
	jsr -228(a6)
	jsr -462(a6)			; DisownBlitter
.no:	move.l rt_dos(a4),a6
	rts
; keeps d0
rt_dos_out:
	tst.b rt_on(a4)
	beq.s .no
	tst.l rt_sysscr(a4)
	bne.s .no
	move.l d0,-(sp)
	move.l rt_gfx(a4),a6
	jsr -456(a6)			; OwnBlitter
	jsr -228(a6)
	move.l (sp)+,d0
.no:	rts

; a0 = a string -> d1 = the same text with a zero at the end
rt_cstr:
	lea rt_cbuf(a4),a1
	move.l a1,d1
	moveq #0,d0
	move.b (a0)+,d0
	bra.s .in
.l:	move.b (a0)+,(a1)+
.in:	dbra d0,.l
	clr.b (a1)
	rts

	export file_load,(spl)l		; name, where, at most: bytes read or -1
file_load:
	bsr.s rt_dos_in
	move.l 12(sp),a0
	bsr.s rt_cstr
	move.l #1005,d2
	jsr -30(a6)			; Open
	move.l d0,d4
	beq.s .bad
	move.l d4,d1
	move.l 8(sp),d2
	move.l 4(sp),d3
	jsr -42(a6)			; Read
	move.l d0,d5
	move.l d4,d1
	jsr -36(a6)			; Close
	move.l d5,d0
	bra.s rt_dos_out
.bad:	moveq #-1,d0
	bra.s rt_dos_out

	export file_save,(spl)b		; name, from, length
file_save:
	bsr rt_dos_in
	move.l 12(sp),a0
	bsr.s rt_cstr
	move.l #1006,d2
	jsr -30(a6)
	move.l d0,d4
	beq.s .bad
	move.l d4,d1
	move.l 8(sp),d2
	move.l 4(sp),d3
	jsr -48(a6)			; Write
	move.l d0,d5
	move.l d4,d1
	jsr -36(a6)
	cmp.l 4(sp),d5
	bne.s .bad
	moveq #1,d0
	bra rt_dos_out
.bad:	moveq #0,d0
	bra rt_dos_out

	export file_delete,(s)b
file_delete:
	bsr rt_dos_in
	move.l 4(sp),a0
	bsr rt_cstr
	jsr -72(a6)
rt_dosbool:
	tst.l d0
	beq rt_dos_out
	moveq #1,d0
	bra rt_dos_out

	export file_rename,(ss)b	; from, to
file_rename:
	bsr rt_dos_in
	move.l 4(sp),a0
	bsr rt_cstr
	lea rt_cbuf2(a4),a1		; two names are needed: put the second one here
	move.l d1,a0
.c:	move.b (a0)+,(a1)+
	bne.s .c
	move.l 8(sp),a0
	bsr rt_cstr
	lea rt_cbuf2(a4),a1
	move.l a1,d2
	jsr -78(a6)
	bra.s rt_dosbool

	export make_dir,(s)b
make_dir:
	bsr rt_dos_in
	move.l 4(sp),a0
	bsr rt_cstr
	jsr -120(a6)			; CreateDir
	move.l d0,d1
	beq rt_dos_out
	jsr -90(a6)
	moveq #1,d0
	bra rt_dos_out

	export file_size,(s)l		; -1: there is no such file
file_size:
	bsr rt_dos_in
	move.l 4(sp),a0
	bsr rt_cstr
	moveq #-2,d2
	jsr -84(a6)			; Lock
	move.l d0,d4
	beq.s .bad
	move.l d4,d1
	lea rt_fib(a4),a0
	move.l a0,d2
	jsr -102(a6)			; Examine
	move.l d4,d1
	jsr -90(a6)			; UnLock
	tst.l rt_fib+4(a4)
	bpl.s .bad			; a directory
	move.l rt_fib+124(a4),d0
	bra rt_dos_out
.bad:	moveq #-1,d0
	bra rt_dos_out

	export dir_open,(s)b		; list a directory ("" is the current one)
dir_open:
	bsr dir_close
	bsr rt_dos_in
	move.l 4(sp),a0
	bsr rt_cstr
	moveq #-2,d2
	jsr -84(a6)
	move.l d0,rt_dirlock(a4)
	beq rt_dos_out
	move.l d0,d1
	lea rt_fib(a4),a0
	move.l a0,d2
	jsr -102(a6)
	bra rt_dosbool

	export dir_next,()s		; the next name, "" at the end
dir_next:
	move.l 4(sp),a0
	clr.b (a0)
	move.l rt_drivep(a4),d0
	beq.s .dir
	move.l d0,a1
	moveq #0,d0
	move.b (a1)+,d0
	beq dir_close
	move.b d0,(a0)+
	subq.w #1,d0
.d:	move.b (a1)+,(a0)+
	dbra d0,.d
	move.l a1,rt_drivep(a4)
	rts
.dir:
	move.l rt_dirlock(a4),d4
	beq.s .no
	bsr rt_dos_in
	move.l d4,d1
	lea rt_fib(a4),a0
	move.l a0,d2
	jsr -108(a6)			; ExNext
	bsr rt_dos_out
	tst.l d0
	beq dir_close
	move.l 4(sp),a0
	lea rt_fib+8(a4),a1
	move.l a0,a2
	addq.l #1,a0
	moveq #-1,d0
.l:	addq.b #1,d0
	move.b (a1)+,(a0)+
	bne.s .l
	move.b d0,(a2)
.no:	rts
	export dir_is_dir,()b		; is the name from dir_next a directory?
dir_is_dir:
	moveq #0,d0
	tst.l rt_fib+4(a4)
	ble.s .no
	moveq #1,d0
.no:	rts
	export dir_close,()v
dir_close:
	clr.l rt_drivep(a4)
	move.l rt_dirlock(a4),d4
	beq.s .no
	clr.l rt_dirlock(a4)
	bsr rt_dos_in
	move.l d4,d1
	jsr -90(a6)
	bra rt_dos_out
.no:	rts

; The device list of AmigaDOS: next, type (0 device, 2 volume), task, ..., startup at 28,
; name at 40; all pointers are BPTRs. A disk drive is a device whose startup points to
; a FileSysStartupMsg (unit, device name ...), or one that has a volume in it.
	export dir_drives,()v		; list the drives: dir_next returns DF0:, DH0:, RAM: ...
dir_drives:
	bsr dir_close
	move.l 4.w,a6
	jsr -132(a6)			; Forbid
	lea rt_drives(a4),a3
	move.l a3,rt_drivep(a4)
	move.l rt_dos(a4),a0
	move.l 34(a0),a0		; the root node
	move.l 24(a0),d0		; its info
	lsl.l #2,d0
	move.l d0,a0
	move.l 4(a0),d4
	lsl.l #2,d4
	move.l d4,d3
.dev:	tst.l d3
	beq.s .end
	move.l d3,a0
	tst.l 4(a0)
	bne.s .skip
	move.l 40(a0),d0
	lsl.l #2,d0
	move.l d0,a1
	cmp.l #$0352414d,(a1)		; RAM
	beq.s .take
	move.l 28(a0),d0
	cmp.l #64,d0			; a small number is not a pointer
	bcs.s .vol
	lsl.l #2,d0
	move.l d0,a2
	tst.b (a2)			; a unit number, or the length of a text?
	beq.s .take
.vol:	move.l 8(a0),d1
	beq.s .skip
	move.l d4,d0
.v:	tst.l d0
	beq.s .skip
	move.l d0,a2
	moveq #2,d2
	cmp.l 4(a2),d2
	bne.s .vn
	cmp.l 8(a2),d1
	beq.s .take
.vn:	move.l (a2),d0
	lsl.l #2,d0
	bra.s .v
.take:	moveq #0,d0
	move.b (a1)+,d0
	beq.s .skip
	cmp.w #30,d0
	bhi.s .skip
	lea rt_drives+224(a4),a2
	cmp.l a2,a3
	bcc.s .end
	addq.b #1,d0
	move.b d0,(a3)+
	subq.w #2,d0
.c:	move.b (a1)+,(a3)+
	dbra d0,.c
	move.b #':',(a3)+
.skip:	move.l d3,a0
	move.l (a0),d3
	lsl.l #2,d3
	bra.s .dev
.end:	clr.b (a3)
	moveq #1,d0
	move.l d0,rt_fib+4(a4)		; dir_is_dir: yes
	jmp -138(a6)			; Permit

	export dir_path,(s)s		; the whole path of a directory, from the disk's name on
dir_path:
	move.l 8(sp),a0
	clr.b (a0)
	bsr rt_dos_in
	move.l 4(sp),a0
	bsr rt_cstr
	moveq #-2,d2
	jsr -84(a6)			; Lock
	lea rt_cbuf2+255(a4),a3		; the path grows to the front
	move.l d0,d4
	beq rt_dos_out
; the path of the directory with the lock d4, which is given back, to the string at 8(sp)
rt_lockpath:
	lea rt_cbuf2+255(a4),a3
.up:	move.l d4,d1
	lea rt_fib(a4),a0
	move.l a0,d2
	jsr -102(a6)			; Examine
	move.l d4,d1
	jsr -210(a6)			; ParentDir
	move.l d0,d5
	move.l d4,d1
	jsr -90(a6)			; UnLock
	moveq #'/',d0
	tst.l d5
	bne.s .sep
	moveq #':',d0
.sep:	move.b d0,-(a3)
	lea rt_fib+8(a4),a0
	move.l a0,a1
.e:	tst.b (a0)+
	bne.s .e
	subq.l #1,a0
.c:	cmp.l a0,a1
	beq.s .cd
	move.b -(a0),-(a3)
	bra.s .c
.cd:	lea rt_cbuf2+128(a4),a0
	cmp.l a0,a3
	bcs.s .long
	move.l d5,d4
	bne.s .up
	move.l 8(sp),a0
	lea rt_cbuf2+255(a4),a1
	move.l a1,d0
	sub.l a3,d0
	move.b d0,(a0)+
	subq.w #1,d0
.w:	move.b (a3)+,(a0)+
	dbra d0,.w
	bra rt_dos_out
.long:	move.l d5,d1
	beq rt_dos_out
	jsr -90(a6)
	bra rt_dos_out

	var rt_runseg,4
	var rt_runon,1
	var rt_rundbg,1
	export program_stack,(l)v	; the next run_program: this memory is the program's stack
program_stack:
	move.l 4(sp),rt_give(a4)
	rts

	var rt_nextarg,132
	export program_args,(s)v	; the next run_program: args() of the program
program_args:
	move.l 4(sp),a0
	lea rt_nextarg(a4),a1
	moveq #0,d0
	move.b (a0)+,d0
	move.b d0,(a1)+
	bra.s .in
.l:	move.b (a0)+,(a1)+
.in:	dbra d0,.l
	move.b #10,(a1)
	rts

	export run_program,(s)l		; run an L68KN program and come back: its exit code, -1: not loaded
run_program:
	clr.b rt_rundbg(a4)
rt_run:	bsr rt_dos_in
	move.l 4(sp),a0
	bsr rt_cstr
	jsr -150(a6)			; LoadSeg
	bsr rt_dos_out
	move.l d0,rt_runseg(a4)
	beq rt_runbad
	bsr rt_runoff
	move.l rt_runseg(a4),d0
	lsl.l #2,d0
	move.l d0,a3
	movem.l a4/a5,-(sp)
	move.l #'L68C',d6
	move.l #'HILD',d7
	moveq #0,d3
	moveq #0,d4
	move.l rt_give(a4),d5
	beq.s .ownst
	move.l #'STCK',d4
.ownst:	clr.l rt_give(a4)
	tst.b rt_rundbg(a4)
	beq.s .nodbg
	move.l #'DBUG',d3
	lea rt_dbgblk(a4),a0
	move.l a0,d2
	lea rt_stopped,a1
	move.l a1,(a0)			; DB_ENTRY
	move.l a4,DB_A4(a0)
	move.l sp,DB_SP(a0)
	move.l a3,DB_SEG(a0)
	moveq #1,d0
	move.l d0,DB_MODE(a0)
.nodbg:	lea rt_nextarg(a4),a0
	moveq #1,d0
	add.b (a0),d0
	clr.b (a0)+
	move.b #10,-1(a0,d0.w)
	jsr 4(a3)
rt_ran:	movem.l (sp)+,a4/a5
	move.l d0,d5
	bsr.s rt_runback
	bsr rt_dos_in
	move.l rt_runseg(a4),d1
	jsr -156(a6)			; UnLoadSeg
	bsr rt_dos_out
	move.l d5,d0
	rts
rt_runbad:
	moveq #-1,d0
	rts
; another program gets the machine
rt_runoff:
	bsr rt_sndoff
	move.b rt_on(a4),rt_runon(a4)
	bsr rt_display_off
	moveq #-6,d0			; no frame interrupt for this program
	bra.s rt_vbiset
; and this one has it again; keeps d5
rt_runback:
	moveq #0,d0
	bsr.s rt_vbiset
	tst.b rt_runon(a4)
	bne rt_display_on
	rts
; add the server for the frame interrupt (d0 = 0) or take it away (-6)
rt_vbiset:
	move.l 4.w,a6
	lea rt_vbi(a4),a1
	lea -168(a6),a0
	add.w d0,a0
	moveq #5,d0
	jmp (a0)

	export shell,(s)b		; a command for the Shell; our display is away until it has ended
shell:
	move.b rt_on(a4),-(sp)
	tst.l rt_sysscr(a4)
	bne.s .sys
	bsr rt_display_off
.sys:	move.l rt_dos(a4),a6
	lea rt_nil(pc),a0
	move.l a0,d1
	move.l #1005,d2
	jsr -30(a6)			; Open
	move.l d0,d5
	move.l 6(sp),a0
	bsr rt_cstr
	moveq #0,d2
	move.l d5,d3
	jsr -222(a6)			; Execute
	move.l d0,d4
	move.l d5,d1
	beq.s .none
	jsr -36(a6)
.none:	tst.b (sp)+
	beq.s .off
	tst.l rt_sysscr(a4)
	bne.s .off
	bsr rt_display_on
.off:	tst.l d4
	sne d0
	neg.b d0
	and.l #1,d0
	rts
rt_nil:	dc.b "NIL:",0
rt_tdname: dc.b "trackdisk.device",0
	even

	var rt_flport,36
	var rt_flio,56
	export floppy,(llpll)l		; drive, command of trackdisk.device, address (chip memory), length, place: < 0 an error, else io_Actual
floppy:
	movem.l 4(sp),d3-d7		; place, length, address, command, drive
	bsr rt_dos_in			; the driver of Kickstart 1.x needs the blitter
	move.l 4.w,a6
	moveq #-1,d0
	jsr -330(a6)			; AllocSignal
	lea rt_flport(a4),a0
	move.b #4,8(a0)
	clr.b 14(a0)
	move.b d0,15(a0)
	move.l rt_task(a4),16(a0)
	lea 20(a0),a1
	move.l a1,8(a1)
	addq.l #4,a1
	clr.l (a1)
	move.l a1,-4(a1)
	lea rt_flio(a4),a1
	move.b #5,8(a1)
	move.l a0,14(a1)
	move.w #56,18(a1)
	move.l d7,d0
	moveq #0,d1
	lea rt_tdname(pc),a0
	jsr -444(a6)			; OpenDevice
	moveq #-1,d2
	tst.l d0
	bne.s .no
	lea rt_flio(a4),a1
	move.w d6,28(a1)
	clr.b 30(a1)
	clr.l 32(a1)
	move.l d4,36(a1)
	move.l d5,40(a1)
	move.l d3,44(a1)
	jsr -456(a6)			; DoIO
	move.b rt_flio+31(a4),d0
	beq.s .ok
	ext.w d0
	ext.l d0
	bmi.s .bad
	neg.l d0
.bad:	move.l d0,d2
	bra.s .close
.ok:	move.l rt_flio+32(a4),d2
.close:	lea rt_flio(a4),a1
	jsr -450(a6)			; CloseDevice
.no:	moveq #0,d0
	move.b rt_flport+15(a4),d0
	jsr -336(a6)			; FreeSignal
	move.l d2,d0
	bra rt_dos_out

	export file_open,(sb)l		; name, true: write a new file; 0: it failed
file_open:
	bsr rt_dos_in
	move.l 8(sp),a0
	bsr rt_cstr
	move.l #1005,d2
	tst.b 7(sp)
	beq.s .r
	addq.l #1,d2
.r:	jsr -30(a6)
	bra rt_dos_out
	export file_append,(s)l		; open to write on at the end; 0: it failed
file_append:
	bsr rt_dos_in
	move.l 4(sp),a0
	bsr rt_cstr
	move.l d1,d4
	move.l #1005,d2
	jsr -30(a6)
	move.l d0,d5
	beq.s .new
	move.l d0,d1
	moveq #0,d2
	moveq #1,d3
	jsr -66(a6)			; Seek to the end
	move.l d5,d0
	bra rt_dos_out
.new:	move.l d4,d1
	move.l #1006,d2
	jsr -30(a6)
	bra rt_dos_out
	export file_seek,(ll)b		; file, position from the start
file_seek:
	bsr rt_dos_in
	move.l 4(sp),d2
	moveq #-1,d3
	move.l 8(sp),d1
	beq rt_nofile
	jsr -66(a6)
	addq.l #1,d0			; -1 is an error
	beq rt_dos_out
	moveq #1,d0
	bra rt_dos_out
	export file_pos,(l)l
file_pos:
	bsr rt_dos_in
	moveq #0,d2
	moveq #0,d3
	move.l 4(sp),d1
	beq rt_nofile
	jsr -66(a6)
	bra rt_dos_out
	export file_getc,(l)l		; the next byte, -1 at the end
file_getc:
	bsr rt_dos_in
	lea rt_cbuf(a4),a0
	move.l a0,d2
	moveq #1,d3
	move.l 4(sp),d1
	beq.s .none
	jsr -42(a6)
	moveq #0,d1
	move.b rt_cbuf(a4),d1
	subq.l #1,d0
	beq.s .ok
.none:	moveq #-1,d1
.ok:	move.l d1,d0
	bra rt_dos_out
	export file_exists,(s)b		; a file or directory
file_exists:
	bsr rt_dos_in
	move.l 4(sp),a0
	bsr rt_cstr
	moveq #-2,d2
	jsr -84(a6)			; Lock
	move.l d0,d1
	beq rt_dos_out
	jsr -90(a6)			; UnLock
	moveq #1,d0
	bra rt_dos_out
; a file that could not be opened: AmigaDOS would crash
rt_nofile:
	moveq #0,d0
	bra rt_dos_out
	export file_close,(l)v
file_close:
	bsr rt_dos_in
	move.l 4(sp),d1
	beq rt_dos_out
	jsr -36(a6)
	bra rt_dos_out
	export file_read,(lpl)l		; file, where, at most: bytes read
file_read:
	bsr rt_dos_in
	movem.l 4(sp),d3/a0/a1		; length, where, file
	move.l a0,d2
	move.l a1,d1
	beq rt_nofile
	jsr -42(a6)
	bra rt_dos_out
	export file_write,(lpl)b
file_write:
	bsr rt_dos_in
	movem.l 4(sp),d3/a0/a1
	move.l a0,d2
	move.l a1,d1
	beq rt_nofile
	jsr -48(a6)
	cmp.l 4(sp),d0
	seq d0
	neg.b d0
	and.l #1,d0
	bra rt_dos_out
