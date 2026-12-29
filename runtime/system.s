; L68KN runtime: a screen of the system instead of one of our own.
;
; After system_screen("title") screen() opens a screen of Intuition: as big as the
; Workbench's (Kickstart 2.0 and newer, graphics cards too), with a title bar, a window
; without a border below it that gets the keys and the mouse, and menus of the system.
; Letters, rectangles, lines, single points and scroll_lines are drawn by the graphics
; library; rt_w and rt_h are 0, so everything that draws into bitplanes is clipped away,
; and what needs the copper, sprites or a second buffer does nothing (rt_nosys).

	var rt_systitle,84		; zero-terminated, "": screens of our own
	var rt_sysscr,4			; the screen, or 0
	var rt_syswin,4
	var rt_sysrp,4			; the window's RastPort
	var rt_sysfont,4
	var rt_intui,4
	var rt_want,12			; width, height, planes that the program asked for
	var rt_ta,8			; TextAttr of topaz 8
	var rt_new,48			; NewScreen, NewWindow
	var rt_tags,96
	var rt_idlefr,4
	var rt_menus,4			; the first menu
	var rt_menu,4			; the last one

rt_topaz:	dc.b "topaz.font",0
	even

	export system_screen,(s)v	; screen() opens a screen of the system with this title; "": one of our own
system_screen:
	move.l 4(sp),a0
	lea rt_systitle(a4),a1
	moveq #0,d0
	move.b (a0)+,d0
	cmp.w #80,d0
	bls.s .in
	moveq #80,d0
	bra.s .in
.l:	move.b (a0)+,(a1)+
.in:	dbra d0,.l
	clr.b (a1)
	rts

	export screen_back,()v		; put a system screen behind the others
screen_back:
	move.l rt_sysscr(a4),d0
	beq.s .no
	move.l d0,a0
	move.l rt_intui(a4),a6
	jmp -246(a6)			; ScreenToBack
.no:	rts

; on a system screen: back to the caller of the caller, with 0
rt_nosys:
	bsr rt_need_screen
	tst.l rt_sysscr(a4)
	beq.s .no
	addq.l #4,sp
	moveq #0,d0
.no:	rts

; the program has nothing to do: at the second time in a frame wait for the next one
rt_idle:
	tst.l rt_sysscr(a4)
	beq.s .no
	move.l rt_frames(a4),d0
	cmp.l rt_idlefr(a4),d0
	bne.s .new
	move.l rt_gfx(a4),a6
	jsr -270(a6)			; WaitTOF
	move.l rt_frames(a4),d0
.new:	move.l d0,rt_idlefr(a4)
.no:	rts

; ---- menus ----

	export menu_add,(s)v		; a menu for the next system screen
menu_add:
	move.l 4(sp),a3
	moveq #0,d3
	move.b (a3)+,d3
	moveq #31,d0
	add.l d3,d0
	moveq #0,d1
	bsr rt_alloc
	tst.l d0
	beq .no
	move.l d0,a2
	moveq #4,d1
	move.l rt_menu(a4),d2
	bne.s .more
	move.l a2,rt_menus(a4)
	bra.s .set
.more:	move.l d2,a0
	move.l a2,(a0)
	move.w 4(a0),d1
	add.w 8(a0),d1
.set:	move.l a2,rt_menu(a4)
	move.w d1,4(a2)
	move.w d3,d1
	addq.w #2,d1
	lsl.w #3,d1
	move.w d1,8(a2)
	move.w #10,10(a2)
	move.w #1,12(a2)		; MENUENABLED
	lea 30(a2),a1
	move.l a1,14(a2)
	bra rt_mcopy
.no:	rts
; d3 letters from a3 to a1, the memory is clear
rt_mcopy:
	bra.s .in
.l:	move.b (a3)+,(a1)+
.in:	dbra d3,.l
	rts

	export menu_item,(sl)v		; an item in the last menu; inkey() returns the number when it is chosen
