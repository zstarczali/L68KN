; L68KN runtime: the display (OCS and AGA), the copper, the blitter, sprites.
;
; The operating system keeps running: the display is taken with LoadView(NULL)
; and a copper list of our own, the blitter with OwnBlitter.
;
; After system_screen(true) the picture is a screen of Intuition instead: the bitplanes are
; ours (or the screen's own, on AROS), a window without a border over all of it gets the keys and the mouse, and the
; blitter is ours only from the first drawing until the program looks for a key, waits or
; uses files (rt_waitblit, rt_release). Copper list and sprites are made but not shown.

	var rt_w,4			; screen size in pixels
	var rt_h,4
	var rt_depth,4			; bitplanes
	var rt_rowb,4			; bytes in a row of a bitplane
	var rt_psize,4			; bytes in a bitplane
	var rt_cols,4
	var rt_rows,4
	var rt_planes,4			; the memory of the visible and the second buffer
	var rt_planes2,4
	var rt_draw,4			; the buffer drawn into
	var rt_show,4			; the buffer shown
	var rt_cop,4			; the copper list
	var rt_copbpl,4			; its bitplane pointers
	var rt_copspr,4			; its sprite pointers
	var rt_copcol,4			; its colours
	var rt_copuser,4		; where the program's part starts
	var rt_copend,4			; and where it ends
	var rt_copline,4
	var rt_oldview,4
	var rt_buf,4			; the start of the buffer drawn into, rt_draw is the layer in it
	var rt_lay,4			; 0 or where the back layer begins
	var rt_nplanes,4		; the planes of all layers
	var rt_vw,4			; what is seen: 320 or 640
	var rt_vh,4			; at most 256
	var rt_mode,1			; 0: as big as seen, 1: scrolls with 16-bit fetches, 2: with 32-bit ones
	var rt_dual,1			; two layers
	var rt_sx,8			; the place seen in both layers
	var rt_sy,8
	var rt_copcon1,4		; the copper's BPLCON1
	var rt_bobtab,4			; 2 * MAXBOB records: memory.l, its size.l, place.l, modulo.w, BLTSIZE.w
	var rt_bobn,4			; how many are drawn in both buffers, words
	var rt_bobon,1			; draw_image saves the background first
	var rt_bobbad,1			; no memory for it
	var rt_sprw,4			; bytes in a fetch of a sprite: 2, 4 or 8
	var rt_sprmem,4			; 9 * 520 * rt_sprw bytes: 8 sprites and an empty one
	var rt_spratt,8			; not 0: sprites n and n + 1 are one with 15 colours
	var rt_sprh,16			; the height of each sprite
	var rt_pal,1024			; the palette, $00RRGGBB
	var rt_im,48			; draw_image's rectangle
	var rt_ell,72			; ellipses and triangles
	var rt_mir,4			; the mirrored pictures
	var rt_on,1			; the display is ours
	var rt_palset,1
	var rt_sys,1			; the next screen is one of Intuition's
	var rt_lazy,1			; such a screen is open and the blitter is not ours now
	var rt_sysscr,4			; it, or 0
	var rt_syswin,4
	var rt_intui,4
	var rt_bitmap,40
	var rt_new,48			; NewScreen, NewWindow
	var rt_idlefr,4

MAXBOB	equ 128
COPSIZE	equ 16384

rt_need_screen:
	tst.l rt_planes(a4)
	bne.s .ok
	movem.l d0/d6/d7/a0,-(sp)
	move.l #320,-(sp)
	move.l #256,-(sp)
	pea 5.w
	bsr screen
	lea 12(sp),sp
	tst.b d0
	beq.s .none
	movem.l (sp)+,d0/d6/d7/a0
.ok:	rts
.none:	lea rt_nomem(pc),a0		; drawing into nothing would destroy the system
	bsr rt_conout
	pea 103				; what AmigaDOS calls "no free store"
	bsr exit
rt_nomem:	dc.b 32,"Not enough chip memory for this.",10
	even

	export screen,(lll)b		; width, height, bitplanes: false if this Amiga cannot show it
screen:
	move.l 12(sp),d0
	move.l 8(sp),d1
	move.l 4(sp),d2
	cmp.l #320,d0
	beq.s .lores
	cmp.l #640,d0
	bne .bad
	moveq #4,d3
	bra.s .dep
.lores:	moveq #6,d3
.dep:	tst.b rt_aga(a4)
	beq.s .ocs
	moveq #8,d3
.ocs:	tst.l d2
	ble .bad
	cmp.l d3,d2
	bgt .bad
	cmp.l #100,d1
	blt .bad
	cmp.l #256,d1
	bgt .bad
	moveq #0,d3
	bra.s rt_open
.bad:	moveq #0,d0
	rts

; open a screen: d0 = width, d1 = height, d2 = planes of all layers, d3 = 0, 1: it scrolls, 2: two layers
rt_open:
	movem.l d0-d3,-(sp)
	; new memory first, the old one is freed when it is no longer shown
	add.l #63,d0
	lsr.l #6,d0
	lsl.l #3,d0			; whole 64-bit fetches
	move.l d0,d6
	mulu d1,d0
	move.l d0,d7
	moveq #16,d0
.sum:	add.l d7,d0
	subq.l #1,d2
	bne.s .sum
	moveq #2,d1			; MEMF_CHIP
	bsr rt_alloc
	move.l d0,a3
	tst.l d0
	beq.s .fail
	move.l #COPSIZE,d0
	moveq #2,d1
	bsr rt_alloc
	move.l d0,a2
	tst.l d0
	beq.s .fail1
	tst.l rt_sprmem(a4)
	bne.s .mem
	moveq #2,d0
	bsr rt_sprmake
	tst.l rt_sprmem(a4)
	bne.s .mem
	move.l a2,d0
	bsr rt_free
.fail1:	move.l a3,d0
	bsr rt_free
.fail:	lea 16(sp),sp
	moveq #0,d0
	rts
.mem:	movem.l (sp)+,d2-d5
	move.l a3,d0
	move.l rt_planes(a4),-(sp)
	move.l rt_planes2(a4),-(sp)
	move.l rt_cop(a4),-(sp)
	move.l d0,rt_planes(a4)
	clr.l rt_planes2(a4)
	addq.l #8,d0
	move.l d0,rt_buf(a4)
	move.l d0,rt_draw(a4)
	move.l d0,rt_show(a4)
	clr.l rt_lay(a4)
	clr.l rt_sx(a4)
	clr.l rt_sx+4(a4)
	clr.l rt_sy(a4)
	clr.l rt_sy+4(a4)
	clr.l rt_bobn(a4)
	move.l d2,rt_w(a4)
	move.l d3,rt_h(a4)
	move.l d4,rt_nplanes(a4)
	clr.b rt_dual(a4)
	cmp.w #2,d5
	bne.s .one
	st rt_dual(a4)
	lsr.l #1,d4
	moveq #1,d5
.one:	move.l d4,rt_depth(a4)
	tst.b rt_aga(a4)
	beq.s .narrow
	tst.w d5
	beq.s .narrow
	cmp.l #6,rt_nplanes(a4)
	ble.s .narrow
	moveq #2,d5			; 7 or 8 planes need the wide fetches
.narrow:	move.b d5,rt_mode(a4)
	beq.s .seen
	move.l #320,d2
	cmp.l #256,d3
	ble.s .seen
	move.l #256,d3
.seen:	move.l d2,rt_vw(a4)
	move.l d3,rt_vh(a4)
	move.l d7,rt_psize(a4)
	move.l d6,rt_rowb(a4)
	lsr.l #3,d2
	move.l d2,rt_cols(a4)
	lsr.l #3,d3
	move.l d3,rt_rows(a4)
	clr.l rt_col(a4)
	clr.l rt_row(a4)
	move.l a2,-(sp)
	tst.b rt_palset(a4)
	bne.s .pal
	bsr rt_defpal
.pal:	move.l (sp)+,rt_cop(a4)
	bsr rt_buildcop
	tst.b rt_on(a4)
	bne.s .on
	bsr rt_display_on
	bra.s .shown
.on:	tst.l rt_sysscr(a4)
	bne.s .again
	tst.b rt_sys(a4)
	beq.s .own
.again:	bsr rt_display_off
	bsr rt_display_on
	bra.s .shown
.own:	move.l rt_cop(a4),$dff080
	bsr vsync
	bsr vsync
.shown:
	move.l (sp)+,d0
	bsr rt_free
	move.l (sp)+,d0
	bsr rt_free
	move.l (sp)+,d0
	bsr rt_free
	moveq #1,d0
	tst.b rt_on(a4)
	bne.s .ok
	bsr screen_close		; Intuition has no screen for us
	moveq #0,d0
.ok:	rts

	export system_screen,(b)v	; true: screen() opens a screen of the system, among the others
system_screen:
	move.b 7(sp),rt_sys(a4)
	rts

	export screen_back,()v		; put a system screen behind the others
screen_back:
	move.l rt_sysscr(a4),d0
	beq.s .no
	bsr rt_release
	move.l rt_sysscr(a4),a0
	move.l rt_intui(a4),a6
	jmp -246(a6)			; ScreenToBack
.no:	rts

; a system screen: let the others have the blitter; keeps every register
rt_release:
	tst.l rt_sysscr(a4)
	beq.s .no
	tst.b rt_lazy(a4)
	bne.s .no
	st rt_lazy(a4)
	movem.l d0/d1/a0/a1/a6,-(sp)
	move.l rt_gfx(a4),a6
	jsr -228(a6)			; WaitBlit
	jsr -462(a6)			; DisownBlitter
	movem.l (sp)+,d0/d1/a0/a1/a6
.no:	rts

; the program has nothing to do: at the second time in a frame wait for the next one
rt_idle:
	tst.l rt_sysscr(a4)
	beq.s .no
	bsr.s rt_release
	move.l rt_frames(a4),d0
	cmp.l rt_idlefr(a4),d0
	bne.s .new
	move.l rt_gfx(a4),a6
	jsr -270(a6)			; WaitTOF
	move.l rt_frames(a4),d0
.new:	move.l d0,rt_idlefr(a4)
.no:	rts

; open the screen and the window: rt_sysscr is 0 if it does not work
rt_sysopen:
	bsr rt_ownbuf
	move.l 4.w,a6
	lea rt_intname(pc),a1
	moveq #0,d0
	jsr -552(a6)			; OpenLibrary
	move.l d0,rt_intui(a4)
	beq .no
	lea rt_bitmap(a4),a0
	move.w rt_rowb+2(a4),(a0)+
	move.w rt_h+2(a4),(a0)+
	clr.b (a0)+
	move.b rt_depth+3(a4),(a0)+
	clr.w (a0)+
	move.l rt_buf(a4),d1
	move.w rt_depth+2(a4),d2
	subq.w #1,d2
.pl:	move.l d1,(a0)+
	add.l rt_psize(a4),d1
	dbra d2,.pl
	bsr .clear
	move.w rt_w+2(a4),4(a0)		; NewScreen
	move.w rt_h+2(a4),6(a0)
	move.w rt_depth+2(a4),8(a0)
	move.b #1,11(a0)
	cmp.l #640,rt_w(a4)
	bne.s .lo
	move.w #$8000,12(a0)		; HIRES
.lo:	move.w #$014f,14(a0)		; CUSTOMSCREEN, CUSTOMBITMAP, SCREENQUIET
	lea rt_bitmap(a4),a1
	move.l a1,28(a0)
	move.l rt_intui(a4),a6
	jsr -198(a6)			; OpenScreen
	tst.l d0
	beq .lib
	move.l d0,rt_sysscr(a4)
	st rt_lazy(a4)
	; are our bitplanes on it? AROS has its own ones for each screen: draw into them
	move.l d0,a0
	move.l 88(a0),a0		; the BitMap of its RastPort
	move.l 8(a0),d1
	cmp.l rt_buf(a4),d1
	beq.s .ours
	move.w (a0),d2
	cmp.w rt_rowb+2(a4),d2
	bne .scr
	move.l rt_psize(a4),d3
	cmp.w #1,rt_depth+2(a4)
	beq.s .use
	move.l 12(a0),d3		; they have to be at equal distances
	sub.l d1,d3
	move.w rt_depth+2(a4),d2
	subq.w #2,d2
	lea 8(a0),a1
.dist:	move.l (a1)+,d4
	add.l d3,d4
	cmp.l (a1),d4
	bne .scr
	dbra d2,.dist
.use:	move.l d3,rt_psize(a4)
	move.l d1,rt_buf(a4)
	move.l d1,rt_draw(a4)
	move.l d1,rt_show(a4)
.ours:	bsr .clear
	move.w rt_w+2(a4),4(a0)		; NewWindow
	move.w rt_h+2(a4),6(a0)
	move.b #1,9(a0)
	move.l #$408,10(a0)		; RAWKEY, MOUSEBUTTONS
	move.l #$31940,14(a0)		; BACKDROP, BORDERLESS, ACTIVATE, RMBTRAP, NOCAREREFRESH, SIMPLE_REFRESH
	move.l rt_sysscr(a4),30(a0)
	move.w #15,46(a0)		; CUSTOMSCREEN
	jsr -204(a6)			; OpenWindow
	move.l d0,rt_syswin(a4)
	beq.s .scr
	moveq #0,d7
.col:	move.w d7,d0
	lsl.w #2,d0
	lea rt_pal(a4),a0
	move.l 0(a0,d0.w),d1
	move.w d7,d0
	bsr rt_syscol
	addq.w #1,d7
	moveq #1,d0
	move.w rt_depth+2(a4),d1
	lsl.w d1,d0
	cmp.w d0,d7
	bne.s .col
	rts
.scr:	move.l rt_sysscr(a4),a0
	clr.l rt_sysscr(a4)
	clr.b rt_lazy(a4)
	jsr -66(a6)			; CloseScreen
.lib:	move.l rt_intui(a4),a1
	move.l 4.w,a6
	jsr -414(a6)
.no:	rts
.clear:	lea rt_new(a4),a0
	moveq #11,d0
.c:	clr.l (a0)+
	dbra d0,.c
	lea rt_new(a4),a0
	rts

rt_sysclose:
	move.l rt_intui(a4),a6
	move.l rt_syswin(a4),a0
	clr.l rt_syswin(a4)
	jsr -72(a6)			; CloseWindow
	move.l rt_sysscr(a4),a0
	clr.l rt_sysscr(a4)
	clr.b rt_lazy(a4)
	jsr -66(a6)			; CloseScreen
	move.l a6,a1
	move.l 4.w,a6
	jsr -414(a6)			; CloseLibrary
; draw into our own memory (again)
rt_ownbuf:
	move.l rt_rowb(a4),d0
	mulu rt_h+2(a4),d0
	move.l d0,rt_psize(a4)
	move.l rt_planes(a4),d0
	addq.l #8,d0
	move.l d0,rt_buf(a4)
	move.l d0,rt_draw(a4)
	move.l d0,rt_show(a4)
	rts

; colour d0 of the system screen is d1 = $00RRGGBB
rt_syscol:
	cmp.w #32,d0
	bcc.s .no
	and.l #31,d0
	move.w d1,d3
	lsr.w #4,d3
	and.l #15,d3
	move.l d1,d2
	lsr.l #8,d2
	lsr.l #4,d2
	and.l #15,d2
	swap d1
	lsr.w #4,d1
	and.l #15,d1
	move.l rt_sysscr(a4),a0
	lea 44(a0),a0			; its ViewPort
	move.l rt_gfx(a4),a6
	jmp -288(a6)			; SetRGB4
.no:	rts

	export screen_close,()v		; give the memory of the screen back
screen_close:
	tst.l rt_planes(a4)
	beq.s .no
	bsr rt_display_off
	clr.b rt_ptron(a4)
	lea rt_planes(a4),a2
	bsr.s .free
	lea rt_planes2(a4),a2
	bsr.s .free
	lea rt_cop(a4),a2
	bsr.s .free
	lea rt_sprmem(a4),a2
	bsr.s .free
	lea rt_sprh(a4),a0
	moveq #3,d0
.h:	clr.l (a0)+
	dbra d0,.h
	clr.l rt_spratt(a4)
	clr.l rt_spratt+4(a4)
	move.l rt_bobtab(a4),d0
	beq.s .no
	move.l d0,a2
	move.w #2*MAXBOB-1,d3
.b:	bsr.s .free
	clr.l 4(a2)
	lea 16(a2),a2
	dbra d3,.b
.no:	rts
.free:	move.l (a2),d0
	clr.l (a2)
	bra rt_free

	export big_screen,(lll)b	; width 320-960, height 100-1000, bitplanes: more than is seen
big_screen:
	move.l 12(sp),d0
	move.l 8(sp),d1
	move.l 4(sp),d2
	ble.s .no
	moveq #6,d3
	tst.b rt_aga(a4)
	beq.s .ocs
	moveq #8,d3
.ocs:	cmp.l d3,d2
	bgt.s .no
	moveq #1,d3
	bsr.s rt_bigok
	bne rt_open
.no:	moveq #0,d0
	rts
; are d0 x d1 a size for a big screen?
rt_bigok:
	cmp.l #320,d0
	blt.s .no
	cmp.l #960,d0
	bgt.s .no
	cmp.l #100,d1
	blt.s .no
	cmp.l #1000,d1
	bgt.s .no
	moveq #1,d4
	rts
.no:	moveq #0,d4
	rts

	export dual_screen,(ll)b	; two layers of 3 planes each, both this big
dual_screen:
	move.l 8(sp),d0
	move.l 4(sp),d1
	moveq #6,d2
	moveq #2,d3
	bsr.s rt_bigok
	bne rt_open
	moveq #0,d0
	rts

	export layer,(l)v		; draw into and scroll layer 1 (in front) or 2
layer:	bsr rt_need_screen
	moveq #0,d0
	tst.b rt_dual(a4)
	beq.s .set
	cmp.l #2,4(sp)
	bne.s .set
	move.l rt_psize(a4),d0
	add.l d0,d0
	add.l rt_psize(a4),d0
.set:	move.l d0,rt_lay(a4)
	add.l rt_buf(a4),d0
	move.l d0,rt_draw(a4)
	rts

	export scroll_to,(ll)v		; the point of the layer seen in the left top corner
scroll_to:
	bsr rt_need_screen
	move.l 8(sp),d0
	move.l rt_w(a4),d1
	sub.l #320,d1
	bsr.s .range
	move.l d0,d2
	move.l 4(sp),d0
	move.l rt_h(a4),d1
	sub.l #256,d1
	bsr.s .range
	tst.b rt_mode(a4)
	beq.s .no
	lea rt_sx(a4),a0
	tst.l rt_lay(a4)
	beq.s .f
	addq.l #4,a0
.f:	move.l d2,(a0)
	move.l d0,8(a0)
	tst.l rt_planes2(a4)
	beq rt_setbpl			; with two screens flip does it
.no:	rts
.range:	cmp.l d1,d0
	ble.s .r1
	move.l d1,d0
.r1:	tst.l d0
	bpl.s .r2
	moveq #0,d0
.r2:	rts

	export screen_width,()l
screen_width:
	move.l rt_w(a4),d0
	rts
	export screen_height,()l
screen_height:
	move.l rt_h(a4),d0
	rts

rt_defpal:
	st rt_palset(a4)
	lea rt_pal(a4),a0
	lea rt_pal32(pc),a1
	moveq #31,d0
.a:	moveq #0,d1			; 12-bit -> 24-bit
	move.w (a1)+,d1
	bsr.s rt_rgb24
	move.l d1,(a0)+
	dbra d0,.a
	moveq #32,d0
.b:	move.w d0,d1			; the rest: RRRGGGBB
	lsr.w #5,d1
	mulu #36,d1
	swap d1
	move.w d0,d2
	lsr.w #2,d2
	and.w #7,d2
	mulu #36,d2
	lsl.w #8,d2
	move.w d2,d1
	move.w d0,d2
	and.w #3,d2
	mulu #85,d2
	or.w d2,d1
	move.l d1,(a0)+
	addq.w #1,d0
	cmp.w #256,d0
	bne.s .b
	rts
; d1 = $0RGB -> $00RRGGBB
rt_rgb24:
	move.l d1,d2
	and.w #15,d2
	mulu #17,d2
	move.w d1,d3
	lsr.w #4,d3
	and.w #15,d3
	mulu #17,d3
	lsl.w #8,d3
	or.w d3,d2
	lsr.w #8,d1
	mulu #17,d1
	swap d1
	move.w d2,d1
	rts
; names for the first 16 colours
	const BLACK,0
	const WHITE,1
	const RED,2
	const GREEN,3
	const BLUE,4
	const YELLOW,5
	const CYAN,6
	const MAGENTA,7
	const GREY,8
	const DARK_RED,9
	const DARK_GREEN,10
	const DARK_BLUE,11
	const ORANGE,12
	const PINK,13
	const BROWN,14
	const LIGHT_GREY,15
rt_pal32:
	dc.w $000,$fff,$e22,$2c2,$24e,$fe2,$2dd,$d2d,$888,$811,$171,$117,$f80,$fa9,$840,$bbb
	dc.w $111,$222,$333,$444,$555,$666,$777,$999,$aaa,$ccc,$ddd,$8cf,$48c,$7f7,$fc8,$f4a

; $00RRGGBB in d0 -> d1 = the high nibbles, d2 = the low nibbles ($0RGB); keeps the rest
rt_split:
	move.l d0,d1
	lsr.l #8,d1
	lsr.l #4,d1
	and.w #$0f00,d1			; R high
	move.w d0,d2
	lsr.w #8,d2
	and.w #$00f0,d2
	or.w d2,d1
	move.w d0,d2
	lsr.w #4,d2
	and.w #$000f,d2
	or.w d2,d1
	movem.l d1/d3,-(sp)
	move.l d0,d2
	lsr.l #8,d2
	move.l d0,d3
	swap d3
	lsl.w #8,d3
	and.w #$0f00,d3
	and.w #$000f,d2
	lsl.w #4,d2
	or.w d3,d2
	move.w d0,d3
	and.w #$000f,d3
	or.w d3,d2
	movem.l (sp)+,d1/d3
	rts

; build the copper list in rt_cop for the current screen
rt_buildcop:
	move.l rt_cop(a4),a0
	move.w #$01fc,(a0)+		; FMODE: 64-bit bitplane fetches on AGA
	bsr rt_fmode
	move.w d0,(a0)+
	move.l #$008e2c81,(a0)+		; DIWSTRT
	move.w #$0090,(a0)+		; DIWSTOP
	move.l rt_h(a4),d0
	cmp.w #256,d0
	ble.s .all
	move.w #256,d0
.all:	add.w #$2c,d0
	lsl.w #8,d0
	move.b #$c1,d0
	move.w d0,(a0)+
	move.l #$00920030,d0		; one word more on the left to scroll with
	move.l #$009400d0,d1
	move.b rt_mode(a4),d2
	subq.b #1,d2
	beq.s .ddf
	move.w #$0028,d0		; or two
	move.w #$00c8,d1
	subq.b #1,d2
	beq.s .ddf
	move.w #$0038,d0
	tst.b rt_aga(a4)
	beq.s .ddfocs
	; 64-bit fetches: the last one starts at DDFSTOP
	move.l #$009400b8,d1
	cmp.l #640,rt_vw(a4)
	bne.s .ddf
	move.w #$00c8,d1
	bra.s .ddf
.ddfocs:
	move.l #$009400d0,d1
	cmp.l #640,rt_vw(a4)
	bne.s .ddf
	move.w #$003c,d0
	move.w #$00d4,d1
.ddf:	move.l d0,(a0)+
	move.l d1,(a0)+
	move.w #$0100,(a0)+		; BPLCON0
	move.l rt_nplanes(a4),d0
	move.w #$0210,d1
	cmp.w #8,d0
	beq.s .d8
	lsl.w #8,d0
	lsl.w #4,d0
	or.w #$0200,d0
	move.w d0,d1
.d8:	cmp.l #640,rt_vw(a4)
	bne.s .lo
	or.w #$8000,d1
.lo:	tst.b rt_dual(a4)
	beq.s .sgl
	or.w #$0400,d1
.sgl:	move.w d1,(a0)+
	move.l #$01020000,(a0)+
	lea -2(a0),a1
	move.l a1,rt_copcon1(a4)
	move.l #$01040024,(a0)+		; sprites in front
	tst.b rt_aga(a4)
	beq.s .ehb
	or.w #$0200,-2(a0)		; AGA has 64 real colours
.ehb:
	move.l #$01060c00,(a0)+
	move.l #$010c0011,(a0)+		; the sprites use colours 16-31
	moveq #0,d0			; the modulo: what is not fetched of a row
	move.b rt_mode(a4),d1
	beq.s .nomod
	move.l rt_rowb(a4),d0
	sub.w #42,d0
	subq.b #1,d1
	beq.s .nomod
	subq.w #2,d0
.nomod:	move.w #$0108,(a0)+
	move.w d0,(a0)+
	move.w #$010a,(a0)+
	move.w d0,(a0)+
	move.l a0,rt_copspr(a4)
	move.w #$0120,d0
	moveq #15,d1
.sp:	move.w d0,(a0)+
	clr.w (a0)+
	addq.w #2,d0
	dbra d1,.sp
	move.l a0,rt_copbpl(a4)
	move.w #$00e0,d0
	move.l rt_nplanes(a4),d1
	add.w d1,d1
	subq.w #1,d1
.bp:	move.w d0,(a0)+
	clr.w (a0)+
	addq.w #2,d0
	dbra d1,.bp
	move.l a0,rt_copcol(a4)
	tst.b rt_aga(a4)
	bne.s .agac
	bsr.s .bank
	bra.s .cdone
.agac:	move.w #$0c00,d3
.ab:	move.w #$0106,(a0)+
	move.w d3,(a0)+
	bsr.s .bank
	or.w #$0200,d3
	move.w #$0106,(a0)+
	move.w d3,(a0)+
	bsr.s .bank
	and.w #$fdff,d3
	add.w #$2000,d3
	cmp.w #$0c00,d3
	bne.s .ab
	move.l #$01060c00,(a0)+
.cdone:	move.l a0,rt_copuser(a4)
	move.l a0,rt_copend(a4)
	clr.l rt_copline(a4)
	moveq #-2,d0
	move.l d0,(a0)			; $fffffffe
	; the pointers
	bsr rt_setbpl
	moveq #7,d7
.spp:	move.w d7,d0
	bsr rt_sprptr
	dbra d7,.spp
	moveq #0,d7
.col:	move.l d7,d0
	bsr rt_colcop
	addq.w #1,d7
	cmp.w #256,d7
	bne.s .col
	rts
.bank:	move.w #$0180,d0
	moveq #31,d1
.bl:	move.w d0,(a0)+
	clr.w (a0)+
	addq.w #2,d0
	dbra d1,.bl
	rts

; FMODE for this Amiga, screen and width of sprites -> d0
rt_fmode:
	moveq #0,d0
	tst.b rt_aga(a4)
	beq.s .ok
	moveq #3,d0			; 64-bit bitplane fetches
	move.b rt_mode(a4),d1
	beq.s .spr
	moveq #0,d0
	subq.b #1,d1
	beq.s .spr
	moveq #1,d0
.spr:	cmp.l #4,rt_sprw(a4)
	blt.s .ok
	beq.s .w32
	addq.w #8,d0
.w32:	addq.w #4,d0
.ok:	rts

; write the shown buffer's address and the place that is seen into the copper list
rt_setbpl:
	move.l rt_copbpl(a4),a0
	move.l rt_show(a4),d0
	move.l rt_nplanes(a4),d1
	subq.w #1,d1
	tst.b rt_mode(a4)
	bne.s .big
.l:	bsr.s .ptr
	add.l rt_psize(a4),d0
	dbra d1,.l
	rts
.ptr:	swap d0
	move.w d0,2(a0)
	swap d0
	move.w d0,6(a0)
	addq.l #8,a0
	rts
.big:	lea rt_sx(a4),a1
	move.l d0,d5
	bsr.s .place
	move.w d3,d4			; the delay of the odd planes
	tst.b rt_dual(a4)
	bne.s .two
	lsl.w #4,d3
	or.w d3,d4			; and of the even ones
	move.l rt_copcon1(a4),a1
	move.w d4,(a1)
	bra.s .l
.two:	exg d0,d5
	add.l rt_psize(a4),d0
	add.l rt_psize(a4),d0
	add.l rt_psize(a4),d0
	addq.l #4,a1
	bsr.s .place
	lsl.w #4,d3
	or.w d3,d4
	move.l rt_copcon1(a4),a1
	move.w d4,(a1)
	exg d0,d5
	moveq #2,d1
.t:	bsr.s .ptr
	add.l rt_psize(a4),d0
	exg d0,d5
	bsr.s .ptr
	add.l rt_psize(a4),d0
	exg d0,d5
	dbra d1,.t
	rts
; d0 = the first plane, a1 = the place: d0 = the first word fetched, d3 = the delay
.place:	move.l (a1),d2
	move.w d2,d3
	neg.w d3
	cmp.b #2,rt_mode(a4)
	beq.s .wide
	and.w #15,d3
	add.w #15,d2
	lsr.w #4,d2
	add.w d2,d2
	subq.w #2,d2
	bra.s .add
.wide:	and.w #31,d3
	bclr #4,d3
	beq.s .w1
	or.w #$0400,d3
.w1:	add.w #31,d2
	lsr.w #5,d2
	add.w d2,d2
	add.w d2,d2
	subq.w #4,d2
.add:	ext.l d2
	add.l d2,d0
	move.l 8(a1),d2
	mulu rt_rowb+2(a4),d2
	add.l d2,d0
	rts

; point the hardware at sprite d0 (the empty one if its height is 0)
rt_sprptr:
	move.l rt_copspr(a4),a0
	move.w d0,d1
	lsl.w #3,d1
	add.w d1,a0
	lea rt_sprh(a4),a1
	add.w d0,a1
	add.w d0,a1
	tst.w (a1)
	bne.s .on
	moveq #8,d0
.on:	bsr.s rt_spradr
	move.w d0,6(a0)
	swap d0
	move.w d0,2(a0)
	rts
; the memory of sprite d0 -> d0
rt_spradr:
	mulu #520,d0
	mulu rt_sprw+2(a4),d0
	add.l rt_sprmem(a4),d0
	rts

; memory for sprites that are d0 bytes wide; d0 = 0: there is none
rt_sprmake:
	move.l d0,-(sp)
	mulu #9*520,d0
	moveq #2,d1
	bsr rt_alloc
	move.l (sp)+,d1
	tst.l d0
	beq.s .no
	move.l d0,rt_sprmem(a4)
	move.l d1,rt_sprw(a4)
.no:	rts

; copy colour d0 of the palette into the copper list
rt_colcop:
	move.l d0,d4
	lea rt_pal(a4),a0
	add.w d0,d0
	add.w d0,d0
	move.l 0(a0,d0.w),d0
	bsr rt_split
	move.l rt_copcol(a4),a0
	tst.b rt_aga(a4)
	bne.s .aga
	cmp.w #32,d4
	bcc.s .no
	add.w d4,d4
	add.w d4,d4
	move.w d1,2(a0,d4.w)
.no:	rts
.aga:	move.w d4,d3
	lsr.w #5,d3
	mulu #264,d3			; a bank: 2 * (1 + 32) instructions
	add.w d3,a0
	and.w #31,d4
	add.w d4,d4
	add.w d4,d4
	move.w d1,6(a0,d4.w)
	add.w #132,a0
	move.w d2,6(a0,d4.w)
	rts

	export color,(ll)v		; number, $RRGGBB
color:	move.l 8(sp),d0
	move.l 4(sp),d1
	cmp.l #256,d0
	bcc.s .no
	movem.l d0/d1,-(sp)
	tst.b rt_palset(a4)
	bne.s .p
	bsr rt_defpal
.p:	movem.l (sp)+,d0/d1
	lea rt_pal(a4),a0
	move.w d0,d2
	add.w d2,d2
	add.w d2,d2
	move.l d1,0(a0,d2.w)
	tst.l rt_sysscr(a4)
	bne rt_syscol
	tst.l rt_cop(a4)
	bne rt_colcop
.no:	rts

	export get_color,(l)l
get_color:
	moveq #0,d0
	move.b 7(sp),d0
	add.w d0,d0
	add.w d0,d0
	lea rt_pal(a4),a0
	move.l 0(a0,d0.w),d0
	rts

	export rgb,(lll)l		; red, green, blue: 0-255
rgb:	moveq #0,d0
	move.b 15(sp),d0
	swap d0
	move.b 11(sp),d0
	lsl.w #8,d0
	move.b 7(sp),d0
	rts

; ---- the program's part of the copper list ----

	export copper_clear,()v
copper_clear:
	bsr rt_need_screen
	move.l rt_copuser(a4),a0
	moveq #-2,d0
	move.l d0,(a0)
	move.l a0,rt_copend(a4)
	clr.l rt_copline(a4)
	rts

	export copper_color,(lll)v	; from this line down colour n is $RRGGBB; lines in rising order
copper_color:
	bsr rt_need_screen
	move.l 12(sp),d5
	move.l 8(sp),d6
	move.l 4(sp),d0
	bsr rt_split
	move.l rt_copend(a4),a0
	move.l rt_cop(a4),d3
	add.l #COPSIZE-64,d3
	cmp.l d3,a0
	bcc .no
	lea (a0),a1
	add.w #$2c,d5
	moveq #-2,d7
	cmp.w #256,d5
	bcs.s .top
	cmp.l #256,rt_copline(a4)
	bcc.s .top
	move.l #$ffdffffe,(a1)+		; the end of line 255
.top:	ext.l d5
	move.l d5,rt_copline(a4)
	lsl.w #8,d5
	move.b #$07,d5
	move.w d5,(a1)+
	move.w #$fffe,(a1)+
	move.w d6,d3
	and.w #31,d3
	add.w d3,d3
	add.w #$180,d3
	tst.b rt_aga(a4)
	bne.s .aga
	move.w d3,(a1)+
	move.w d1,(a1)+
	bra.s .end
.aga:	move.w d6,d4
	and.w #$e0,d4
	lsl.w #8,d4
	or.w #$0c00,d4
	move.w #$0106,(a1)+
	move.w d4,(a1)+
	move.w d3,(a1)+
	move.w d1,(a1)+
	or.w #$0200,d4
	move.w #$0106,(a1)+
	move.w d4,(a1)+
	move.w d3,(a1)+
	move.w d2,(a1)+
	move.l #$01060c00,(a1)+
.end:	move.l d7,(a1)
	move.l a1,rt_copend(a4)
.no:	rts

; ---- taking and giving back the display ----

rt_display_on:
	tst.b rt_on(a4)
	bne.s .no
	tst.b rt_sys(a4)
	beq.s .own
	tst.b rt_mode(a4)
	bne.s .own			; no scrolling there
	bsr rt_sysopen
	tst.l rt_sysscr(a4)
	beq.s .no
	bsr rt_input_on
	st rt_on(a4)
	rts
.own:	bsr rt_input_on
	move.l rt_gfx(a4),a6
	move.l 34(a6),rt_oldview(a4)	; gb_ActiView
	sub.l a1,a1
	jsr -222(a6)			; LoadView
	jsr -270(a6)			; WaitTOF
	jsr -270(a6)
	jsr -456(a6)			; OwnBlitter
	jsr -228(a6)			; WaitBlit
	lea $dff000,a0
	move.l rt_cop(a4),$80(a0)
	move.w d0,$88(a0)
	move.w #$83e0,$96(a0)		; bitplanes, copper, blitter, sprites
	st rt_on(a4)
.no:	rts

rt_display_off:
	tst.b rt_on(a4)
	beq .no
	clr.b rt_on(a4)
	bsr rt_release
	bsr rt_input_off
	tst.l rt_sysscr(a4)
	bne rt_sysclose
	move.l rt_gfx(a4),a6
	jsr -228(a6)
	jsr -462(a6)			; DisownBlitter
	move.w #0,$dff1fc
	move.w #0,$dff102
	move.w #$0c00,$dff106
	move.w #$0011,$dff10c
	move.l rt_oldview(a4),a1
	jsr -222(a6)
	move.l 38(a6),$dff080		; gb_copinit
	move.w d0,$dff088
	jsr -270(a6)
	jsr -270(a6)
	move.l 4.w,a6
	lea rt_intname(pc),a1
	moveq #0,d0
	jsr -552(a6)
	tst.l d0
	beq.s .no
	move.l d0,-(sp)
	move.l d0,a6
	jsr -390(a6)			; RethinkDisplay
	move.l (sp)+,a1
	move.l 4.w,a6
	jsr -414(a6)
.no:	rts
rt_intname:	dc.b "intuition.library",0
	even

rt_closescreen:
	bra rt_display_off		; exit frees the memory

	export double_buffer,()b	; draw into a hidden buffer from now on
double_buffer:
	bsr rt_need_screen
	tst.l rt_sysscr(a4)
	bne .bad
	tst.l rt_planes2(a4)
	bne.s .ok
	moveq #16,d0
	move.l rt_nplanes(a4),d1
.sum:	add.l rt_psize(a4),d0
	subq.l #1,d1
	bne.s .sum
	moveq #2,d1
	bsr rt_alloc
	move.l d0,rt_planes2(a4)
	beq.s .bad
	addq.l #8,d0
	move.l d0,rt_buf(a4)
	add.l rt_lay(a4),d0
	move.l d0,rt_draw(a4)
.ok:	moveq #1,d0
	rts
.bad:	moveq #0,d0
	rts

	export flip,()v			; show what was drawn, at the next frame
flip:	bsr rt_need_screen
	bsr rt_waitblit
	move.l rt_buf(a4),d0
	move.l rt_show(a4),d1
	move.l d1,rt_buf(a4)
	add.l rt_lay(a4),d1
	move.l d1,rt_draw(a4)
	move.l d0,rt_show(a4)
	bsr rt_setbpl
	bra vsync

	export copy_screen,()v		; the picture that is seen -> the hidden screen
copy_screen:
	bsr rt_need_screen
	move.l rt_show(a4),d0
	move.l rt_buf(a4),d1
	cmp.l d0,d1
	beq.s .no
	lea $dff000,a6
	bsr rt_waitblit
	moveq #-1,d2
	move.l d2,$44(a6)
	move.l #$09f00000,$40(a6)
	move.l #0,$64(a6)
	move.w rt_h+2(a4),d2
	lsl.w #6,d2
	move.w rt_rowb+2(a4),d3
	lsr.w #1,d3
	or.w d3,d2
	move.w rt_nplanes+2(a4),d3
	subq.w #1,d3
.l:	bsr rt_waitblit
	move.l d0,$50(a6)
	move.l d1,$54(a6)
	move.w d2,$58(a6)
	add.l rt_psize(a4),d0
	add.l rt_psize(a4),d1
	dbra d3,.l
	; the objects drawn in it are there too, their backgrounds are not
	bsr rt_boblist
	clr.w (a0)
.no:	rts

; ---- drawing ----

rt_waitblit:
	tst.b rt_lazy(a4)
	bne.s .own
	btst #6,$dff002
	btst #6,$dff002
	beq.s .no
	move.w #$8400,$dff096		; we only wait: all of the memory's time for the blitter
.l:	btst #6,$dff002
	bne.s .l
	move.w #$0400,$dff096
.no:	rts
.own:	clr.b rt_lazy(a4)
	movem.l d0/d1/a0/a1/a6,-(sp)
	move.l rt_gfx(a4),a6
	jsr -456(a6)			; OwnBlitter
	jsr -228(a6)			; WaitBlit
	movem.l (sp)+,d0/d1/a0/a1/a6
	rts

	export cls,(l)v			; fill the screen, the text starts at the top
cls:	bsr rt_need_screen
	move.l 4(sp),d4
	clr.l rt_col(a4)
	clr.l rt_row(a4)
	tst.b rt_dual(a4)
	bne.s .keep
	bsr rt_boblist
	clr.w (a0)			; the objects are wiped
.keep:	moveq #0,d0
	moveq #0,d1
	move.l rt_w(a4),d2
	move.l rt_h(a4),d3
	bra rt_fill

	export hline,(llll)v		; x, y, length, colour
hline:	bsr rt_need_screen
	move.l 16(sp),d0
	move.l 12(sp),d1
	move.l 8(sp),d2
	moveq #1,d3
	move.l 4(sp),d4
	bra.s rt_fillc
	export vline,(llll)v
vline:	bsr rt_need_screen
	move.l 16(sp),d0
	move.l 12(sp),d1
	moveq #1,d2
	move.l 8(sp),d3
	move.l 4(sp),d4
	bra.s rt_fillc
	export fill_rect,(lllll)v	; x, y, width, height, colour
fill_rect:
	bsr rt_need_screen
	move.l 20(sp),d0
	move.l 16(sp),d1
	move.l 12(sp),d2
	move.l 8(sp),d3
	move.l 4(sp),d4
; clip the rectangle d0, d1, d2 x d3 to the screen and fill it with colour d4
rt_fillc:
	tst.l d0
	bpl.s .a
	add.l d0,d2
	moveq #0,d0
.a:	tst.l d1
	bpl.s .b
	add.l d1,d3
	moveq #0,d1
.b:	move.l rt_w(a4),d5
	sub.l d0,d5
	cmp.l d5,d2
	ble.s .c
	move.l d5,d2
.c:	move.l rt_h(a4),d5
	sub.l d1,d5
	cmp.l d5,d3
	ble.s .d
	move.l d5,d3
.d:	tst.l d2
	ble rt_fillx
	tst.l d3
	ble rt_fillx
	cmp.w #1,d3
	beq rt_hrow
rt_fill:
	move.l d0,d5
	add.l d2,d5
	subq.l #1,d5			; the last pixel
	move.w d0,d6
	and.w #15,d6
	moveq #-1,d7
	lsr.w d6,d7			; first word mask
	swap d7
	move.w d5,d6
	and.w #15,d6
	eor.w #15,d6
	moveq #-1,d2
	lsl.w d6,d2
	move.w d2,d7			; d7 = both masks
	lsr.w #4,d0
	lsr.w #4,d5
	sub.w d0,d5
	addq.w #1,d5			; words
	move.l rt_rowb(a4),d6
	mulu d6,d1
	add.w d0,d0
	ext.l d0
	add.l d0,d1
	add.l rt_draw(a4),d1
	sub.w d5,d6
	sub.w d5,d6			; modulo
	lsl.w #6,d3
	or.w d5,d3			; BLTSIZE: a height of 1024 is 0 and never needed
	lea $dff000,a6
	move.l rt_depth(a4),d5
	subq.w #1,d5
	bsr rt_waitblit
	move.w d6,$64(a6)		; BLTAMOD
	move.w d6,$66(a6)		; BLTDMOD
	move.w d6,$60(a6)		; BLTCMOD
	move.w #0,$42(a6)
	move.l d7,$44(a6)		; the masks
	move.w #$030a,d6		; C and not A; C or A
	addq.l #1,d7
	bne.s .pl
	move.w #$0100,d6		; whole words: the screen need not be read
.pl:	bsr rt_waitblit
	move.w #$ffff,$74(a6)		; BLTADAT
	move.w d6,d2
	lsr.w #1,d4
	bcc.s .z
	or.w #$00f0,d2
.z:	move.w d2,$40(a6)
	move.l d1,$48(a6)		; BLTCPT
	move.l d1,$54(a6)		; BLTDPT
	move.w d3,$58(a6)
	add.l rt_psize(a4),d1
	dbra d5,.pl
rt_fillx:
	rts
; one row, d2 pixels from d0, d1 on: the processor is much faster than a blit for each
; bitplane; keeps a0-a3
rt_hrow:
	movem.l a0/a1,-(sp)
	bsr rt_waitblit
	mulu rt_rowb+2(a4),d1
	move.l rt_draw(a4),a0
	add.l d1,a0
	move.w d0,d1
	add.w d2,d1
	subq.w #1,d1			; the last pixel
	move.w d0,d2
	and.w #15,d2
	moveq #-1,d6
	lsr.w d2,d6			; first word mask
	move.w d1,d2
	and.w #15,d2
	eor.w #15,d2
	moveq #-1,d7
	lsl.w d2,d7			; last word mask
	lsr.w #4,d0
	lsr.w #4,d1
	sub.w d0,d1			; words - 1
	add.w d0,d0
	add.w d0,a0
	move.l rt_psize(a4),a6
	move.w rt_depth+2(a4),d3
	subq.w #1,d3
	tst.w d1
	bne.s .more
	and.w d7,d6
	move.w d6,d7
	not.w d7
.pl1:	lsr.w #1,d4
	bcc.s .c1
	or.w d6,(a0)
	add.l a6,a0
	dbra d3,.pl1
	bra.s .done
.c1:	and.w d7,(a0)
	add.l a6,a0
	dbra d3,.pl1
	bra.s .done
.more:	subq.w #1,d1
	bne.s .wide
	swap d6				; two words: both masks at once
	move.w d7,d6
	move.l d6,d7
	not.l d7
.pl2:	lsr.w #1,d4
	bcc.s .c2
	or.l d6,(a0)
	add.l a6,a0
	dbra d3,.pl2
	bra.s .done
.c2:	and.l d7,(a0)
	add.l a6,a0
	dbra d3,.pl2
	bra.s .done
.wide:	move.w d1,d5			; whole words between them
	lsr.w #1,d5
.pl:	move.l a0,a1
	add.l a6,a0
	lsr.w #1,d4
	bcc.s .clr
	or.w d6,(a1)+
	moveq #-1,d0
	btst #0,d1
	beq.s .e
	move.w d0,(a1)+
.e:	move.w d5,d2
	bra.s .in
.l:	move.l d0,(a1)+
.in:	dbra d2,.l
	or.w d7,(a1)
	dbra d3,.pl
	bra.s .done
.clr:	not.w d6
	and.w d6,(a1)+
	not.w d6
	moveq #0,d0
	btst #0,d1
	beq.s .e2
	move.w d0,(a1)+
.e2:	move.w d5,d2
	bra.s .in2
.l2:	move.l d0,(a1)+
.in2:	dbra d2,.l2
	move.w d7,d0
	not.w d0
	and.w d0,(a1)
	dbra d3,.pl
.done:	movem.l (sp)+,a0/a1
	rts

	export rect,(lllll)v		; x, y, width, height, colour
rect:	bsr rt_need_screen
	move.l 20(sp),a0
	move.l 16(sp),a1
	move.l 12(sp),a2
	move.l 8(sp),a3
	move.l 4(sp),a6
	move.l a1,d1
	bsr.s .hor			; top
	move.l a1,d1
	add.l a3,d1
	subq.l #1,d1
	bsr.s .hor			; bottom
	move.l a0,d0
	bsr.s .ver			; left
	move.l a0,d0
	add.l a2,d0
	subq.l #1,d0
.ver:	move.l a1,d1
	moveq #1,d2
	move.l a3,d3
	bra.s .go
.hor:	move.l a0,d0
	move.l a2,d2
	moveq #1,d3
.go:	move.l a6,d4
	move.l a6,-(sp)
	bsr rt_fillc
	move.l (sp)+,a6
	rts

	export plot,(lll)v		; x, y, colour
plot:	bsr rt_need_screen
	move.l 12(sp),d0
	move.l 8(sp),d1
	move.l 4(sp),d2
; changes d0-d2, d6, d7, a0, a1
rt_plot:
	cmp.l rt_w(a4),d0
	bcc.s .no
	cmp.l rt_h(a4),d1
	bcc.s .no
	mulu rt_rowb+2(a4),d1
	move.l rt_draw(a4),a0
	add.l d1,a0
	move.w d0,d1
	lsr.w #3,d1
	add.w d1,a0
	not.w d0			; the bit number, modulo 8
	move.l rt_psize(a4),d7
	move.w rt_depth+2(a4),d6
	subq.w #1,d6
	bsr rt_waitblit
.l:	lsr.w #1,d2
	bcs.s .set
	bclr d0,(a0)
	add.l d7,a0
	dbra d6,.l
	rts
.set:	bset d0,(a0)
	add.l d7,a0
	dbra d6,.l
.no:	rts

	export plot_list,(ppll)v	; words with x, words with y, how many, colour
plot_list:
	bsr rt_need_screen
	bsr rt_waitblit
	move.l 16(sp),a2
	move.l 12(sp),a3
	move.l 8(sp),d5
	ble.s .no
	move.w rt_rowb+2(a4),d4
	move.l rt_psize(a4),d7
	move.l rt_draw(a4),a6
.l:	moveq #0,d1
	move.w (a2)+,d0
	move.w (a3)+,d1
	cmp.w rt_w+2(a4),d0
	bcc.s .next
	cmp.w rt_h+2(a4),d1
	bcc.s .next
	mulu d4,d1
	lea 0(a6,d1.l),a0
	move.w d0,d1
	lsr.w #3,d1
	add.w d1,a0
	not.w d0			; the bit number, modulo 8
	move.w rt_depth+2(a4),d6
	subq.w #1,d6
	move.w 6(sp),d2
	beq.s .c
.p:	lsr.w #1,d2
	bcs.s .set
	bclr d0,(a0)
	add.l d7,a0
	dbra d6,.p
	bra.s .next
.c:	bclr d0,(a0)			; colour 0
	add.l d7,a0
	dbra d6,.c
	bra.s .next
.set:	bset d0,(a0)
	add.l d7,a0
	dbra d6,.p
.next:	subq.l #1,d5
	bne.s .l
.no:	rts

	export point,(ll)l		; the colour of a pixel, 0 outside the screen
point:	bsr rt_need_screen
	move.l 8(sp),d0
	move.l 4(sp),d1
	moveq #0,d3
	cmp.l rt_w(a4),d0
	bcc.s .no
	cmp.l rt_h(a4),d1
	bcc.s .no
	bsr rt_waitblit
	mulu rt_rowb+2(a4),d1
	move.l rt_draw(a4),a0
	add.l d1,a0
	move.w d0,d1
	lsr.w #3,d1
	add.w d1,a0
	not.w d0
	moveq #0,d2
.l:	btst d0,(a0)
	beq.s .z
	bset d2,d3
.z:	add.l rt_psize(a4),a0
	addq.w #1,d2
	cmp.w rt_depth+2(a4),d2
	bne.s .l
.no:	move.l d3,d0
	rts

	export line,(lllll)v		; x0, y0, x1, y1, colour
line:	bsr rt_need_screen
	move.l 20(sp),d0
	move.l 16(sp),d1
	move.l 12(sp),d2
	move.l 8(sp),d3
	move.l 4(sp),d4
	move.l rt_w(a4),d5
	move.l rt_h(a4),d6
	cmp.l d5,d0
	bcc rt_linesoft
	cmp.l d5,d2
	bcc rt_linesoft
	cmp.l d6,d1
	bcc rt_linesoft
	cmp.l d6,d3
	bcc rt_linesoft
	; the blitter's line mode
	move.l rt_rowb(a4),d7
	move.w d1,d6
	mulu d7,d6
	move.w d0,d5
	lsr.w #3,d5
	and.w #$fffe,d5
	ext.l d5
	add.l d5,d6
	add.l rt_draw(a4),d6
	move.l d6,a1			; the first word
	moveq #0,d5			; the octant and direction bits
	sub.w d0,d2			; dx
	bpl.s .xp
	neg.w d2
	moveq #1,d5
.xp:	sub.w d1,d3			; dy
	bpl.s .yp
	neg.w d3
	or.w #2,d5
.yp:	cmp.w d3,d2
	bcc.s .xmaj
	exg d2,d3
	or.w #4,d5
.xmaj:	; d2 = the longer, d3 = the shorter side
	lea rt_octant,a0
	move.b 0(a0,d5.w),d5
	and.w #15,d0
	ror.w #4,d0
	or.w #$0bca,d0
	add.w d3,d3			; 2 * short
	move.w d3,d1
	sub.w d2,d1			; 2 * short - long
	bpl.s .ns
	or.w #$40,d5
.ns:	add.w d1,d1			; 4 * short - 2 * long
	add.w d3,d3			; 4 * short
	move.w d3,d6
	move.w d2,a0
	add.w d2,d2
	add.w d2,d2
	sub.w d2,d6			; 4 * (short - long)
	move.w a0,d2
	addq.w #1,d2
	lsl.w #6,d2
	addq.w #2,d2			; BLTSIZE
	lea $dff000,a6
	bsr rt_waitblit
	move.w d3,$62(a6)		; BLTBMOD
	move.w d6,$64(a6)		; BLTAMOD
	move.w d7,$60(a6)
	move.w d7,$66(a6)
	moveq #-1,d6
	move.l d6,$44(a6)
	move.l rt_depth(a4),d6
	subq.w #1,d6
.pl:	bsr rt_waitblit
	move.w #$8000,$74(a6)
	moveq #0,d3
	lsr.w #1,d4
	bcc.s .z
	moveq #-1,d3
.z:	move.w d3,$72(a6)		; BLTBDAT: all ones or all zeros
	move.w d0,$40(a6)		; the last line has changed these
	move.w d5,$42(a6)
	move.w d1,$52(a6)		; BLTAPT, low word
	move.l a1,$48(a6)
	move.l a1,$54(a6)
	move.w d2,$58(a6)
	add.l rt_psize(a4),a1
	dbra d6,.pl
	rts
; bit 0: left, bit 1: up, bit 2: steep -> BLTCON1
rt_octant:
	dc.b $11,$15,$19,$1d,$01,$09,$05,$0d
	even
; Bresenham with clipped pixels, for lines that leave the screen
rt_linesoft:
	move.l d4,a3			; colour
	move.l d2,d4
	sub.l d0,d4
	move.l d3,d5
	sub.l d1,d5
	move.l d2,a1
	move.l d3,a2
	moveq #1,d2
	tst.l d4
	bpl.s .sx
	neg.l d4
	moveq #-1,d2
.sx:	moveq #1,d3
	tst.l d5
	bpl.s .sy
	neg.l d5
	moveq #-1,d3
.sy:	neg.l d5			; d4 = |dx|, d5 = -|dy|
	move.l d4,d6
	add.l d5,d6			; error
.sl:	movem.l d0-d2/d6/d7/a0/a1,-(sp)
	move.l a3,d2
	bsr rt_plot
	movem.l (sp)+,d0-d2/d6/d7/a0/a1
	cmp.l a1,d0
	bne.s .go
	cmp.l a2,d1
	beq.s .sdone
.go:	move.l d6,d7
	add.l d7,d7
	cmp.l d5,d7
	blt.s .nx
	add.l d5,d6
	add.l d2,d0
.nx:	cmp.l d4,d7
	bgt.s .sl
	add.l d4,d6
	add.l d3,d1
	bra.s .sl
.sdone:	rts

	export circle,(llll)v		; x, y, radius, colour
circle:	bsr rt_need_screen
	move.l 16(sp),a2
	move.l 12(sp),a3
	move.l 8(sp),d3			; x
	bmi.s .done
	move.l 4(sp),a6
	moveq #0,d4			; y
	moveq #1,d5
	sub.l d3,d5			; error
.l:	bsr.s .pts
	exg d3,d4
	bsr.s .pts
	exg d3,d4
	addq.l #1,d4
	tst.l d5
	bpl.s .in
	add.l d4,d5
	add.l d4,d5
	addq.l #1,d5
	bra.s .nx
.in:	subq.l #1,d3
	move.l d4,d0
	sub.l d3,d0
	add.l d0,d0
	addq.l #1,d0
	add.l d0,d5
.nx:	cmp.l d4,d3
	bge.s .l
.done:	rts
.pts:	bsr.s .two
	neg.l d4
	bsr.s .two
	neg.l d4
	rts
.two:	move.l a2,d0
	add.l d3,d0
	bsr.s .one
	move.l a2,d0
	sub.l d3,d0
.one:	move.l a3,d1
	add.l d4,d1
	move.l a6,d2
	bra rt_plot

	export fill_circle,(llll)v
fill_circle:
	bsr rt_need_screen
	move.l 16(sp),a2
	move.l 12(sp),a3
	move.l 8(sp),d5			; the half width at this distance
	bmi.s .done
	move.l d5,d6
	mulu d6,d6			; r * r
	add.l d5,d6			; a rounder circle: r * (r + 1)
	moveq #0,d7			; the distance from the centre
.l:	move.w d5,d0
	mulu d0,d0
	move.w d7,d1
	mulu d1,d1
	add.l d1,d0
	cmp.l d6,d0
	ble.s .ok
	subq.l #1,d5
	bpl.s .l
	rts
.ok:	move.l a3,d1
	add.l d7,d1
	bsr.s .row
	tst.l d7
	beq.s .mid
	move.l a3,d1
	sub.l d7,d1
	bsr.s .row
.mid:	addq.l #1,d7
	cmp.l 8(sp),d7
	ble.s .l
.done:	rts
.row:	move.l a2,d0
	sub.l d5,d0
	move.l d5,d2
	add.l d2,d2
	addq.l #1,d2
	moveq #1,d3
	move.l 8(sp),d4
	movem.l d5-d7,-(sp)
	bsr rt_fillc
	movem.l (sp)+,d5-d7
	rts

	export ellipse,(lllll)v		; x, y, radius across, radius down, colour
ellipse:
	bsr rt_need_screen
	moveq #0,d0
	bra.s rt_ellipse
	export fill_ellipse,(lllll)v
fill_ellipse:
	bsr rt_need_screen
	moveq #1,d0
EX	equ 0
EY	equ 4
ERX	equ 8
ERY	equ 12
ECOL	equ 16
EFILL	equ 20
EW	equ 24				; the half width of this row
EFROM	equ 28				; the outline starts here
EDY	equ 32				; the distance from the middle
ENEXT	equ 36
rt_ellipse:
	lea rt_ell(a4),a2
	move.l d0,EFILL(a2)
	move.l 20(sp),EX(a2)
	move.l 16(sp),EY(a2)
	move.l 4(sp),ECOL(a2)
	move.l 12(sp),d0
	move.l 8(sp),d1
	cmp.l #1000,d0
	bhi .no
	cmp.l #1000,d1
	bhi .no
	move.l d0,ERX(a2)
	move.l d1,ERY(a2)
	moveq #0,d7
	move.l d7,EDY(a2)
	bsr .width
	move.l d0,EW(a2)
.l:	move.l EDY(a2),d7
	moveq #-1,d0
	cmp.l ERY(a2),d7
	beq.s .last
	addq.l #1,d7
	bsr .width
.last:	move.l d0,ENEXT(a2)
	addq.l #1,d0
	cmp.l EW(a2),d0
	ble.s .a
	move.l EW(a2),d0
.a:	tst.l EFILL(a2)
	beq.s .b
	moveq #0,d0
.b:	move.l d0,EFROM(a2)
	move.l EY(a2),d1
	add.l EDY(a2),d1
	bsr.s .row
	move.l EY(a2),d1
	move.l EDY(a2),d0
	beq.s .mid
	sub.l d0,d1
	bsr.s .row
.mid:	move.l ENEXT(a2),EW(a2)
	addq.l #1,EDY(a2)
	move.l EDY(a2),d0
	cmp.l ERY(a2),d0
	ble.s .l
.no:	rts
; one row at y = d1
.row:	tst.l EFROM(a2)
	bne.s .two
	move.l EW(a2),d2
	move.l EX(a2),d0
	sub.l d2,d0
	add.l d2,d2
	addq.l #1,d2
	bra.s .go
.two:	move.l d1,-(sp)
	move.l EX(a2),d0
	add.l EFROM(a2),d0
	bsr.s .part
	move.l (sp)+,d1
	move.l EX(a2),d0
	sub.l EW(a2),d0
.part:	move.l EW(a2),d2
	sub.l EFROM(a2),d2
	addq.l #1,d2
.go:	moveq #1,d3
	move.l ECOL(a2),d4
	bra rt_fillc
; d0 = the half width at distance d7: rx * sqrt(ry * (ry + 1) - d7 * d7) / ry
.width:	move.l ERY(a2),d1
	beq.s .flat
	move.l d1,d0
	mulu d0,d0
	add.l d1,d0
	move.w d7,d2
	mulu d2,d2
	sub.l d2,d0
	lsl.l #8,d0
	bsr rt_sqrt
	mulu ERX+2(a2),d0
	lsr.l #4,d0
	divu ERY+2(a2),d0
	and.l #$ffff,d0
	cmp.l ERX(a2),d0
	ble.s .ok
.flat:	move.l ERX(a2),d0
.ok:	rts

	export triangle,(lllllll)v	; x0, y0, x1, y1, x2, y2, colour
triangle:
	movem.l 4(sp),d0-d6		; colour y2 x2 y1 x1 y0 x0
	move.l d2,-(sp)
	move.l d1,-(sp)
	move.l d6,-(sp)
	move.l d5,-(sp)
	move.l d0,-(sp)
	move.l d4,-(sp)
	move.l d3,-(sp)
	move.l d2,-(sp)
	move.l d1,-(sp)
	move.l d0,-(sp)
	move.l d6,-(sp)
	move.l d5,-(sp)
	move.l d4,-(sp)
	move.l d3,-(sp)
	move.l d0,-(sp)
	bsr line
	lea 20(sp),sp
	bsr line
	lea 20(sp),sp
	bsr line
	lea 20(sp),sp
	rts

	export fill_triangle,(lllllll)v
fill_triangle:
	bsr rt_need_screen
	movem.l 4(sp),d0-d6
	lea rt_ell(a4),a2
	move.l d0,(a2)
	cmp.l d3,d5			; the corners from top to bottom
	ble.s .a
	exg d3,d5
	exg d4,d6
.a:	cmp.l d1,d5
	ble.s .b
	exg d1,d5
	exg d2,d6
.b:	cmp.l d1,d3
	ble.s .c
	exg d1,d3
	exg d2,d4
.c:	move.l d5,4(a2)			; the row
	movem.l d1-d6,40(a2)		; yc xc yb xb ya xa
	move.l d6,d0
	bsr .start
	move.l d0,16(a2)		; the long side: x and its step
	move.l d0,24(a2)		; the side from the top to the middle
	move.l d4,d0
	bsr .start
	move.l d0,32(a2)		; and from there to the bottom
	move.l 44(a2),d0
	sub.l 60(a2),d0
	move.l 40(a2),d1
	sub.l 56(a2),d1
	bsr .step
	move.l d0,20(a2)
	move.l 52(a2),d0
	sub.l 60(a2),d0
	move.l 48(a2),d1
	sub.l 56(a2),d1
	bsr.s .step
	move.l d0,28(a2)
	move.l 44(a2),d0
	sub.l 52(a2),d0
	move.l 40(a2),d1
	sub.l 48(a2),d1
	bsr.s .step
	move.l d0,36(a2)
.l:	lea 24(a2),a3
	move.l 4(a2),d1
	cmp.l 48(a2),d1
	blt.s .up
	addq.l #8,a3
.up:	move.w 16(a2),d0
	move.w (a3),d2
	ext.l d0
	ext.l d2
	cmp.l d0,d2
	bge.s .ord
	exg d0,d2
.ord:	sub.l d0,d2
	addq.l #1,d2
	moveq #1,d3
	move.l (a2),d4
	bsr rt_fillc
	move.l 20(a2),d0
	add.l d0,16(a2)
	move.l 4(a3),d0
	add.l d0,(a3)
	addq.l #1,4(a2)
	move.l 4(a2),d0
	cmp.l 40(a2),d0
	ble.s .l
	rts
.start:	swap d0
	move.w #$8000,d0
	rts
.step:	swap d0
	clr.w d0
	bra rt_div			; 0 for a height of 0

; ---- text ----

	export at,(ll)v			; row, column
at:	move.l 8(sp),rt_row(a4)
	move.l 4(sp),rt_col(a4)
	rts
	export ink,(l)v
ink:	move.l 4(sp),rt_ink(a4)
	rts
	export paper,(l)v		; TRANSPARENT: only the letters are drawn
	const TRANSPARENT,-1
paper:	move.l 4(sp),rt_paper(a4)
	rts
	export text_columns,()l
text_columns:
	move.l rt_cols(a4),d0
	rts
	export text_rows,()l
text_rows:
	move.l rt_rows(a4),d0
	rts

; print d7 characters from a0 at the text position. Those that fit into the line are
; drawn together, one bitplane after the other.
rt_text:
	tst.l d7
	ble .out
	move.l rt_row(a4),d2
	cmp.l rt_rows(a4),d2
	bcc.s .one
	move.l rt_col(a4),d1
	bmi.s .one
	move.l rt_cols(a4),d5
	sub.l d1,d5			; room in this line
	ble.s .one
	cmp.l d7,d5
	ble.s .fits
	move.l d7,d5
.fits:	move.l a0,a1
	move.l d5,d3
.find:	cmp.b #10,(a1)+
	beq.s .found
	subq.l #1,d3
	bne.s .find
.found:	sub.l d3,d5			; up to the end of the line
	bne.s .run
.one:	moveq #0,d0
	move.b (a0)+,d0
	subq.l #1,d7
	move.l a0,-(sp)
	bsr rt_putc
	move.l (sp)+,a0
	bra.s rt_text
.run:	sub.l d5,d7
	move.l d7,-(sp)
	add.l d5,rt_col(a4)
	lsl.w #3,d2
	move.l rt_rowb(a4),d6
	mulu d6,d2
	move.l rt_draw(a4),a3
	add.l d2,a3
	add.l d1,a3
	bsr rt_waitblit
	lea rt_font,a6
	move.l rt_ink(a4),d3
	move.l rt_paper(a4),d4
	move.w rt_depth+2(a4),d7
	subq.w #1,d7
	subq.w #1,d5
; d5 = characters - 1, d7 = planes - 1, a3 = the first byte
.pl:	move.w d5,d1
	tst.l d4
	bmi .transp
	lsr.w #1,d3
	bcc.s .ink0
	lsr.w #1,d4
	bcc .glyph
	moveq #-1,d0
	bra.s .solid
.ink0:	lsr.w #1,d4
	bcs .inv
	moveq #0,d0
; the same bits everywhere
.solid:	cmp.w #5,d5
	bcc.s .long
.sc:	move.l a3,a2
	addq.l #1,a3
	move.b d0,(a2)
	add.w d6,a2
	move.b d0,(a2)
	add.w d6,a2
	move.b d0,(a2)
	add.w d6,a2
	move.b d0,(a2)
	add.w d6,a2
	move.b d0,(a2)
	add.w d6,a2
	move.b d0,(a2)
	add.w d6,a2
	move.b d0,(a2)
	add.w d6,a2
	move.b d0,(a2)
	dbra d1,.sc
	add.w d5,a0
	addq.l #1,a0
	bra .plnx
.long:	move.l a3,a2
	move.w d6,d1
	lsl.w #3,d1
	lea 0(a3,d1.w),a1		; 8 rows down
.sr:	move.w d5,d1
	addq.w #1,d1
	move.w a2,d2
	lsr.w #1,d2
	bcc.s .even
	move.b d0,(a2)+
	subq.w #1,d1
.even:	move.w d1,d2
	lsr.w #1,d2
	subq.w #1,d2
.sw:	move.w d0,(a2)+
	dbra d2,.sw
	lsr.w #1,d1
	bcc.s .se
	move.b d0,(a2)+
.se:	add.w d6,a2
	sub.w d5,a2
	subq.l #1,a2
	cmp.l a1,a2
	bcs.s .sr
	add.w d5,a3
	addq.l #1,a3
	add.w d5,a0
	addq.l #1,a0
	bra .plnx
.glyph:
	moveq #0,d0
	move.b (a0)+,d0
	sub.w #32,d0
	cmp.w #95,d0
	bls.s .gk
	moveq #95,d0
.gk:	lsl.w #3,d0
	lea 0(a6,d0.w),a1
	move.l a3,a2
	addq.l #1,a3
	move.b (a1)+,(a2)
	add.w d6,a2
	move.b (a1)+,(a2)
	add.w d6,a2
	move.b (a1)+,(a2)
	add.w d6,a2
	move.b (a1)+,(a2)
	add.w d6,a2
	move.b (a1)+,(a2)
	add.w d6,a2
	move.b (a1)+,(a2)
	add.w d6,a2
	move.b (a1)+,(a2)
	add.w d6,a2
	move.b (a1)+,(a2)
	dbra d1,.glyph
	bra .plnx
.inv:
	moveq #0,d0
	move.b (a0)+,d0
	sub.w #32,d0
	cmp.w #95,d0
	bls.s .ik
	moveq #95,d0
.ik:	lsl.w #3,d0
	lea 0(a6,d0.w),a1
	move.l a3,a2
	addq.l #1,a3
	move.b (a1)+,d0
	not.b d0
	move.b d0,(a2)
	add.w d6,a2
	move.b (a1)+,d0
	not.b d0
	move.b d0,(a2)
	add.w d6,a2
	move.b (a1)+,d0
	not.b d0
	move.b d0,(a2)
	add.w d6,a2
	move.b (a1)+,d0
	not.b d0
	move.b d0,(a2)
	add.w d6,a2
	move.b (a1)+,d0
	not.b d0
	move.b d0,(a2)
	add.w d6,a2
	move.b (a1)+,d0
	not.b d0
	move.b d0,(a2)
	add.w d6,a2
	move.b (a1)+,d0
	not.b d0
	move.b d0,(a2)
	add.w d6,a2
	move.b (a1)+,d0
	not.b d0
	move.b d0,(a2)
	dbra d1,.inv
	bra .plnx
.transp:
	lsr.w #1,d3
	bcc.s .clear
.set:
	moveq #0,d0
	move.b (a0)+,d0
	sub.w #32,d0
	cmp.w #95,d0
	bls.s .sk
	moveq #95,d0
.sk:	lsl.w #3,d0
	lea 0(a6,d0.w),a1
	move.l a3,a2
	addq.l #1,a3
	move.b (a1)+,d0
	or.b d0,(a2)
	add.w d6,a2
	move.b (a1)+,d0
	or.b d0,(a2)
	add.w d6,a2
	move.b (a1)+,d0
	or.b d0,(a2)
	add.w d6,a2
	move.b (a1)+,d0
	or.b d0,(a2)
	add.w d6,a2
	move.b (a1)+,d0
	or.b d0,(a2)
	add.w d6,a2
	move.b (a1)+,d0
	or.b d0,(a2)
	add.w d6,a2
	move.b (a1)+,d0
	or.b d0,(a2)
	add.w d6,a2
	move.b (a1)+,d0
	or.b d0,(a2)
	dbra d1,.set
	bra.s .plnx
.clear:
	moveq #0,d0
	move.b (a0)+,d0
	sub.w #32,d0
	cmp.w #95,d0
	bls.s .ck
	moveq #95,d0
.ck:	lsl.w #3,d0
	lea 0(a6,d0.w),a1
	move.l a3,a2
	addq.l #1,a3
	move.b (a1)+,d0
	not.b d0
	and.b d0,(a2)
	add.w d6,a2
	move.b (a1)+,d0
	not.b d0
	and.b d0,(a2)
	add.w d6,a2
	move.b (a1)+,d0
	not.b d0
	and.b d0,(a2)
	add.w d6,a2
	move.b (a1)+,d0
	not.b d0
	and.b d0,(a2)
	add.w d6,a2
	move.b (a1)+,d0
	not.b d0
	and.b d0,(a2)
	add.w d6,a2
	move.b (a1)+,d0
	not.b d0
	and.b d0,(a2)
	add.w d6,a2
	move.b (a1)+,d0
	not.b d0
	and.b d0,(a2)
	add.w d6,a2
	move.b (a1)+,d0
	not.b d0
	and.b d0,(a2)
	dbra d1,.clear
.plnx:	sub.w d5,a0
	subq.l #1,a0
	sub.w d5,a3
	subq.l #1,a3
	add.l rt_psize(a4),a3
	dbra d7,.pl
	add.w d5,a0
	addq.l #1,a0
	move.l (sp)+,d7
	bra rt_text
.out:	rts

; print the character d0 at the text position; keeps d7
rt_putc:
	cmp.b #10,d0
	beq .nl
	move.l rt_row(a4),d2
	cmp.l rt_rows(a4),d2
	bcs.s .rok
	tst.l d2
	bmi .out
	move.l d0,-(sp)
	bsr rt_scroll
	move.l (sp)+,d0
	move.l rt_row(a4),d2
.rok:	move.l rt_col(a4),d1
	cmp.l rt_cols(a4),d1
	bcs.s .cok
	tst.l d1
	bmi .out
	move.l d0,-(sp)
	bsr .nl				; the line is full
	move.l (sp)+,d0
	bra.s rt_putc
.cok:	addq.l #1,rt_col(a4)
	sub.w #32,d0
	cmp.w #95,d0
	bls.s .gok
	moveq #95,d0
.gok:	lsl.w #3,d0
	lea rt_font,a1
	add.w d0,a1
	lsl.w #3,d2
	move.l rt_rowb(a4),d6
	mulu d6,d2
	move.l rt_draw(a4),a0
	add.l d2,a0
	add.l d1,a0
	bsr rt_waitblit
	move.l rt_ink(a4),d3
	move.l rt_paper(a4),d4
	bmi.s .transp
	move.w rt_depth+2(a4),d5
	subq.w #1,d5
.pl:	lsr.w #1,d3
	scs d0
	lsr.w #1,d4
	scs d1
	move.l a0,a2
	cmp.b d0,d1
	beq.s .solid
	tst.b d0
	beq.s .inv
	move.b (a1)+,(a2)
	add.w d6,a2
	move.b (a1)+,(a2)
	add.w d6,a2
	move.b (a1)+,(a2)
	add.w d6,a2
	move.b (a1)+,(a2)
	add.w d6,a2
	move.b (a1)+,(a2)
	add.w d6,a2
	move.b (a1)+,(a2)
	add.w d6,a2
	move.b (a1)+,(a2)
	add.w d6,a2
	move.b (a1)+,(a2)
	subq.l #8,a1
.plnx:	add.l rt_psize(a4),a0
	dbra d5,.pl
.out:	rts
.solid:
	move.b d0,(a2)
	add.w d6,a2
	move.b d0,(a2)
	add.w d6,a2
	move.b d0,(a2)
	add.w d6,a2
	move.b d0,(a2)
	add.w d6,a2
	move.b d0,(a2)
	add.w d6,a2
	move.b d0,(a2)
	add.w d6,a2
	move.b d0,(a2)
	add.w d6,a2
	move.b d0,(a2)
	bra.s .plnx
.inv:	moveq #7,d2
.inl:	move.b (a1)+,d0
	not.b d0
	move.b d0,(a2)
	add.w d6,a2
	dbra d2,.inl
	subq.l #8,a1
	bra.s .plnx
.transp:
	move.w rt_depth+2(a4),d5
	subq.w #1,d5
.tpl:	move.l a0,a2
	moveq #7,d2
	lsr.w #1,d3
	bcs.s .tset
.tr:	move.b (a1)+,d0
	not.b d0
	and.b d0,(a2)
	add.w d6,a2
	dbra d2,.tr
	bra.s .tnx
.tset:	move.b (a1)+,d0
	or.b d0,(a2)
	add.w d6,a2
	dbra d2,.tset
.tnx:	subq.l #8,a1
	add.l rt_psize(a4),a0
	dbra d5,.tpl
	rts
.nl:	clr.l rt_col(a4)
	move.l rt_row(a4),d1
	addq.l #1,d1
	move.l d1,rt_row(a4)
	rts

; move the screen up by a text line
rt_scroll:
	movem.l d6/d7,-(sp)
	move.l rt_rows(a4),d0
	subq.l #1,d0
	move.l d0,rt_row(a4)
	lea $dff000,a6
	bsr rt_waitblit
	move.l #$09f00000,$40(a6)	; D = A
	moveq #-1,d0
	move.l d0,$44(a6)
	move.l #0,$64(a6)
	move.l rt_h(a4),d0
	subq.w #8,d0
	lsl.w #6,d0
	move.l rt_rowb(a4),d1
	lsr.w #1,d1
	or.w d1,d0
	move.l rt_draw(a4),d1
	move.l rt_rowb(a4),d2
	lsl.l #3,d2
	move.w rt_depth+2(a4),d3
	subq.w #1,d3
.l:	bsr rt_waitblit
	move.l d1,$54(a6)
	move.l d1,d4
	add.l d2,d4
	move.l d4,$50(a6)
	move.w d0,$58(a6)
	add.l rt_psize(a4),d1
	dbra d3,.l
	moveq #0,d0
	move.l rt_h(a4),d1
	subq.l #8,d1
	move.l rt_w(a4),d2
	moveq #8,d3
	move.l rt_paper(a4),d4
	bpl.s .p
	moveq #0,d4
.p:	bsr rt_fill
	movem.l (sp)+,d6/d7
	rts

	export scroll_lines,(lll)v	; from line y, this many lines: move up by n (down if n < 0)
scroll_lines:
	bsr rt_need_screen
	move.l 12(sp),d0
	move.l 8(sp),d1
	move.l 4(sp),d2
	move.l rt_rowb(a4),d3
	move.w #0,d4			; BLTCON1
	mulu d3,d0
	add.l rt_draw(a4),d0		; to
	move.l d0,d5			; from
	tst.l d2
	beq .no
	bmi .down
	sub.l d2,d1
	mulu d3,d2
	add.l d2,d5
	bra .go
.down:	add.l d2,d1
	neg.l d2
	mulu d3,d2
	move.w d1,d6
	mulu d3,d6
	subq.l #2,d6			; the last word
	add.l d6,d5
	add.l d6,d0
	add.l d2,d0
	moveq #2,d4
.go:	tst.l d1
	ble .no
	lsl.w #6,d1
	lsr.w #1,d3
	or.w d3,d1
	lea $dff000,a6
	bsr rt_waitblit
	move.w #$09f0,$40(a6)
	move.w d4,$42(a6)
	moveq #-1,d2
	move.l d2,$44(a6)
	move.l #0,$64(a6)
	move.w rt_depth+2(a4),d2
	subq.w #1,d2
.l:	bsr rt_waitblit
	move.l d5,$50(a6)
	move.l d0,$54(a6)
	move.w d1,$58(a6)
	add.l rt_psize(a4),d5
	add.l rt_psize(a4),d0
	dbra d2,.l
.no:	rts

	export scroll_pixels,(lll)v	; from line y, this many lines: move left by n (right if n < 0), up to 15
scroll_pixels:
	bsr rt_need_screen
	move.l 12(sp),d0
	move.l 8(sp),d1
	ble .no
	move.l 4(sp),d2
	beq .no
	move.l rt_rowb(a4),d3
	mulu d3,d0
	add.l rt_draw(a4),d0
	moveq #0,d4			; to the right: from the first word on
	tst.l d2
	bpl.s .left
	neg.l d2
	bra.s .go
.left:	moveq #2,d4			; to the left: from the last word back
	move.w d1,d5
	mulu d3,d5
	subq.l #2,d5
	add.l d5,d0
.go:	and.w #15,d2
	ror.w #4,d2
	or.w #$09f0,d2
	lsl.w #6,d1
	lsr.w #1,d3
	or.w d3,d1
	lea $dff000,a6
	bsr rt_waitblit
	move.w d2,$40(a6)
	move.w d4,$42(a6)
	moveq #-1,d2
	move.l d2,$44(a6)
	move.l #0,$64(a6)
	move.w rt_depth+2(a4),d2
	subq.w #1,d2
.l:	bsr rt_waitblit
	move.l d0,$50(a6)
	move.l d0,$54(a6)
	move.w d1,$58(a6)
	add.l rt_psize(a4),d0
	dbra d2,.l
.no:	rts

; ---- pictures ----
; An image asset: width.w height.w planes.w rowbytes.w colours.w pad.w,
; the palette as longs, the bitplanes, the mask.

	export image_width,(p)l
image_width:
	move.l 4(sp),a0
	moveq #0,d0
	move.w (a0),d0
	rts
	export image_height,(p)l
image_height:
	move.l 4(sp),a0
	moveq #0,d0
	move.w 2(a0),d0
	rts
	export image_palette,(p)v	; take over the colours of a picture
image_palette:
	move.l 4(sp),a2
	lea 12(a2),a3
	moveq #0,d7
.l:	cmp.w 8(a2),d7
	bcc.s .no
	move.l d7,d0
	tst.b rt_dual(a4)
	beq.s .c
	cmp.w #8,d7
	bcc.s .no
	tst.l rt_lay(a4)
	beq.s .c
	addq.w #8,d0			; the back layer has the colours 8 to 15
.c:	move.l d0,-(sp)
	move.l (a3)+,-(sp)
	bsr color
	addq.l #8,sp
	addq.w #1,d7
	bra.s .l
.no:	rts

IMX	equ 0
IMY	equ 4
IMSX	equ 8
IMSY	equ 12
IMW	equ 16
IMH	equ 20
IMF	equ 24				; not 0: upside down

	export draw_image,(pll)v	; picture, x, y
draw_image:
	bsr rt_need_screen
	move.l 12(sp),a2
	lea rt_im(a4),a3
	move.l 8(sp),IMX(a3)
	move.l 4(sp),IMY(a3)
	clr.l IMSX(a3)
	clr.l IMSY(a3)
	moveq #0,d0
	move.w (a2),d0
	move.l d0,IMW(a3)
	move.w 2(a2),d0
	move.l d0,IMH(a3)
	clr.l IMF(a3)
	bra.s rt_image

	export draw_image_part,(pllllll)v	; picture, x, y, from x, from y, width, height
draw_image_part:
	bsr rt_need_screen
	lea rt_im(a4),a3
	move.l 28(sp),a2
	move.l 24(sp),IMX(a3)
	move.l 20(sp),IMY(a3)
	move.l 16(sp),IMSX(a3)
	move.l 12(sp),IMSY(a3)
	move.l 8(sp),IMW(a3)
	move.l 4(sp),IMH(a3)
	clr.l IMF(a3)
; a2 = picture, a3 = the rectangle: clip to the picture, then to the screen
rt_image:
	moveq #0,d3
	move.w (a2),d3			; the picture's width
	move.l rt_w(a4),d4
	bsr.s .clip
	moveq #0,d3
	move.w 2(a2),d3
	move.l rt_h(a4),d4
	addq.l #4,a3
	bsr.s .clip
	subq.l #4,a3
	tst.l IMW(a3)
	ble.s .no
	tst.l IMH(a3)
	ble.s .no
	; does the last source word spill into one more screen word with unwanted pixels?
	move.l IMSX(a3),d0
	add.l IMW(a3),d0
	cmp.w (a2),d0
	beq.s .one			; the mask is clear behind the picture
	move.w d0,d1
	and.w #15,d1
	beq.s .one			; ends on a word: no unwanted pixels
	and.w #$fff0,d0			; where the last source word starts
	move.l d0,d2
	sub.l IMSX(a3),d2		; the width of the part before it
	ble.s .one
	move.l IMW(a3),d3
	move.l d2,IMW(a3)
	movem.l d2/d3,-(sp)
	bsr.s .one
	movem.l (sp)+,d2/d3
	lea rt_im(a4),a3
	add.l d2,IMX(a3)
	add.l d2,IMSX(a3)
	sub.l d2,d3
	move.l d3,IMW(a3)
	bra.s .one
.no:	rts
; clip one axis: 0(a3) = position, 8(a3) = source, 16(a3) = size,
; d3 = the picture's size, d4 = the screen's
.clip:	move.l (a3),d0
	move.l 8(a3),d1
	move.l 16(a3),d2
	tst.l d1
	bpl.s .c1
	sub.l d1,d0
	add.l d1,d2
	moveq #0,d1
.c1:	sub.l d1,d3
	cmp.l d3,d2
	ble.s .c2
	move.l d3,d2
.c2:	tst.l d0
	bpl.s .c3
	sub.l d0,d1
	add.l d0,d2
	moveq #0,d0
.c3:	sub.l d0,d4
	cmp.l d4,d2
	ble.s .c4
	move.l d4,d2
.c4:	move.l d0,(a3)
	move.l d1,8(a3)
	move.l d2,16(a3)
	rts
; blit the rectangle: either it ends on a source word, or it is within one
.one:	lea $dff000,a6
	move.l IMSX(a3),d0
	move.l d0,d1
	add.l IMW(a3),d1
	subq.l #1,d1
	move.w d0,d2
	and.w #15,d2
	moveq #-1,d6
	lsr.w d2,d6			; first word mask
	move.w d1,d2
	and.w #15,d2
	eor.w #15,d2
	moveq #-1,d5
	lsl.w d2,d5			; last word mask
	lsr.w #4,d0
	lsr.w #4,d1
	sub.w d0,d1
	addq.w #1,d1			; source words
	move.l IMX(a3),d3
	move.l IMSX(a3),d2
	and.l #15,d2
	sub.l d2,d3			; where the first source word lands
	move.w d3,d2
	and.w #15,d2			; the shift
	beq.s .nosh
	cmp.w #1,d1
	bne.s .wide
	and.w d5,d6
.wide:	moveq #0,d5
	addq.w #1,d1
.nosh:	asr.l #4,d3
	add.l d3,d3			; byte offset in the row
	swap d6
	move.w d5,d6
	ror.w #4,d2			; the shift for BLTCON0 / BLTCON1
	; the source address
	move.w 6(a2),d5
	move.l IMSY(a3),d4
	tst.l IMF(a3)
	beq.s .up
	neg.l d4			; from the last row up
	add.w 2(a2),d4
	subq.w #1,d4
.up:	mulu d5,d4
	add.w d0,d0
	ext.l d0
	add.l d0,d4
	moveq #0,d0
	move.w 8(a2),d0
	lsl.l #2,d0
	add.l d0,d4
	add.l #12,d4
	add.l a2,d4
	move.l d4,a0			; the first bitplane
	move.w 2(a2),d0
	mulu d5,d0
	move.l d0,a1			; bytes in a plane of the picture
	move.w 4(a2),d7
	move.l a0,a3
	subq.w #1,d7
.mk:	add.l d0,a3			; the mask is behind the bitplanes
	dbra d7,.mk
	add.w d1,d1
	tst.l rt_im+IMF(a4)
	beq.s .down
	neg.w d5
.down:	sub.w d1,d5			; source modulo
	move.l rt_rowb(a4),d0
	move.l rt_im+IMY(a4),d4
	mulu d0,d4
	add.l d3,d4
	add.l rt_draw(a4),d4
	sub.w d1,d0			; screen modulo
	lsr.w #1,d1
	move.l rt_im+IMH(a4),d3
	lsl.w #6,d3
	or.w d1,d3			; BLTSIZE
	tst.b rt_bobon(a4)
	beq.s .nobob
	bsr rt_bobsave
	bne.s .nobob
	rts
.nobob:	bsr rt_waitblit
	move.l d6,$44(a6)
	move.w d5,$64(a6)
	move.w d5,$62(a6)
	move.w d0,$60(a6)
	move.w d0,$66(a6)
	move.w rt_depth+2(a4),d5
	subq.w #1,d5
	moveq #0,d7
.pl:	bsr rt_waitblit
	move.w d2,d0
	move.w d2,$42(a6)
	cmp.w 4(a2),d7
	bcc.s .none
	or.w #$0fca,d0			; mask ? picture : screen
	move.w d0,$40(a6)
	move.l a0,$4c(a6)
	add.l a1,a0
	bra.s .go
.none:	or.w #$0b0a,d0			; the picture has fewer planes: clear
	move.w d0,$40(a6)
.go:	move.l a3,$50(a6)
	move.l d4,$48(a6)
	move.l d4,$54(a6)
	move.w d3,$58(a6)
	add.l rt_psize(a4),d4
	addq.w #1,d7
	dbra d5,.pl
	rts

; ---- moving objects: draw_image that remembers what was behind ----

; the counter of the buffer drawn into -> a0, its records -> a1
rt_boblist:
	lea rt_bobn(a4),a0
	move.l rt_bobtab(a4),a1
	move.l rt_buf(a4),d3
	subq.l #8,d3
	cmp.l rt_planes(a4),d3
	beq.s .first
	addq.l #2,a0
	add.w #MAXBOB*16,a1
.first:	rts

; save the rectangle d4 (address), d0 (modulo), d3 (BLTSIZE), d1 (words); not zero: done
rt_bobsave:
	movem.l d0-d7/a0-a3,-(sp)
	move.w d3,d5
	bsr.s rt_boblist
	move.w (a0),d6
	cmp.w #MAXBOB,d6
	bcc.s .bad
	lsl.w #4,d6
	add.w d6,a1
	move.l a0,a2
	move.l a1,a3
	move.l d4,8(a3)
	move.w d0,12(a3)
	move.w d5,14(a3)
	move.w d5,d7
	lsr.w #6,d7
	move.w d1,d0
	add.w d0,d0
	mulu rt_depth+2(a4),d0
	mulu d7,d0			; bytes in all planes
	mulu d1,d7
	add.l d7,d7			; and in one
	cmp.l 4(a3),d0
	ble.s .room
	move.l d0,-(sp)
	move.l (a3),d0
	clr.l (a3)
	clr.l 4(a3)
	bsr rt_free
	move.l (sp),d0
	moveq #2,d1
	bsr rt_alloc
	move.l (sp)+,d1
	tst.l d0
	beq.s .bad
	move.l d0,(a3)
	move.l d1,4(a3)
.room:	addq.w #1,(a2)
	move.w 12(a3),d1		; from the screen to the memory
	swap d1
	clr.w d1
	move.l d4,a0
	move.l (a3),a1
	move.l rt_psize(a4),d2
	move.l d7,d3
	bsr.s rt_bobcopy
	movem.l (sp)+,d0-d7/a0-a3
	moveq #1,d7
	rts
.bad:	st rt_bobbad(a4)
	movem.l (sp)+,d0-d7/a0-a3
	moveq #0,d7
	rts

; copy rt_depth planes: a0 -> a1, d1 = both modulos, d2, d3 = steps from plane to plane, d5 = BLTSIZE
rt_bobcopy:
	lea $dff000,a6
	bsr rt_waitblit
	moveq #-1,d0
	move.l d0,$44(a6)
	move.l #$09f00000,$40(a6)
	move.l d1,$64(a6)
	move.w rt_depth+2(a4),d0
	subq.w #1,d0
.l:	bsr rt_waitblit
	move.l a0,$50(a6)
	move.l a1,$54(a6)
	move.w d5,$58(a6)
	add.l d2,a0
	add.l d3,a1
	dbra d0,.l
	rts

	export bobs_restore,()v		; put back what was behind the objects on this screen
bobs_restore:
	bsr rt_need_screen
	tst.l rt_bobtab(a4)
	beq.s .no
	bsr rt_boblist
	move.w (a0),d6
	clr.w (a0)
	move.w d6,d0
	lsl.w #4,d0
	add.w d0,a1
	move.l a1,a3
	bra.s .in
.l:	lea -16(a3),a3			; the last one first
	move.w 14(a3),d5
	move.w d5,d3
	lsr.w #6,d3
	move.w d5,d0
	and.w #63,d0
	mulu d0,d3
	add.l d3,d3
	moveq #0,d1
	move.w 12(a3),d1
	move.l d3,d2
	move.l rt_psize(a4),d3
	move.l (a3),a0
	move.l 8(a3),a1
	bsr rt_bobcopy
.in:	dbra d6,.l
.no:	rts

; ready for objects? not zero: yes
rt_bobinit:
	bsr rt_need_screen
	clr.b rt_bobbad(a4)
	tst.l rt_bobtab(a4)
	bne.s .ok
	move.l #2*MAXBOB*16,d0
	moveq #0,d1
	bsr rt_alloc
	move.l d0,rt_bobtab(a4)
.ok:	rts
rt_bobend:
	clr.b rt_bobon(a4)
	moveq #1,d0
	tst.b rt_bobbad(a4)
	beq.s .ok
	moveq #0,d0
.ok:	rts

	export bob,(pll)b		; draw a picture that bobs_restore() takes away again
bob:	bsr.s rt_bobinit
	beq.s .no
	st rt_bobon(a4)
	move.l 12(sp),-(sp)
	move.l 12(sp),-(sp)
	move.l 12(sp),-(sp)
	bsr draw_image
	lea 12(sp),sp
	bra.s rt_bobend
.no:	moveq #0,d0
	rts

	export bob_part,(plllllll)b	; picture, x, y, from x, from y, width, height, flip
bob_part:
	bsr.s rt_bobinit
	beq.s .no
	st rt_bobon(a4)
	moveq #7,d0
.p:	move.l 32(sp),-(sp)
	dbra d0,.p
	bsr draw_image_part_flip
	lea 32(sp),sp
	bra.s rt_bobend
.no:	moveq #0,d0
	rts

	const FLIP_X,1
	const FLIP_Y,2
	export draw_image_flip,(plll)v	; picture, x, y, FLIP_X + FLIP_Y
draw_image_flip:
	bsr rt_need_screen
	lea rt_im(a4),a3
	move.l 16(sp),a2
	move.l 12(sp),IMX(a3)
	move.l 8(sp),IMY(a3)
	clr.l IMSX(a3)
	clr.l IMSY(a3)
	moveq #0,d0
	move.w (a2),d0
	move.l d0,IMW(a3)
	move.w 2(a2),d0
	move.l d0,IMH(a3)
	move.l 4(sp),d0
	bra.s rt_flipped

	export draw_image_part_flip,(plllllll)v	; the same, from x, from y, width, height, flip
draw_image_part_flip:
	bsr rt_need_screen
	lea rt_im(a4),a3
	move.l 32(sp),a2
	move.l 28(sp),IMX(a3)
	move.l 24(sp),IMY(a3)
	move.l 20(sp),IMSX(a3)
	move.l 16(sp),IMSY(a3)
	move.l 12(sp),IMW(a3)
	move.l 8(sp),IMH(a3)
	move.l 4(sp),d0
rt_flipped:
	clr.l IMF(a3)
	btst #0,d0
	beq.s .nox
	move.l d0,-(sp)
	bsr.s rt_mirror
	move.l (sp)+,d0
	lea rt_im(a4),a3
	moveq #0,d1
	move.w (a2),d1
	sub.l IMSX(a3),d1
	sub.l IMW(a3),d1
	move.l d1,IMSX(a3)
.nox:	btst #1,d0
	beq rt_image
	moveq #0,d1
	move.w 2(a2),d1
	sub.l IMSY(a3),d1
	sub.l IMH(a3),d1
	move.l d1,IMSY(a3)
	move.l d0,IMF(a3)
	bra rt_image

; the picture a2 -> its mirrored copy, made at the first use. Its rows are whole
; words turned round, so the unused pixels are on the left. No memory: a2 stays.
rt_mirror:
	lea rt_mir(a4),a0
.f:	move.l (a0),d0
	beq.s .new
	move.l d0,a0
	cmp.l 4(a0),a2
	bne.s .f
	lea 8(a0),a2
	rts
.new:	move.w 4(a2),d4
	addq.w #1,d4			; and the mask
	mulu 2(a2),d4			; rows
	move.l d4,d0
	mulu 6(a2),d0
	add.l #20,d0
	moveq #2,d1
	bsr rt_alloc
	tst.l d0
	beq.s .no
	move.l d0,a1
	move.l rt_mir(a4),(a1)
	move.l d0,rt_mir(a4)
	move.l a2,4(a1)
	move.w 6(a2),d5
	move.w d5,d0
	lsl.w #3,d0
	move.w d0,8(a1)
	move.w 2(a2),10(a1)
	move.w 4(a2),12(a1)
	move.w d5,14(a1)		; the copy has no palette
	moveq #0,d0
	move.w 8(a2),d0
	lsl.l #2,d0
	lea 12(a2),a0
	add.l d0,a0
	lea 8(a1),a2
	lea 20(a1),a1
	add.w d5,a1			; the end of the first row
	lea rt_nibbles(pc),a3
.r:	move.w d5,d2
	subq.w #1,d2
.b:	moveq #0,d0
	move.b (a0)+,d0
	move.w d0,d1
	and.w #15,d0
	lsr.w #4,d1
	move.b 0(a3,d0.w),d0
	lsl.b #4,d0
	or.b 0(a3,d1.w),d0
	move.b d0,-(a1)
	dbra d2,.b
	add.w d5,a1
	add.w d5,a1
	subq.l #1,d4
	bne.s .r
.no:	rts
rt_nibbles:	dc.b 0,8,4,12,2,10,6,14,1,9,5,13,3,11,7,15

; ---- hardware sprites ----
; A sprite asset: height.w frames.w width.w (in bytes: 2, 4 or 8) colours.w (3 or 15),
; 15 colours as longs, then for every frame the rows: plane 0, plane 1. A frame with 15
; colours has the rows of the first sprite and then those of the second one.
; In memory each row is filled up to rt_sprw bytes, and so are SPRxPOS and SPRxCTL.

	export sprite_width,(l)b	; all sprites are up to 16, 32 or 64 pixels wide; more than 16: AGA
sprite_width:
	bsr rt_need_screen
	move.l 4(sp),d4
	lsr.l #3,d4
	cmp.l #2,d4
	beq.s .ok
	tst.b rt_aga(a4)
	beq.s .bad
	cmp.l #4,d4
	beq.s .ok
	cmp.l #8,d4
	bne.s .bad
.ok:	move.l rt_sprmem(a4),d5
	move.l d4,d0
	bsr rt_sprmake
	tst.l d0
	beq.s .bad
	lea rt_sprh(a4),a0
	moveq #3,d0
.c:	clr.l (a0)+
	dbra d0,.c
	clr.l rt_spratt(a4)
	clr.l rt_spratt+4(a4)
	moveq #7,d7
.p:	move.w d7,d0
	bsr rt_sprptr
	dbra d7,.p
	bsr rt_fmode
	move.l rt_cop(a4),a0
	move.w d0,2(a0)
	bsr vsync
	bsr vsync
	move.l d5,d0
	bsr rt_free
	tst.b rt_ptron(a4)
	beq.s .done
	bsr rt_ptrset
.done:	moveq #1,d0
	rts
.bad:	moveq #0,d0
	rts

	export sprite_set,(lpl)b	; sprite 0-7, asset, frame
sprite_set:
	bsr rt_need_screen
	move.l 12(sp),d5
	and.l #7,d5
	move.l 8(sp),a2
	move.w 4(a2),d4
	cmp.w rt_sprw+2(a4),d4
	bgt .bad
	moveq #1,d7			; sprites to fill
	cmp.w #3,6(a2)
	beq.s .three
	and.w #6,d5
	moveq #2,d7
.three:	lea rt_spratt(a4),a0
	add.w d5,a0
	cmp.b (a0),d7
	beq.s .as			; as before
	tst.b (a0)
	beq.s .as
	cmp.b #2,(a0)
	bne.s .as
	movem.l d5/d7/a0/a2,-(sp)	; it had 15 colours: the second one goes
	addq.w #1,d5
	move.l d5,d0
	bsr rt_sproff
	movem.l (sp)+,d5/d7/a0/a2
.as:	move.b d7,(a0)
	move.l 4(sp),d2
	cmp.w 2(a2),d2
	bcs.s .fok
	moveq #0,d2
.fok:	move.w (a2),d1
	mulu d1,d2
	mulu d7,d2
	mulu d4,d2
	add.l d2,d2
	lea 68(a2),a0
	add.l d2,a0
	move.w d5,d6
	; one hardware sprite
.spr:	move.w d6,d0
	bsr rt_spradr
	move.l d0,a1
	add.w rt_sprw+2(a4),a1
	add.w rt_sprw+2(a4),a1
	move.w (a2),d2
	add.w d2,d2			; rows of one plane
	cmp.w #2,d4
	bne.s .rin
	cmp.w rt_sprw+2(a4),d4
	bne.s .rin
	lsr.w #1,d2			; 16 pixels: a long for each row
	bra.s .lin
.lrow:	move.l (a0)+,(a1)+
.lin:	dbra d2,.lrow
	bra.s .end
.row:	move.w d4,d3
	lsr.w #1,d3
	subq.w #1,d3
.wd:	move.w (a0)+,(a1)+
	dbra d3,.wd
	move.w rt_sprw+2(a4),d3
	sub.w d4,d3
	lsr.w #1,d3
	bra.s .fin
.fl:	clr.w (a1)+
.fin:	dbra d3,.fl
.rin:	dbra d2,.row
.end:	move.w rt_sprw+2(a4),d3		; the end
	subq.w #1,d3
.e:	clr.w (a1)+
	dbra d3,.e
	addq.w #1,d6
	subq.w #1,d7
	bne.s .spr
	lea rt_sprh(a4),a0
	add.w d5,a0
	add.w d5,a0
	move.w (a0),d3
	move.w (a2),(a0)
	cmp.w #3,6(a2)
	beq.s .h1
	move.w (a2),2(a0)
.h1:	tst.w d3
	bne.s .same
	; the first time: colours and pointer
	moveq #17,d4
	moveq #14,d6
	cmp.w #3,6(a2)
	bne.s .cols
	move.w d5,d4
	lsr.w #1,d4
	lsl.w #2,d4
	add.w #17,d4
	moveq #2,d6
.cols:	lea 8(a2),a3
.c:	movem.l d4-d6/a2,-(sp)
	move.l d4,-(sp)
	move.l (a3)+,-(sp)
	bsr color
	addq.l #8,sp
	movem.l (sp)+,d4-d6/a2
	addq.l #1,d4
	dbra d6,.c
	move.w d5,d0
	bsr rt_sprptr
	cmp.w #3,6(a2)
	beq.s .same
	move.w d5,d0
	addq.w #1,d0
	bsr rt_sprptr
.same:	moveq #1,d0
	rts
.bad:	moveq #0,d0
	rts

	export sprite_move,(lll)v	; sprite, x, y in low resolution pixels
sprite_move:
	bsr rt_need_screen
	move.l 12(sp),d0
	and.w #7,d0
	move.l 8(sp),d1
	move.l 4(sp),d2
; d0 = sprite, d1 = x, d2 = y
rt_sprmove:
	lea rt_spratt(a4),a0
	cmp.b #2,0(a0,d0.w)
	bne.s .one
	movem.l d0-d2,-(sp)
	bsr.s .one
	movem.l (sp)+,d0-d2
	addq.w #1,d0
	bsr.s .one
	bset #7,1(a1)			; the second one belongs to the first
	rts
.one:	lea rt_sprh(a4),a0
	add.w d0,a0
	add.w d0,a0
	move.w (a0),d3			; height
	ext.l d0
	bsr rt_spradr
	move.l d0,a0
	add.w #$80,d1
	add.w #$2c,d2
	bpl.s .yok
	moveq #0,d2
.yok:	add.w d2,d3			; the last line + 1
	moveq #0,d0
	move.b d3,d0
	lsl.w #8,d0			; SPRxCTL
	btst #8,d2
	beq.s .a
	addq.w #4,d0
.a:	btst #8,d3
	beq.s .b
	addq.w #2,d0
.b:	btst #0,d1
	beq.s .c
	addq.w #1,d0
.c:	lsl.w #8,d2
	lsr.w #1,d1
	move.b d1,d2			; SPRxPOS
	move.w d2,(a0)
	move.w rt_sprw+2(a4),d1
	lea 0(a0,d1.w),a1
	move.w d0,(a1)
	rts

	export sprite_collision,(ll)b	; do two sprites touch, pixel by pixel?
sprite_collision:
	bsr rt_need_screen
	move.l 8(sp),d0
	bsr .get
	move.w d1,d4
	move.w d2,d5
	move.w d3,d6
	move.l a0,a2
	move.l a1,a3
	move.l 4(sp),d0
	bsr .get
	move.w rt_sprw+2(a4),d7
	add.w d7,d7			; bytes in a row
	sub.w d4,d1			; the second one is so far to the right
	cmp.w #64,d1
	bge .no
	cmp.w #-64,d1
	ble .no
	sub.w d5,d2			; and down
	bmi.s .above
	sub.w d2,d6
	mulu d7,d2
	add.l d2,a2
	add.l d2,a3
	bra.s .rows
.above:	add.w d2,d3
	neg.w d2
	mulu d7,d2
	add.l d2,a0
	add.l d2,a1
.rows:	cmp.w d3,d6
	ble.s .m
	move.w d3,d6
.m:	subq.w #1,d6
	bmi .no
	move.w d1,a6			; the distance
	; a0, a1 = the rows of the second one, a2, a3 of the first one
.l:	exg a0,a2
	exg a1,a3
	bsr.s .mask
	exg a0,a2
	exg a1,a3
	add.w d7,a2
	add.w d7,a3
	move.l d0,d4
	move.l d1,d5
	bsr.s .mask
	add.w d7,a0
	add.w d7,a1
	move.w a6,d3
	bpl.s .right
	neg.w d3			; the first one is on the right
	exg d0,d4
	exg d1,d5
.right:	cmp.w #32,d3
	bcs.s .near
	sub.w #32,d3
	move.l d0,d1
	lsr.l d3,d1
	moveq #0,d0
	bra.s .test
.near:	lsr.l d3,d1
	move.l d0,d2
	lsr.l d3,d0
	neg.w d3
	add.w #32,d3
	lsl.l d3,d2
	or.l d2,d1
.test:	and.l d4,d0
	bne.s .yes
	and.l d5,d1
	bne.s .yes
	dbra d6,.l
.no:	moveq #0,d0
	rts
.yes:	moveq #1,d0
	rts
; the pixels of a row at a0 and a1 -> 64 bits in d0, d1
.mask:	moveq #0,d1
	cmp.w #8,d7
	beq.s .m32
	bgt.s .m64
	move.w (a0),d0
	or.w 2(a0),d0
	or.w (a1),d0
	or.w 2(a1),d0
	swap d0
	clr.w d0
	rts
.m64:	move.l 4(a0),d1
	or.l 12(a0),d1
	or.l 4(a1),d1
	or.l 12(a1),d1
	move.l (a0),d0
	or.l 8(a0),d0
	or.l (a1),d0
	or.l 8(a1),d0
	rts
.m32:	move.l (a0),d0
	or.l 4(a0),d0
	or.l (a1),d0
	or.l 4(a1),d0
	rts
; sprite d0 -> d1 = x, d2 = y, d3 = height, a0 = its rows, a1 = those of its second half or a0
.get:	and.l #7,d0
	lea rt_spratt(a4),a1
	add.w d0,a1
	lea rt_sprh(a4),a0
	add.w d0,a0
	add.w d0,a0
	move.w (a0),d3
	bsr rt_spradr
	move.l d0,a0
	moveq #0,d1
	move.b 1(a0),d1
	add.w d1,d1
	moveq #0,d2
	move.b (a0),d2
	add.w rt_sprw+2(a4),a0
	move.b 1(a0),d0
	btst #0,d0
	beq.s .g1
	addq.w #1,d1
.g1:	btst #2,d0
	beq.s .g2
	add.w #256,d2
.g2:	add.w rt_sprw+2(a4),a0
	cmp.b #2,(a1)
	move.l a0,a1
	bne.s .g3
	move.l #520,d0
	mulu rt_sprw+2(a4),d0
	add.l d0,a1
.g3:	rts

	export sprite_hide,(l)v
sprite_hide:
	bsr rt_need_screen
	move.l 4(sp),d0
	and.l #7,d0
rt_sproff:
	lea rt_spratt(a4),a0
	add.w d0,a0
	cmp.b #2,(a0)
	bne.s .one
	clr.b (a0)
	move.l d0,-(sp)
	addq.l #1,d0
	bsr.s .one
	move.l (sp)+,d0
.one:	lea rt_sprh(a4),a0
	add.w d0,a0
	add.w d0,a0
	clr.w (a0)
	bra rt_sprptr