menu_item:
	move.l rt_menu(a4),d0
	beq .no
	move.l 8(sp),a3
	moveq #0,d3
	move.b (a3)+,d3
	moveq #61,d0
	add.l d3,d0
	moveq #0,d1
	bsr rt_alloc
	tst.l d0
	beq .no
	move.l d0,a2
	move.w #10,10(a2)
	move.w #$52,12(a2)		; ITEMTEXT, ITEMENABLED, HIGHCOMP
	lea 40(a2),a0
	move.l a0,18(a2)
	move.l 4(sp),36(a2)
	move.b #1,1(a0)			; IntuiText: pen 0 on pen 1
	move.w #4,4(a0)
	move.w #1,6(a0)
	bsr rt_topazattr
	move.l a1,8(a0)
	lea 60(a2),a1
	move.l a1,12(a0)
	move.w d3,d2
	addq.w #1,d2
	lsl.w #3,d2			; all of a menu are as wide as the widest
	move.l rt_menu(a4),a0
	lea 18(a0),a0			; FirstItem; after it the items' first field is the link
	moveq #0,d1
.n:	move.l (a0),d0
	beq.s .last
	move.l d0,a0
	add.w #10,d1
	cmp.w 8(a0),d2
	bcc.s .n
	move.w 8(a0),d2
	bra.s .n
.last:	move.l a2,(a0)
	move.w d1,6(a2)
	move.l rt_menu(a4),a0
	move.l 18(a0),d0
.w:	move.l d0,a0
	move.w d2,8(a0)
	move.l (a0),d0
	bne.s .w
	bra rt_mcopy
.no:	rts

; -> a1 = the TextAttr; keeps the rest
rt_topazattr:
	lea rt_topaz(pc),a1
	move.l a1,rt_ta(a4)
	move.l #$00080001,rt_ta+4(a4)	; 8 high, ROMFONT
	lea rt_ta(a4),a1
	rts

; ---- opening and closing ----

; screen() on a system screen: d0 = width, d1 = height, d2 = planes
rt_sysscreen:
	movem.l d0-d2,rt_want(a4)
	bsr screen_close
	bsr.s rt_sysinit
	tst.l d0
	beq.s .bad
	move.l rt_want+8(a4),d0
	move.l d0,rt_depth(a4)
	move.l d0,rt_nplanes(a4)
	bsr rt_sysopen
	tst.l rt_sysscr(a4)
	beq.s .close
	moveq #1,d0
	rts
.close:	bsr screen_close
.bad:	moveq #0,d0
	rts

; the state of a screen that has no bitplanes of ours; d0 = 0: no memory
rt_sysinit:
	tst.b rt_palset(a4)
	bne.s .pal
	bsr rt_defpal
.pal:	moveq #8,d0
	moveq #0,d1
	bsr rt_alloc
	move.l d0,rt_planes(a4)		; only to say that there is a screen
	beq.s .bad
	moveq #0,d0
	move.l d0,rt_w(a4)
	move.l d0,rt_h(a4)
	move.l d0,rt_rowb(a4)
	move.l d0,rt_psize(a4)
	move.l d0,rt_lay(a4)
	move.l d0,rt_bobn(a4)
	move.b d0,rt_dual(a4)
	move.b d0,rt_mode(a4)
	moveq #1,d0
.bad:	rts

; the screen, the window, the font, the colours; rt_sysscr stays 0 if it does not work
rt_sysopen:
	move.l 4.w,a6
	lea rt_intname,a1
	moveq #0,d0
	jsr -552(a6)			; OpenLibrary
	move.l d0,rt_intui(a4)
	beq .no
	move.l d0,a6
	cmp.w #36,20(a6)
	bcs .old
; Kickstart 2.0: like the Workbench
	sub.l a0,a0
	jsr -510(a6)			; LockPubScreen
	tst.l d0
	beq .old
	move.l d0,a2
	lea rt_tags(a4),a3
	move.l #$80000028,(a3)+		; SA_Title
	lea rt_systitle(a4),a0
	move.l a0,(a3)+
	move.l #$8000002b,(a3)+		; SA_Font
	bsr rt_topazattr
	move.l a1,(a3)+
	move.l #$8000003a,(a3)+		; SA_Pens
	lea rt_syspens(pc),a0
	move.l a0,(a3)+
	moveq #0,d3
	move.w 12(a2),d3
	moveq #0,d4
	move.w 14(a2),d4
	moveq #0,d5
	move.b 189(a2),d5		; the depth in its BitMap
	move.l rt_gfx(a4),a6
	cmp.w #39,20(a6)
	bcs.s .v36
	move.l 88(a2),a0
	moveq #4,d1			; BMA_DEPTH
	jsr -960(a6)			; GetBitMapAttr
	move.l d0,d5
	cmp.l rt_want+8(a4),d5
	bcs.s .v36			; SA_LikeWorkbench would take its few colours too
	move.l #$80000047,(a3)+		; SA_LikeWorkbench
	moveq #1,d0
	move.l d0,(a3)+
	bra.s .size
.v36:	lea 44(a2),a0
	jsr -792(a6)			; GetVPModeID
	move.l #$80000032,(a3)+		; SA_DisplayID
	move.l d0,(a3)+
	bsr .depth
	move.l #$80000023,(a3)+
	move.l d3,(a3)+
	move.l #$80000024,(a3)+
	move.l d4,(a3)+
.size:	cmp.l rt_want(a4),d3		; at least what the program asked for
	bcc.s .wide
	move.l #$80000023,(a3)+		; SA_Width
	move.l rt_want(a4),(a3)+
.wide:	cmp.l rt_want+4(a4),d4
	bcc.s .high
	move.l #$80000024,(a3)+		; SA_Height
	move.l rt_want+4(a4),(a3)+
.high:	clr.l (a3)
	move.l rt_intui(a4),a6
	sub.l a0,a0
	lea rt_tags(a4),a1
	jsr -612(a6)			; OpenScreenTagList
	move.l d0,rt_sysscr(a4)
	sub.l a0,a0
	move.l a2,a1
	jsr -516(a6)			; UnlockPubScreen
	bra.s .open
.depth:	cmp.l rt_want+8(a4),d5
	bcc.s .deep
	move.l rt_want+8(a4),d5
.deep:	move.l #$80000025,(a3)+		; SA_Depth
	move.l d5,(a3)+
	rts
; Kickstart 1.x: the size that the program asked for
.old:	bsr .clear
	move.w rt_want+2(a4),4(a0)
	move.w rt_want+6(a4),6(a0)
	move.w rt_want+10(a4),8(a0)
	move.b #1,11(a0)
	cmp.w #640,4(a0)
	bcs.s .lo
	move.w #$8000,12(a0)		; HIRES
.lo:	move.w #15,14(a0)		; CUSTOMSCREEN
	bsr rt_topazattr
	move.l a1,16(a0)
	lea rt_systitle(a4),a1
	move.l a1,20(a0)
	move.l rt_intui(a4),a6
	jsr -198(a6)			; OpenScreen
	move.l d0,rt_sysscr(a4)
.open:	tst.l rt_sysscr(a4)
	beq .lib
	move.l rt_sysscr(a4),a2
	bsr .clear			; NewWindow: all that the title bar leaves
	moveq #1,d1
	add.b 30(a2),d1			; BarHeight
	move.w d1,2(a0)
	move.w 12(a2),4(a0)
	move.w 14(a2),d2
	sub.w d1,d2
	move.w d2,6(a0)
	move.b #1,9(a0)
	move.l #$508,10(a0)		; RAWKEY, MENUPICK, MOUSEBUTTONS
	move.l #$21900,d3		; BACKDROP, BORDERLESS, ACTIVATE, NOCAREREFRESH
	tst.l rt_menus(a4)
	bne.s .menus
	add.l #$10000,d3		; RMBTRAP
.menus:	move.l d3,14(a0)
	move.l a2,30(a0)
	move.w #15,46(a0)
	moveq #0,d1
	move.w 12(a2),d1
	move.l d1,rt_vw(a4)
	lsr.l #3,d1
	move.l d1,rt_cols(a4)
	ext.l d2
	move.l d2,rt_vh(a4)
	lsr.l #3,d2
	move.l d2,rt_rows(a4)
	clr.l rt_col(a4)
	clr.l rt_row(a4)
	move.l rt_intui(a4),a6
	jsr -204(a6)			; OpenWindow
	move.l d0,rt_syswin(a4)
	beq .scr
	move.l d0,a0
	move.l 50(a0),a1		; wd_RPort
	move.l a1,rt_sysrp(a4)
	moveq #0,d5
	bsr rt_menupen
	bsr.s rt_sysready
	moveq #0,d7
	bra.s .col
.scr:	move.l rt_sysscr(a4),a0
	clr.l rt_sysscr(a4)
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

; the window rt_syswin is open: its menus and letters, the input
rt_sysready:
	move.l rt_menus(a4),d0
	beq.s .nomenu
	move.l d0,a1
	move.l rt_syswin(a4),a0
	move.l rt_intui(a4),a6
	jsr -264(a6)			; SetMenuStrip
.nomenu:
	bsr rt_topazattr
	move.l a1,a0
	move.l rt_gfx(a4),a6
	jsr -72(a6)			; OpenFont
	move.l d0,rt_sysfont(a4)
	beq.s .nofont
	move.l d0,a0
	move.l rt_sysrp(a4),a1
	jsr -66(a6)			; SetFont
.nofont:
	bsr rt_input_on
	st rt_on(a4)
	rts
; dark on light, whatever the program's colours are: 0 is the background, 1 the ink
rt_syspens:	dc.w 0,1,1,1,0,1,0,0,1,0,1,0,-1

rt_sysclose:
	tst.l rt_wbwin(a4)
	beq.s .own
	bsr rt_wbclose
	bra.s .font
.own:	move.l rt_intui(a4),a6
	tst.l rt_menus(a4)
	beq.s .nomenu
	move.l rt_syswin(a4),a0
	jsr -54(a6)			; ClearMenuStrip
.nomenu:
	move.l rt_syswin(a4),a0
	clr.l rt_syswin(a4)
	jsr -72(a6)			; CloseWindow
	move.l rt_sysscr(a4),a0
	clr.l rt_sysscr(a4)
	jsr -66(a6)			; CloseScreen
.font:	move.l rt_sysfont(a4),d0
	beq.s .nofont
	move.l d0,a1
	move.l rt_gfx(a4),a6
	jsr -78(a6)			; CloseFont
.nofont:
	move.l rt_intui(a4),a1
	move.l 4.w,a6
	jmp -414(a6)			; CloseLibrary

; colour d0 of the system screen is d1 = $00RRGGBB
rt_syscol:
	tst.l rt_wbwin(a4)
	bne rt_wcolour
	move.l rt_sysscr(a4),a0
	lea 44(a0),a0			; its ViewPort
	and.l #255,d0
	move.l rt_gfx(a4),a6
	cmp.w #39,20(a6)
	bcs.s .old
	move.l d1,d3
	ror.l #8,d3			; blue in the high byte
	move.l d1,d2
	lsl.l #8,d2
	lsl.l #8,d2			; green
	lsl.l #8,d1			; red
	jmp -852(a6)			; SetRGB32
.old:	cmp.w #32,d0
	bcc.s .no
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
	jmp -288(a6)			; SetRGB4
.no:	rts

; ---- drawing with the graphics library ----

; pen d0 for the drawing that follows -> a6 = graphics, a1 = the RastPort
rt_syspen:
	bsr rt_pen
	move.l rt_gfx(a4),a6
	move.l rt_sysrp(a4),a1
	jsr -342(a6)			; SetAPen
	move.l rt_sysrp(a4),a1
	rts

; rectangle d0, d1, d2 x d3 in colour d4; keeps every register
rt_sysfill:
	movem.l d0-d7/a0-a6,-(sp)
	add.l d0,d2
	subq.l #1,d2
	add.l d1,d3
	subq.l #1,d3
	tst.l d0
	bpl.s .x0
	moveq #0,d0
.x0:	tst.l d1
	bpl.s .y0
	moveq #0,d1
.y0:	cmp.l rt_vw(a4),d2
	blt.s .x1
	move.l rt_vw(a4),d2
	subq.l #1,d2
.x1:	cmp.l rt_vh(a4),d3
	blt.s .y1
	move.l rt_vh(a4),d3
	subq.l #1,d3
.y1:	cmp.l d0,d2
	blt.s .no
	cmp.l d1,d3
	blt.s .no
	move.l d0,d5
	move.l d1,d6
	move.l d4,d0
	bsr.s rt_syspen
	move.l rt_wox(a4),d0
	move.l rt_woy(a4),d1
	add.l d0,d2
	add.l d1,d3
	add.l d5,d0
	add.l d6,d1
	jsr -306(a6)			; RectFill
.no:	movem.l (sp)+,d0-d7/a0-a6
	rts

; d0, d1 to d2, d3 in colour d4
rt_sysline:
	tst.l rt_wbwin(a4)
	beq.s .in
	cmp.l rt_vw(a4),d0		; a window has a border around it
	bcc rt_linesoft
	cmp.l rt_vw(a4),d2
	bcc rt_linesoft
	cmp.l rt_vh(a4),d1
	bcc rt_linesoft
	cmp.l rt_vh(a4),d3
	bcc rt_linesoft
.in:	add.l rt_wox(a4),d0
	add.l rt_woy(a4),d1
	add.l rt_wox(a4),d2
	add.l rt_woy(a4),d3
	move.l d0,d5
	move.l d1,d6
	move.l d4,d0
	bsr rt_syspen
	move.l d5,d0
	move.l d6,d1
	jsr -240(a6)			; Move
	move.l rt_sysrp(a4),a1
	move.l d2,d0
	move.l d3,d1
	jmp -246(a6)			; Draw

; rows of points from d0, d1 of them, up by d2
rt_sysscroll:
	move.l d2,d3
	beq.s .no
	bpl.s .pos
	neg.l d3
.pos:	cmp.l d1,d3
	bge.s .no
	move.l d0,d3			; top
	move.l d1,d5
	add.l d0,d5
	subq.l #1,d5			; bottom
	move.l d2,d6
	move.l rt_gfx(a4),a6
	move.l rt_sysrp(a4),a1
	moveq #0,d0
	bsr rt_pen
	jsr -348(a6)			; SetBPen
	move.l rt_sysrp(a4),a1
	moveq #0,d0
	move.l d6,d1
	move.l rt_wox(a4),d2
	move.l rt_vw(a4),d4
	add.l d2,d4
	subq.l #1,d4
	add.l rt_woy(a4),d3
	add.l rt_woy(a4),d5
	jmp -396(a6)			; ScrollRaster
.no:	rts

; one letter d0
rt_sysputc:
	lea rt_conv(a4),a0
	move.b d0,(a0)
	moveq #1,d7
; d7 letters from a0
rt_systext:
	move.l a0,a3
.next:	tst.l d7
	ble .done
	cmp.b #10,(a3)
	bne.s .put
	addq.l #1,a3
	subq.l #1,d7
.nl:	clr.l rt_col(a4)
	addq.l #1,rt_row(a4)
	bra.s .next
.put:	tst.l rt_row(a4)
	bmi .done
	move.l rt_cols(a4),d5
	sub.l rt_col(a4),d5
	ble.s .nl
	cmp.l rt_cols(a4),d5
	bgt .done			; left of the screen
	move.l rt_row(a4),d0
	cmp.l rt_rows(a4),d0
	bcs.s .rok
	; up by one row
	moveq #0,d0
	move.l rt_rows(a4),d1
	lsl.l #3,d1
	moveq #8,d2
	bsr rt_sysscroll
	moveq #0,d0
	move.l rt_rows(a4),d1
	subq.l #1,d1
	move.l d1,rt_row(a4)
	lsl.l #3,d1
	move.l rt_vw(a4),d2
	moveq #8,d3
	move.l rt_paper(a4),d4
	bpl.s .fill
	moveq #0,d4
.fill:	bsr rt_sysfill
.rok:	cmp.l d7,d5			; up to the end of the row, the line or the text
	ble.s .fits
	move.l d7,d5
.fits:	moveq #0,d6
.find:	cmp.b #10,0(a3,d6.l)
	beq.s .run
	addq.l #1,d6
	cmp.l d5,d6
	bne.s .find
.run:	move.l rt_ink(a4),d0
	bsr rt_syspen
	moveq #0,d0			; JAM1
	move.l rt_paper(a4),d2
	bmi.s .mode
	moveq #1,d0			; JAM2
.mode:	jsr -354(a6)			; SetDrMd
	move.l d2,d0
	bmi.s .place
	bsr rt_pen
	move.l rt_sysrp(a4),a1
	jsr -348(a6)			; SetBPen
.place:	move.l rt_sysrp(a4),a1
	move.l rt_col(a4),d0
	lsl.l #3,d0
	move.l rt_row(a4),d1
	lsl.l #3,d1
	addq.l #6,d1			; the baseline
	add.l rt_wox(a4),d0
	add.l rt_woy(a4),d1
	jsr -240(a6)			; Move
	move.l rt_sysrp(a4),a1
	move.l a3,a0
	move.l d6,d0
	jsr -60(a6)			; Text
	add.l d6,rt_col(a4)
	add.l d6,a3
	sub.l d6,d7
	bra .next
.done:	rts

; ---- input: the messages of the window go the way of the input events ----

rt_poll:
	tst.l rt_syswin(a4)
	beq .no
	bsr rt_gdraw
	moveq #0,d5
.next:	move.l 4.w,a6
	move.l rt_syswin(a4),a0
	move.l 86(a0),a0		; wd_UserPort
	tst.l rt_gtlib(a4)
	beq.s .plain
	move.l rt_gtlib(a4),a6
	jsr -72(a6)			; GT_GetIMsg
	bra.s .got
.plain:	jsr -372(a6)			; GetMsg
.got:
	tst.l d0
	beq .done
	move.l d0,a1
	move.l 20(a1),d2		; im_Class
	move.l 24(a1),d3		; code and qualifier
	move.l 28(a1),d4		; im_IAddress
	cmp.l #8,d2
	bne.s .reply
	moveq #1,d5			; the place counts where the button went down
	move.w 32(a1),d0
	move.w 34(a1),d1
	bsr .place
.reply:	tst.l rt_gtlib(a4)
	beq.s .rplain
	jsr -78(a6)			; GT_ReplyIMsg
	bra.s .replied
.rplain:
	jsr -378(a6)			; ReplyMsg
.replied:
	cmp.l #$100,d2
	beq.s .menu
	move.l d2,d0
	and.l #$408,d0
	bne.s .input
	bsr rt_wmessage
	bra .next
.input:
	lea rt_event(a4),a0
	clr.l (a0)
	clr.l 10(a0)
	move.w #$0100,4(a0)		; a key
	cmp.l #8,d2
	bne.s .key
	move.w #$0200,4(a0)		; a mouse button
.key:	move.l d3,6(a0)
	move.l a4,a1
	bsr rt_handler
	bra .next
.menu:	move.l d3,d0
	swap d0
	cmp.w #-1,d0			; nothing was chosen
	beq .next
	move.l rt_menus(a4),a0
	move.l rt_intui(a4),a6
	jsr -144(a6)			; ItemAddress
	tst.l d0
	beq .next
	move.l d0,a0
	move.l 36(a0),d0
	bsr rt_event_put
	bra .next
.done:	tst.w d5
	bne.s .no
	move.l rt_syswin(a4),a0
	move.w 14(a0),d0
	move.w 12(a0),d1
.place:	ext.l d0
	sub.l rt_wox(a4),d0
	bpl.s .x0
	moveq #0,d0
.x0:	cmp.l rt_vw(a4),d0
	blt.s .x1
	move.l rt_vw(a4),d0
	subq.l #1,d0
.x1:	move.l d0,rt_mx(a4)
	ext.l d1
	sub.l rt_woy(a4),d1
	bpl.s .y0
	moveq #0,d1
.y0:	cmp.l rt_vh(a4),d1
	blt.s .y1
	move.l rt_vh(a4),d1
	subq.l #1,d1
.y1:	move.l d1,rt_my(a4)
.no:	rts
