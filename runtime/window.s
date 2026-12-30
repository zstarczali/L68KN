; L68KN runtime: programs for the Workbench.
;
; open_window() opens a window on the screen of the Workbench. It is a system screen for the
; rest of the library (rt_sysscr is not 0), only that everything is drawn behind the
; window's borders (rt_wox, rt_woy), that the colours are pens shared with the other
; programs (rt_wpen) and that the screen is not ours. Buttons and the like come from
; gadtools.library (Kickstart 2.0); inkey() returns their numbers.

	var rt_wbwin,4			; not 0: rt_syswin is a window on the Workbench
	var rt_wox,4			; the borders on the left and above
	var rt_woy,4
	var rt_wtitle,84
	var rt_wsize,16			; the smallest and the biggest size, 0: it stays as it is
	var rt_wpen,512			; for each colour: 0 not known, 1 found, 2 obtained; the pen
	var rt_wev,64			; what inkey() has to return: 16 longs
	var rt_wevin,4
	var rt_wevout,4
	var rt_wasked,1			; the program asks for events: it does not wait at its end
	var rt_gdirty,1			; the gadgets have to be drawn
	var rt_gtlib,4
	var rt_gvis,4			; VisualInfo
	var rt_glist,4			; the gadgets of the window
	var rt_glast,4
	var rt_gheight,4
	var rt_grec,4			; our records of them
	var rt_gid,4
	var rt_ng,32			; NewGadget
	var rt_wtags,120
	var rt_es,20			; EasyStruct
	var rt_iconlib,4
	var rt_dlg,4			; the window behind an open dialog, as it was: DNEXT and so on
	var rt_dlgonly,1		; open_dialog() was called without a window

; a record: next, gadget, number, kind, value, text or labels, pointers to labels, how many, id, List
GNEXT	equ 0
GGAD	equ 4
GNUM	equ 8
GKIND	equ 12
GVAL	equ 16
GTEXT	equ 20
GLABS	equ 24
GCOUNT	equ 28
GID	equ 32
GHID	equ 36				; the list is not shown at the moment
GLIST	equ 40				; 14 bytes
GSIZE	equ 56

; what is kept of the window behind a dialog
DNEXT	equ 0
DWIN	equ 4				; 14 longs
DTITLE	equ 60
DSIZES	equ 144
DEVENTS	equ 160				; the queue, its two ends
DREQ	equ 232				; a Requester without a picture: it blocks the window
DREQON	equ 344
DGREC	equ 348
DSIZE	equ 352

	const WINDOW_CLOSE,400
	const WINDOW_SIZE,401

	export window_sizes,(llll)v	; the next window can be made smaller and bigger: from width, height to width, height
window_sizes:
	lea rt_wsize(a4),a0
	move.l 16(sp),(a0)+
	move.l 12(sp),(a0)+
	move.l 8(sp),(a0)+
	move.l 4(sp),(a0)
	rts

	export window_title,(s)v
window_title:
	move.l 4(sp),a0
	bsr.s rt_settitle
	tst.l rt_wbwin(a4)
	beq.s .no
	move.l rt_syswin(a4),a0
	lea rt_wtitle(a4),a1
	moveq #-1,d0
	move.l d0,a2
	move.l rt_intui(a4),a6
	jmp -276(a6)			; SetWindowTitles
.no:	rts
rt_settitle:
	lea rt_wtitle(a4),a1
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

	export open_window,(sll)b		; a window on the Workbench: title, width and height inside its borders
open_window:
	move.l 8(sp),rt_want(a4)
	move.l 4(sp),rt_want+4(a4)
	bsr screen_close
	move.l 12(sp),a0
	bsr.s rt_settitle
	bsr rt_sysinit
	tst.l d0
	beq .bad
	moveq #8,d0
	move.l d0,rt_depth(a4)
	move.l d0,rt_nplanes(a4)
	moveq #0,d0
	move.l d0,rt_wevin(a4)
	move.l d0,rt_wevout(a4)
	move.l d0,rt_mclick(a4)
	move.l d0,rt_mbut(a4)
	move.b d0,rt_wasked(a4)
	lea rt_wpen(a4),a0
	moveq #127,d1
.cp:	move.l d0,(a0)+
	dbra d1,.cp
	lea rt_wpen(a4),a0		; for Kickstart 1.x: 0 to 3 are its four colours
	move.l #$01000101,(a0)+
	move.l #$01020103,(a0)
	moveq #0,d5			; the pen of texts in menus
	move.l 4.w,a6
	lea rt_intname,a1
	moveq #0,d0
	jsr -552(a6)			; OpenLibrary
	move.l d0,rt_intui(a4)
	beq .close
	move.l d0,a6
	cmp.w #36,20(a6)
	bcs .old
	sub.l a0,a0
	jsr -510(a6)			; LockPubScreen
	tst.l d0
	beq .lib
	move.l d0,a2
	move.l a2,a0
	jsr -690(a6)			; GetScreenDrawInfo
	tst.l d0
	beq.s .nodri
	move.l d0,a1
	move.l 4(a1),a0			; dri_Pens
	lea rt_wpen(a4),a3
	move.b 15(a0),1(a3)		; BACKGROUNDPEN
	move.b 5(a0),3(a3)		; TEXTPEN
	move.b 7(a0),5(a3)		; SHINEPEN
	move.b 11(a0),7(a3)		; FILLPEN
	cmp.w #39,20(a6)
	bcs.s .pens
	move.w 18(a0),d5		; BARDETAILPEN
.pens:	move.l a2,a0
	jsr -696(a6)			; FreeScreenDrawInfo
.nodri:	bsr rt_wopen
	sub.l a0,a0
	move.l a2,a1
	jsr -516(a6)			; UnlockPubScreen: the window holds it
	bra .opened
; Kickstart 1.x
.old:	jsr -210(a6)			; OpenWorkBench
	tst.l d0
	beq .lib
	move.l d0,a2
	bsr rt_wopenold
.opened:
	tst.l d7
	beq .lib
	move.l d7,rt_syswin(a4)
	move.l d7,rt_wbwin(a4)
	move.l d7,a3
	move.l 46(a3),rt_sysscr(a4)
	move.l 50(a3),rt_sysrp(a4)
	bsr rt_wsized
	clr.l rt_col(a4)
	clr.l rt_row(a4)
	move.l rt_task(a4),a0
	move.l rt_oldwin(a4),184(a0)	; requesters of the system may be seen
	tst.l rt_wsize(a4)
	beq.s .nolim
	movem.l rt_wsize(a4),d0-d3
	moveq #0,d4
	move.b 54(a3),d4
	add.l d4,d0
	add.l d4,d2
	move.b 56(a3),d4
	add.l d4,d0
	add.l d4,d2
	move.b 55(a3),d4
	add.l d4,d1
	add.l d4,d3
	move.b 57(a3),d4
	add.l d4,d1
	add.l d4,d3
	move.l a3,a0
	move.l rt_intui(a4),a6
	jsr -318(a6)			; WindowLimits
.nolim:	bsr rt_menupen
	bsr rt_sysready
	moveq #1,d0
	rts
.lib:	move.l rt_intui(a4),a1
	move.l 4.w,a6
	jsr -414(a6)			; CloseLibrary
.close:	bsr screen_close
.bad:	moveq #0,d0
	rts

; open the window with the size rt_want on the screen a2 -> d7; a6 = intuition.library
rt_wopen:
	lea rt_wtags(a4),a3
	move.l #$8000006b,(a3)+		; WA_Flags
	bsr rt_wflags
	move.l d0,(a3)+
	move.l #$8000006a,(a3)+		; WA_IDCMP
	move.l #$75a,(a3)+
	move.l #$8000006e,(a3)+		; WA_Title
	lea rt_wtitle(a4),a0
	move.l a0,(a3)+
	move.l #$80000076,(a3)+		; WA_InnerWidth
	move.l rt_want(a4),(a3)+
	move.l #$80000077,(a3)+		; WA_InnerHeight
	move.l rt_want+4(a4),(a3)+
	move.l #$80000079,(a3)+		; WA_PubScreen
	move.l a2,(a3)+
	move.l #$80000090,(a3)+		; WA_AutoAdjust
	move.l a2,(a3)+
	move.l #$80000093,(a3)+		; WA_NewLookMenus
	move.l a2,(a3)+
	bsr rt_wplace
	move.l #$80000064,(a3)+		; WA_Left
	move.l d0,(a3)+
	move.l #$80000065,(a3)+		; WA_Top
	move.l d1,(a3)+
	clr.l (a3)
	sub.l a0,a0
	lea rt_wtags(a4),a1
	jsr -606(a6)			; OpenWindowTagList
	move.l d0,d7
	rts

; the same for Kickstart 1.x, borders of 4 and 11 points
rt_wopenold:
	lea rt_new(a4),a0
	moveq #11,d0
.c:	clr.l (a0)+
	dbra d0,.c
	lea rt_new(a4),a3
	move.l rt_want(a4),d0
	addq.l #8,d0
	move.w 12(a2),d1
	cmp.w d1,d0
	bls.s .wok
	move.w d1,d0
.wok:	move.w d0,4(a3)
	move.l rt_want+4(a4),d0
	add.w #13,d0
	tst.l rt_wsize(a4)
	beq.s .nosize
	addq.w #8,d0
.nosize:
	move.w 14(a2),d1
	cmp.w d1,d0
	bls.s .hok
	move.w d1,d0
.hok:	move.w d0,6(a3)
	bsr rt_wplace
	move.w 12(a2),d2		; it has to fit there
	sub.w 4(a3),d2
	cmp.w d2,d0
	bls.s .left
	move.w d2,d0
.left:	move.w d0,(a3)
	move.w 14(a2),d2
	sub.w 6(a3),d2
	cmp.w d2,d1
	bls.s .top
	move.w d2,d1
.top:	move.w d1,2(a3)
	move.b #1,9(a3)
	move.l #$75a,10(a3)
	bsr rt_wflags
	move.l d0,14(a3)
	lea rt_wtitle(a4),a0
	move.l a0,26(a3)
	move.w #1,46(a3)		; WBENCHSCREEN
	move.l a3,a0
	jsr -204(a6)			; OpenWindow
	move.l d0,d7
	rts

rt_wflags:
	move.l #$2100e,d0		; close, move, front and back, ACTIVATE, NOCAREREFRESH
	tst.l rt_wsize(a4)
	beq.s .fix
	or.w #$21,d0			; SIZEGADGET, SIZEBBOTTOM
.fix:	tst.l rt_dlg(a4)
	bne.s .none
	tst.l rt_menus(a4)
	bne.s .menus
.none:	or.l #$10000,d0			; RMBTRAP
.menus:	rts

; d0, d1 = the place of a window on the screen a2: in its middle, a dialog in the middle of the window behind it
rt_wplace:
	moveq #0,d0
	move.w 12(a2),d0
	moveq #0,d1
	move.w 14(a2),d1
	sub.l a0,a0
	move.l rt_dlg(a4),d2
	beq.s .size
	move.l d2,a0
	move.l DWIN(a0),a0
	move.w 8(a0),d0
	move.w 10(a0),d1
.size:	sub.l rt_want(a4),d0
	asr.l #1,d0
	sub.l rt_want+4(a4),d1
	asr.l #1,d1
	tst.l d2
	beq.s .low
	move.w 4(a0),d2
	ext.l d2
	add.l d2,d0
	move.w 6(a0),d2
	ext.l d2
	add.l d2,d1
.low:	tst.l d0
	bpl.s .x
	moveq #0,d0
.x:	tst.l d1
	bpl.s .y
	moveq #0,d1
.y:	rts

; ---- a window in front of the window ----

	export open_dialog,(sll)b	; a small window in front of the other, which waits until it is closed
open_dialog:
	tst.l rt_wbwin(a4)
	bne.s .front
	tst.b rt_on(a4)			; a screen of our own?
	bne .bad
	move.l 12(sp),-(sp)		; there is no window: it is one
	move.l 12(sp),-(sp)
	move.l 12(sp),-(sp)
	bsr open_window
	lea 12(sp),sp
	move.b d0,rt_dlgonly(a4)
	rts
.front:	bsr rt_gdraw
	move.l #DSIZE,d0
	moveq #0,d1
	bsr rt_alloc
	tst.l d0
	beq .bad
	move.l d0,a3
	bsr rt_dkeep
	move.l rt_dlg(a4),(a3)
	move.l a3,rt_dlg(a4)
	lea DTITLE(a3),a1		; its title needs a place of its own
	bsr rt_dtitle
	move.l 8(sp),rt_want(a4)
	move.l 4(sp),rt_want+4(a4)
	move.l 12(sp),a0
	bsr rt_settitle
	clr.l rt_wsize(a4)
	move.l rt_sysscr(a4),a2
	move.l rt_intui(a4),a6
	cmp.w #36,20(a6)
	bcs.s .old
	bsr rt_wopen
	bra.s .open
.old:	bsr rt_wopenold
.open:	move.l rt_dlg(a4),a3
	tst.l d7
	beq .failed
	move.l rt_intui(a4),a6
	cmp.w #36,20(a6)
	bcs.s .free			; 1.x: what happens in the other is thrown away later
	lea DREQ(a3),a0
	move.l DWIN(a3),a1
	jsr -240(a6)			; Request
	move.l d0,DREQON(a3)
	cmp.w #39,20(a6)
	bcs.s .free
	lea rt_busy(pc),a1
	move.l DWIN(a3),a0
	jsr -816(a6)			; SetWindowPointerA
.free:	move.l d7,rt_syswin(a4)
	move.l d7,rt_wbwin(a4)
	move.l d7,a3
	move.l 50(a3),rt_sysrp(a4)
	bsr rt_wsized
	moveq #0,d0
	move.l d0,rt_col(a4)
	move.l d0,rt_row(a4)
	move.l d0,rt_glist(a4)
	move.l d0,rt_glast(a4)
	move.l d0,rt_grec(a4)
	move.b d0,rt_gdirty(a4)
	move.l d0,rt_wevin(a4)
	move.l d0,rt_wevout(a4)
	move.l d0,rt_mclick(a4)
	move.l d0,rt_mbut(a4)
	move.l rt_sysfont(a4),d0
	beq.s .nofont
	move.l d0,a0
	move.l rt_sysrp(a4),a1
	move.l rt_gfx(a4),a6
	jsr -66(a6)			; SetFont
.nofont:
	moveq #1,d0
	rts
.failed:
	bsr rt_dback
.bad:	moveq #0,d0
	rts
rt_busy:	dc.l $80000098,1,0	; WA_BusyPointer
rt_idle0:	dc.l 0

; the title of the window is now the text at a1
rt_dtitle:
	move.l rt_syswin(a4),a0
	moveq #-1,d0
	move.l d0,a2
	move.l rt_intui(a4),a6
	jmp -276(a6)			; SetWindowTitles

; keep the window in the block a3
rt_dkeep:
	lea DWIN(a3),a1
	move.l rt_syswin(a4),(a1)+
	move.l rt_sysrp(a4),(a1)+
	move.l rt_wox(a4),(a1)+
	move.l rt_woy(a4),(a1)+
	move.l rt_vw(a4),(a1)+
	move.l rt_vh(a4),(a1)+
	move.l rt_cols(a4),(a1)+
	move.l rt_rows(a4),(a1)+
	move.l rt_col(a4),(a1)+
	move.l rt_row(a4),(a1)+
	move.l rt_ink(a4),(a1)+
	move.l rt_paper(a4),(a1)+
	move.l rt_glist(a4),(a1)+
	move.l rt_glast(a4),(a1)+
	lea rt_wtitle(a4),a0
	moveq #20,d0
.t:	move.l (a0)+,(a1)+
	dbra d0,.t
	lea rt_wsize(a4),a0
	moveq #3,d0
.s:	move.l (a0)+,(a1)+
	dbra d0,.s
	lea rt_wev(a4),a0
	moveq #15,d0
.e:	move.l (a0)+,(a1)+
	dbra d0,.e
	move.l rt_wevin(a4),(a1)+
	move.l rt_wevout(a4),(a1)
	move.l rt_grec(a4),DGREC(a3)
	rts

; the window of the block rt_dlg is the one of the program again
rt_dback:
	move.l rt_dlg(a4),a3
	move.l (a3),rt_dlg(a4)
	lea DWIN(a3),a1
	move.l (a1),rt_wbwin(a4)
	move.l (a1)+,rt_syswin(a4)
	move.l (a1)+,rt_sysrp(a4)
	move.l (a1)+,rt_wox(a4)
	move.l (a1)+,rt_woy(a4)
	move.l (a1)+,rt_vw(a4)
	move.l (a1)+,rt_vh(a4)
	move.l (a1)+,rt_cols(a4)
	move.l (a1)+,rt_rows(a4)
	move.l (a1)+,rt_col(a4)
	move.l (a1)+,rt_row(a4)
	move.l (a1)+,rt_ink(a4)
	move.l (a1)+,rt_paper(a4)
	move.l (a1)+,rt_glist(a4)
	move.l (a1)+,rt_glast(a4)
	lea rt_wtitle(a4),a0
	moveq #20,d0
.t:	move.l (a1)+,(a0)+
	dbra d0,.t
	lea rt_wsize(a4),a0
	moveq #3,d0
.s:	move.l (a1)+,(a0)+
	dbra d0,.s
	lea rt_wev(a4),a0
	moveq #15,d0
.e:	move.l (a1)+,(a0)+
	dbra d0,.e
	move.l (a1)+,rt_wevin(a4)
	move.l (a1),rt_wevout(a4)
	move.l DGREC(a3),rt_grec(a4)
	clr.b rt_gdirty(a4)
	lea rt_wtitle(a4),a1
	bsr rt_dtitle
	move.l a3,d0
	bra rt_free

	export close_dialog,()v		; the window behind it goes on, with all that is in it
close_dialog:
	tst.l rt_dlg(a4)
	bne.s .front
	tst.b rt_dlgonly(a4)
	beq.s .no
	clr.b rt_dlgonly(a4)
	bra screen_close
.no:	rts
.front:	bsr rt_gremove
	move.l rt_intui(a4),a6
	move.l rt_syswin(a4),a0
	jsr -72(a6)			; CloseWindow
	moveq #0,d0
	move.l d0,rt_mclick(a4)
	move.l d0,rt_mbut(a4)
	move.l rt_dlg(a4),a3
	move.l DWIN(a3),a0
	tst.l DREQON(a3)
	beq.s .noreq
	lea DREQ(a3),a0
	move.l DWIN(a3),a1
	jsr -120(a6)			; EndRequest
.noreq:	cmp.w #39,20(a6)
	bcs.s .nobusy
	move.l DWIN(a3),a0
	lea rt_idle0(pc),a1
	jsr -816(a6)			; SetWindowPointerA: the user's pointer
.nobusy:
	move.l DWIN(a3),a0
	jsr -450(a6)			; ActivateWindow
	bsr rt_dback
	bsr rt_wdrain			; what the user did there meanwhile
	move.l rt_syswin(a4),a3		; only its size counts
	move.l rt_vw(a4),d4
	move.l rt_vh(a4),d5
	bsr rt_wsized
	cmp.l rt_vw(a4),d4
	bne rt_wresized
	cmp.l rt_vh(a4),d5
	bne rt_wresized
	rts

; throw the messages of the window away
rt_wdrain:
	move.l rt_syswin(a4),a0
	move.l 86(a0),a0
	move.l 4.w,a6
	tst.l rt_gtlib(a4)
	beq.s .plain
	move.l rt_gtlib(a4),a6
	jsr -72(a6)			; GT_GetIMsg
	tst.l d0
	beq.s .no
	move.l d0,a1
	jsr -78(a6)			; GT_ReplyIMsg
	bra.s rt_wdrain
.plain:	jsr -372(a6)			; GetMsg
	tst.l d0
	beq.s .no
	move.l d0,a1
	jsr -378(a6)			; ReplyMsg
	bra.s rt_wdrain
.no:	rts

; the texts in the menus get the pen d5
rt_menupen:
	move.l rt_menus(a4),d0
.m:	beq.s .done
	move.l d0,a0
	move.l 18(a0),d1
.i:	beq.s .next
	move.l d1,a1
	move.b d5,40(a1)
	move.l (a1),d1
	bra.s .i
.next:	move.l (a0),d0
	bra.s .m
.done:	rts

; the borders and the room inside, a3 = the window
rt_wsized:
	moveq #0,d0
	move.b 54(a3),d0
	move.l d0,rt_wox(a4)
	moveq #0,d2
	move.b 56(a3),d2
	add.l d0,d2
	moveq #0,d1
	move.b 55(a3),d1
	move.l d1,rt_woy(a4)
	moveq #0,d3
	move.b 57(a3),d3
	add.l d1,d3
	moveq #0,d0
	move.w 8(a3),d0
	sub.l d2,d0
	move.l d0,rt_vw(a4)
	lsr.l #3,d0
	move.l d0,rt_cols(a4)
	moveq #0,d0
	move.w 10(a3),d0
	sub.l d3,d0
	move.l d0,rt_vh(a4)
	lsr.l #3,d0
	move.l d0,rt_rows(a4)
	rts

; the part of rt_sysclose for a window on the Workbench
rt_wbclose:
	clr.b rt_dlgonly(a4)
.dlg:	tst.l rt_dlg(a4)
	beq.s .main
	bsr close_dialog
	bra.s .dlg
.main:
	bsr rt_glose
	bsr rt_wfreepens
	move.l rt_task(a4),a0
	moveq #-1,d0
	move.l d0,184(a0)
	move.l rt_intui(a4),a6
	tst.l rt_menus(a4)
	beq.s .nomenu
	move.l rt_syswin(a4),a0
	jsr -54(a6)			; ClearMenuStrip
.nomenu:
	move.l rt_syswin(a4),a0
	clr.l rt_syswin(a4)
	clr.l rt_wbwin(a4)
	clr.l rt_wox(a4)
	clr.l rt_woy(a4)
	clr.l rt_sysscr(a4)
	jmp -72(a6)			; CloseWindow

; ---- colours ----

; d0 = a colour of the program -> d0 = the pen; keeps the rest
rt_pen:	tst.l rt_wbwin(a4)
	bne.s .win
	rts
.win:	movem.l d1-d7/a0-a3/a6,-(sp)
	and.l #255,d0
	move.w d0,d7
	add.w d0,d0
	lea rt_wpen(a4),a2
	add.w d0,a2
	tst.b (a2)
	bne .known
	add.w d0,d0
	lea rt_pal(a4),a0
	move.l 0(a0,d0.w),d6		; $00RRGGBB
	move.l rt_sysscr(a4),a3
	move.l rt_gfx(a4),a6
	cmp.w #39,20(a6)
	bcs.s .near
	move.l d6,d3
	ror.l #8,d3			; blue in the high byte
	move.l d6,d2
	lsl.l #8,d2
	lsl.l #8,d2			; green
	move.l d6,d1
	lsl.l #8,d1			; red
	move.l 48(a3),a0		; the ColorMap of its ViewPort
	sub.l a1,a1
	jsr -840(a6)			; ObtainBestPenA
	move.b #2,(a2)
	move.b d0,1(a2)
	addq.l #1,d0
	bne.s .known
; the pen with the nearest colour
.near:	move.b #1,(a2)
	moveq #127,d5			; the best distance
	moveq #1,d4
	moveq #0,d0
	move.b 189(a3),d0
	lsl.w d0,d4
	cmp.w #32,d4
	bls.s .n
	moveq #32,d4
.n:	subq.w #1,d4
	bmi.s .known
	move.l 48(a3),a0
	moveq #0,d0
	move.w d4,d0
	jsr -582(a6)			; GetRGB4
	move.l d6,d3
	lsr.l #4,d3
	bsr.s .dist
	move.w d1,d2
	lsr.l #8,d3
	lsr.w #4,d0
	bsr.s .dist
	add.w d1,d2
	lsr.l #8,d3
	lsr.w #4,d0
	bsr.s .dist
	add.w d1,d2
	cmp.w d5,d2
	bcc.s .n
	move.w d2,d5
	move.b d4,1(a2)
	bra.s .n
.dist:	moveq #15,d1
	and.w d0,d1
	move.w d3,d7
	and.w #15,d7
	sub.w d7,d1
	bpl.s .plus
	neg.w d1
.plus:	rts
.known:	moveq #0,d0
	move.b 1(a2),d0
	movem.l (sp)+,d1-d7/a0-a3/a6
	rts

; colour d0 of the window has changed
rt_wcolour:
	and.w #255,d0
	add.w d0,d0
	move.l a2,-(sp)			; image_palette needs it
	lea rt_wpen(a4),a2
	add.w d0,a2
	bsr.s rt_wforget
	move.l (sp)+,a2
	rts
; forget the pen at a2
rt_wforget:
	cmp.b #2,(a2)
	bne.s .no
	move.l rt_sysscr(a4),a0
	move.l 48(a0),a0
	moveq #0,d0
	move.b 1(a2),d0
	move.l rt_gfx(a4),a6
	jsr -948(a6)			; ReleasePen
.no:	clr.b (a2)
	rts

rt_wfreepens:
	lea rt_wpen(a4),a2
	move.w #255,d7
.l:	bsr.s rt_wforget
	addq.l #2,a2
	dbra d7,.l
	rts

; the colour of the point d0, d1 -> d0
rt_syspoint:
	cmp.l rt_vw(a4),d0
	bcc.s .no
	cmp.l rt_vh(a4),d1
	bcc.s .no
	add.l rt_wox(a4),d0
	add.l rt_woy(a4),d1
	move.l rt_sysrp(a4),a1
	move.l rt_gfx(a4),a6
	jsr -318(a6)			; ReadPixel
	tst.l rt_wbwin(a4)
	beq.s .out
	lea rt_wpen(a4),a0
	moveq #0,d1
.l:	tst.b (a0)+
	beq.s .nx
	cmp.b (a0),d0
	beq.s .found
.nx:	addq.l #1,a0
	addq.w #1,d1
	cmp.w #256,d1
	bne.s .l
	rts
.found:	move.l d1,d0
.out:	rts
.no:	moveq #0,d0
	rts

; ---- pictures on screens of the system: runs of points ----
; a2 = picture, rt_im = the rectangle, d0 = flips
rt_sysimage:
	lea rt_im(a4),a3
	move.l d0,IMF(a3)
	; clip to the picture; what is outside the window rt_sysfill leaves away
	move.l IMSX(a3),d0
	bpl.s .sx
	add.l d0,IMW(a3)
	sub.l d0,IMX(a3)
	clr.l IMSX(a3)
.sx:	move.l IMSY(a3),d0
	bpl.s .sy
	add.l d0,IMH(a3)
	sub.l d0,IMY(a3)
	clr.l IMSY(a3)
.sy:	moveq #0,d0
	move.w (a2),d0
	sub.l IMSX(a3),d0
	cmp.l IMW(a3),d0
	bge.s .w
	move.l d0,IMW(a3)
.w:	moveq #0,d0
	move.w 2(a2),d0
	sub.l IMSY(a3),d0
	cmp.l IMH(a3),d0
	bge.s .h
	move.l d0,IMH(a3)
.h:	tst.l IMW(a3)
	ble .no
	moveq #0,d7			; the row
.row:	cmp.l IMH(a3),d7
	bge .no
	move.l d7,d0
	btst #1,IMF+3(a3)
	beq.s .down
	move.l IMH(a3),d0
	subq.l #1,d0
	sub.l d7,d0
.down:	add.l IMSY(a3),d0
	mulu 6(a2),d0			; bytes of a row
	moveq #0,d1
	move.w 8(a2),d1
	lsl.l #2,d1
	lea 12(a2),a1
	add.l d1,a1
	add.l d0,a1			; this row in the first bitplane
	moveq #0,d6			; the column
	moveq #-1,d4			; the colour of the run
	moveq #0,d5			; where it began
.col:	moveq #-1,d3
	cmp.l IMW(a3),d6
	beq.s .diff
	bsr.s .pixel
.diff:	cmp.l d3,d4
	beq.s .same
	tst.l d4
	bmi.s .begin
	movem.l d2/d3,-(sp)
	move.l IMX(a3),d0
	add.l d5,d0
	move.l IMY(a3),d1
	add.l d7,d1
	move.l d6,d2
	sub.l d5,d2
	moveq #1,d3
	bsr rt_sysfill
	movem.l (sp)+,d2/d3
.begin:	move.l d3,d4
	move.l d6,d5
.same:	addq.l #1,d6
	cmp.l IMW(a3),d6
	ble.s .col
	addq.l #1,d7
	bra.s .row
.no:	moveq #0,d0
	rts
; column d6 of the row at a1 -> d3 = its colour, -1: transparent
.pixel:	move.l d6,d0
	btst #0,IMF+3(a3)
	beq.s .right
	move.l IMW(a3),d0
	subq.l #1,d0
	sub.l d6,d0
.right:	add.l IMSX(a3),d0
	move.w d0,d1
	not.w d1			; the bit, modulo 8
	lsr.l #3,d0
	lea 0(a1,d0.l),a0
	moveq #0,d3
	move.w 6(a2),d0
	mulu 2(a2),d0			; the size of a plane
	moveq #0,d2
.pl:	btst d1,(a0)
	beq.s .z
	bset d2,d3
.z:	add.l d0,a0
	addq.w #1,d2
	cmp.w 4(a2),d2
	bne.s .pl
	btst d1,(a0)			; the mask
	bne.s .solid
	moveq #-1,d3
.solid:	rts

	export text_at_pixel,(lls)v	; x, y of the left top corner, the letters; the paper stays
text_at_pixel:
	bsr rt_need_screen
	move.l 4(sp),a3
	moveq #0,d5
	move.b (a3)+,d5
	beq .no
	move.l 12(sp),d3		; x
	move.l 8(sp),d4			; y
	tst.l rt_sysscr(a4)
	beq.s .own
	tst.l d3
	bmi .no
	tst.l d4
	bmi .no
	move.l rt_vh(a4),d0
	subq.l #8,d0
	cmp.l d0,d4
	bgt .no
	move.l rt_vw(a4),d0		; whole letters that fit
	sub.l d3,d0
	asr.l #3,d0
	ble .no
	cmp.l d0,d5
	ble.s .fits
	move.l d0,d5
.fits:	move.l rt_ink(a4),d0
	bsr rt_syspen
	moveq #0,d0			; JAM1
	jsr -354(a6)			; SetDrMd
	move.l rt_sysrp(a4),a1
	move.l d3,d0
	add.l rt_wox(a4),d0
	move.l d4,d1
	addq.l #6,d1
	add.l rt_woy(a4),d1
	jsr -240(a6)			; Move
	move.l rt_sysrp(a4),a1
	move.l a3,a0
	move.l d5,d0
	jmp -60(a6)			; Text
.own:	subq.w #1,d5
.char:	moveq #0,d0
	move.b (a3)+,d0
	sub.w #32,d0
	cmp.w #95,d0
	bls.s .gok
	moveq #95,d0
.gok:	lsl.w #3,d0
	lea rt_font,a2
	add.w d0,a2
	swap d5
	clr.w d5			; the row
.row:	moveq #7,d0
.bit:	btst d0,(a2)
	beq.s .clear
	move.w d0,-(sp)
	neg.w d0
	addq.w #7,d0
	ext.l d0
	add.l d3,d0
	moveq #0,d1
	move.w d5,d1
	add.l d4,d1
	move.l rt_ink(a4),d2
	bsr rt_plot
	move.w (sp)+,d0
.clear:	dbra d0,.bit
	addq.l #1,a2
	addq.w #1,d5
	cmp.w #8,d5
	bne.s .row
	swap d5
	addq.l #8,d3
	dbra d5,.char
.no:	rts

; ---- events ----

; d0 = what inkey() returns next; keeps d2-d7, a1-a3
rt_event_put:
	move.l rt_wevin(a4),d1
	addq.l #4,d1
	and.w #63,d1
	cmp.l rt_wevout(a4),d1
	beq.s .full
	lea rt_wev(a4),a0
	add.l rt_wevin(a4),a0
	move.l d0,(a0)
	move.l d1,rt_wevin(a4)
.full:	rts
; -> d0 = an event or 0, with the flags
rt_event_get:
	moveq #0,d0
	move.l rt_wevout(a4),d1
	cmp.l rt_wevin(a4),d1
	beq.s .no
	lea rt_wev(a4),a0
	move.l 0(a0,d1.l),d0
	addq.l #4,d1
	and.w #63,d1
	move.l d1,rt_wevout(a4)
	tst.l d0
.no:	rts

; nothing to do until the window gets a message
rt_sleep:
	tst.l rt_syswin(a4)
	beq.s .no
	move.l rt_wevout(a4),d0
	cmp.l rt_wevin(a4),d0
	bne.s .no
	move.l rt_syswin(a4),a0
	move.l 86(a0),a0		; wd_UserPort
	moveq #0,d0
	moveq #0,d1
	move.b 15(a0),d1
	bset d1,d0
	move.l 4.w,a6
	jmp -318(a6)			; Wait
.no:	rts

; a message of the window that is not a key, a menu or the mouse:
; d2 = class, d3 = code and qualifier, d4 = IAddress. Keeps d5
rt_wmessage:
	cmp.l #$200,d2
	bne.s .size
	move.l #400,d0
	bra rt_event_put
.size:	cmp.l #2,d2
	bne rt_wgadget
	move.l rt_syswin(a4),a3
	bsr rt_wsized
rt_wresized:
	moveq #0,d0			; its frame could still be there
	moveq #0,d1
	move.l rt_vw(a4),d2
	move.l rt_vh(a4),d3
	moveq #0,d4
	bsr rt_sysfill
	st rt_gdirty(a4)
	move.l rt_wevin(a4),d0		; once is enough
	cmp.l rt_wevout(a4),d0
	beq.s .send
	lea rt_wev(a4),a0
	subq.l #4,d0
	and.w #63,d0
	cmp.l #401,0(a0,d0.l)
	beq.s .there
.send:	move.l #401,d0
	bra rt_event_put
.there:	rts
rt_wgadget:
	move.l d2,d0
	and.l #$70,d0			; GADGETUP, GADGETDOWN, MOUSEMOVE
	beq.s .no
	move.l d4,a0
	moveq #0,d0
	move.w 38(a0),d0		; gg_GadgetID
	move.l rt_grec(a4),d1
.find:	beq.s .no
	move.l d1,a3
	cmp.l GID(a3),d0
	beq.s .found
	move.l (a3),d1
	bra.s .find
.no:	rts
.found:	swap d3				; the code
	ext.l d3
	move.l GKIND(a3),d1
	cmp.w #$20,d2			; only radio buttons speak at once
	bne.s .up
	cmp.w #5,d1
	bne.s .no
	move.l d3,GVAL(a3)
	bra.s .go
.up:	cmp.w #1,d1			; a button
	beq.s .tell
	cmp.w #12,d1			; a field
	beq.s .tell
	cmp.w #3,d1
	beq.s .tell
	cmp.w #2,d1
	bne.s .value
	move.w 12(a0),d0		; checked?
	lsr.w #7,d0
	and.w #1,d0
	moveq #0,d3
	move.w d0,d3
	bra.s .set
.value:	cmp.w #9,d1
	beq.s .moves
	cmp.w #11,d1
	bne.s .set
.moves:
	cmp.l GVAL(a3),d3		; a slider tells only what is new
	beq.s .no
.set:	move.l d3,GVAL(a3)
.tell:	cmp.w #11,d1
	beq.s .go
	cmp.w #9,d1
	beq.s .go
	cmp.w #$40,d2
	bne.s .no
.go:	move.l GNUM(a3),d0
	bra rt_event_put

; ---- buttons, fields and so on ----

; gadtools, once for each window; d0 = 0: not there
rt_gready:
	bsr rt_need_screen
	tst.l rt_wbwin(a4)
	beq .no
	tst.l rt_glist(a4)
	bne.s .yes
	move.l rt_intui(a4),a6
	cmp.w #36,20(a6)
	bcs.s .no
	move.l rt_gtlib(a4),a6
	tst.l rt_gvis(a4)
	bne.s .there
	lea rt_gtname(pc),a1
	moveq #36,d0
	move.l 4.w,a6
	jsr -552(a6)			; OpenLibrary
	move.l d0,rt_gtlib(a4)
	beq.s .no
	move.l d0,a6
	move.l rt_sysscr(a4),a0
	lea rt_wtags(a4),a1
	clr.l (a1)
	jsr -126(a6)			; GetVisualInfoA
	move.l d0,rt_gvis(a4)
	beq.s .lib
.there:	lea rt_glist(a4),a0
	clr.l (a0)
	jsr -114(a6)			; CreateContext
	move.l d0,rt_glast(a4)
	beq.s .none
	move.l rt_syswin(a4),a0
	move.l rt_glist(a4),a1
	moveq #-1,d0
	moveq #-1,d1
	sub.l a2,a2
	move.l rt_intui(a4),a6
	jsr -438(a6)			; AddGList
.yes:	moveq #1,d0
	rts
.none:	clr.l rt_glist(a4)
	bra.s .no
.lib:	move.l rt_gtlib(a4),a1
	clr.l rt_gtlib(a4)
	move.l 4.w,a6
	jsr -414(a6)
.no:	moveq #0,d0
	rts
rt_gtname:	dc.b "gadtools.library",0
	even

; give all of it back
rt_glose:
	bsr rt_gremove
	tst.l rt_gtlib(a4)
	beq.s .no
	move.l rt_gtlib(a4),a6
	move.l rt_gvis(a4),a0
	jsr -132(a6)			; FreeVisualInfo
	clr.l rt_gvis(a4)
	move.l a6,a1
	clr.l rt_gtlib(a4)
	move.l 4.w,a6
	jmp -414(a6)
.no:	rts

	export gadgets_clear,()v	; take all buttons and so on away; cls() wipes their pictures
gadgets_clear:
rt_gremove:
	tst.l rt_glist(a4)
	beq.s rt_gnone
	move.l rt_syswin(a4),a0
	move.l rt_glist(a4),a1
	moveq #-1,d0
	move.l rt_intui(a4),a6
	jsr -444(a6)			; RemoveGList
	bsr rt_wdrain			; no message may speak of them any more
	move.l rt_glist(a4),a0
	clr.l rt_glist(a4)
	move.l rt_gtlib(a4),a6
	jsr -36(a6)			; FreeGadgets
	clr.b rt_gdirty(a4)
.rec:	move.l rt_grec(a4),d0
	beq.s rt_gnone
	move.l d0,a3
	move.l (a3),rt_grec(a4)
	bsr rt_gnodes
	move.l GLABS(a3),d0
	bsr rt_free
	move.l a3,d0
	bsr rt_free
	bra.s .rec
rt_gnone:
	rts

; the lines of the list of the record a3
rt_gnodes:
	cmp.l #4,GKIND(a3)
	bne.s rt_gnone
	move.l GLIST(a3),d3
.l:	tst.l d3
	beq.s .empty
	move.l d3,a0
	move.l (a0),d4
	beq.s .empty			; the tail
	move.l d3,d0
	bsr rt_free
	move.l d4,d3
	bra.s .l
.empty:	lea GLIST(a3),a0
	move.l a0,8(a0)
	addq.l #4,a0
	clr.l (a0)
	move.l a0,-(a0)
	clr.l GCOUNT(a3)
	rts

; a new record: d4 = number, d5 = kind, a2 = its text -> a3, d0 = 0: no memory
; the text is copied with a zero at its end
rt_gnew:
	moveq #0,d3
	move.b (a2)+,d3
	move.l #GSIZE+2,d0
	add.l d3,d0
	moveq #0,d1
	bsr rt_alloc
	tst.l d0
	beq.s .no
	move.l d0,a3
	move.l d4,GNUM(a3)
	move.l d5,GKIND(a3)
	lea GSIZE(a3),a1
	move.l a1,GTEXT(a3)
	bra.s .in
.l:	move.b (a2)+,(a1)+
.in:	dbra d3,.l
	addq.l #1,rt_gid(a4)
	moveq #0,d0
	move.w rt_gid+2(a4),d0
	move.l d0,GID(a3)
	moveq #1,d0
.no:	rts

; make the gadget of the record a3: d0, d1 = place, d2, d3 = size, d4 = where its text goes; the tags are in rt_wtags
rt_gmake:
	move.l rt_gheight(a4),d5
	clr.l rt_gheight(a4)
	cmp.l d3,d5
	ble.s .usual
	move.l GKIND(a3),d6		; a button, number, choice, slider, field
	move.l #$188a,d7
	btst d6,d7
	beq.s .usual
	move.l d5,d3
.usual:	lea rt_ng(a4),a1
	add.l rt_wox(a4),d0
	add.l rt_woy(a4),d1
	move.w d0,(a1)
	move.w d1,2(a1)
	move.w d2,4(a1)
	move.w d3,6(a1)
	move.l d4,18(a1)
	clr.l 8(a1)
	tst.l d4
	beq.s .notext
	cmp.l #5,GKIND(a3)		; radio buttons have their own
	beq.s .notext
	move.l GTEXT(a3),8(a1)
.notext:
	move.l a1,a2
	bsr rt_topazattr
	move.l a1,12(a2)
	move.w GID+2(a3),16(a2)
	move.l rt_gvis(a4),22(a2)
	move.l rt_syswin(a4),a0
	move.l rt_glist(a4),a1
	moveq #-1,d0
	move.l rt_intui(a4),a6
	jsr -444(a6)			; RemoveGList
	move.l rt_gtlib(a4),a6
	move.l GKIND(a3),d0
	move.l rt_glast(a4),a0
	move.l a2,a1
	lea rt_wtags(a4),a2
	jsr -30(a6)			; CreateGadgetA
	move.l d0,GGAD(a3)
	beq.s .back
	move.l d0,rt_glast(a4)
.back:	move.l rt_syswin(a4),a0
	move.l rt_glist(a4),a1
	moveq #-1,d0
	moveq #-1,d1
	sub.l a2,a2
	move.l rt_intui(a4),a6
	jsr -438(a6)			; AddGList
	tst.l GGAD(a3)
	beq.s .bad
	st rt_gdirty(a4)
	move.l rt_grec(a4),(a3)
	move.l a3,rt_grec(a4)
	moveq #1,d0
	rts
.bad:	bsr rt_gnodes
	move.l a3,d0
	bsr rt_free
	moveq #0,d0
	rts

; draw what is new; lists that got lines are shown again
rt_gdraw:
	tst.b rt_gdirty(a4)
	beq.s .no
	clr.b rt_gdirty(a4)
	tst.l rt_glist(a4)
	beq.s .no
	movem.l d2-d7/a2/a3,-(sp)
	move.l rt_grec(a4),d2
.l:	beq.s .draw
	move.l d2,a3
	tst.l GHID(a3)
	beq.s .nx
	clr.l GHID(a3)
	lea GLIST(a3),a0
	move.l a0,d1
	move.l #$80080006,d0		; GTLV_Labels
	bsr.s rt_gset
.nx:	move.l (a3),d2
	bra.s .l
.draw:	move.l rt_glist(a4),a0
	move.l rt_syswin(a4),a1
	sub.l a2,a2
	moveq #-1,d0
	move.l rt_intui(a4),a6
	jsr -432(a6)			; RefreshGList
	move.l rt_syswin(a4),a0
	sub.l a1,a1
	move.l rt_gtlib(a4),a6
	jsr -84(a6)			; GT_RefreshWindow
	movem.l (sp)+,d2-d7/a2/a3
.no:	rts

; the tag d0 of the gadget of the record a3 is now d1
rt_gset:
	lea rt_wtags(a4),a0
	move.l a3,-(sp)
	move.l d0,(a0)
	move.l d1,4(a0)
	clr.l 8(a0)
	move.l GGAD(a3),a0
	move.l rt_syswin(a4),a1
	sub.l a2,a2
	lea rt_wtags(a4),a3
	move.l rt_gtlib(a4),a6
	jsr -42(a6)			; GT_SetGadgetAttrsA
	move.l (sp)+,a3
	rts

; d0 = a number -> a3 = the record, or the flags say 0
rt_gfind:
	move.l rt_grec(a4),d1
.l:	beq.s .no
	move.l d1,a3
	cmp.l GNUM(a3),d0
	beq.s .yes
	move.l (a3),d1
	bra.s .l
.yes:	moveq #1,d1
.no:	rts

	export gadget_height,(l)v	; the next add_button and so on makes it higher than usual
gadget_height:
	move.l 4(sp),rt_gheight(a4)
	rts

	export add_button,(lllls)b		; number, x, y, width, text: 14 high
add_button:	bsr rt_gready
	tst.l d0
	beq.s .no
	move.l 20(sp),d4
	moveq #1,d5
	move.l 4(sp),a2
	bsr rt_gnew
	tst.l d0
	beq.s .no
	clr.l rt_wtags(a4)
	move.l 16(sp),d0
	move.l 12(sp),d1
	move.l 8(sp),d2
	moveq #14,d3
	moveq #16,d4			; PLACETEXT_IN
	bra rt_gmake
.no:	rts

	export add_checkbox,(lllsb)b	; number, x, y, text, on
add_checkbox:
	bsr rt_gready
	tst.l d0
	beq.s .no
	move.l 20(sp),d4
	moveq #2,d5
	move.l 8(sp),a2
	bsr rt_gnew
	tst.l d0
	beq.s .no
	moveq #0,d0
	move.b 7(sp),d0
	beq.s .off
	moveq #1,d0
.off:	move.l d0,GVAL(a3)
	lea rt_wtags(a4),a0
	move.l #$80080004,(a0)+		; GTCB_Checked
	move.l d0,(a0)+
	clr.l (a0)
	move.l 16(sp),d0
	move.l 12(sp),d1
	moveq #26,d2
	moveq #11,d3
	moveq #2,d4			; PLACETEXT_RIGHT
	bra rt_gmake
.no:	rts

	export add_field,(llllsl)b	; number, x, y, width, text, so many letters
add_field:
	bsr rt_gready
	tst.l d0
	beq.s .no
	move.l 24(sp),d4
	moveq #12,d5
	move.l 8(sp),a2
	bsr rt_gnew
	tst.l d0
	beq.s .no
	move.l 4(sp),d0
	bgt.s .low
	moveq #1,d0
.low:	cmp.l #127,d0
	ble.s .max
	moveq #127,d0
.max:	lea rt_wtags(a4),a0
	move.l #$8008002d,(a0)+		; GTST_String
	move.l GTEXT(a3),(a0)+
	move.l #$8008002e,(a0)+		; GTST_MaxChars
	move.l d0,(a0)+
	clr.l (a0)
	move.l 20(sp),d0
	move.l 16(sp),d1
	move.l 12(sp),d2
	moveq #14,d3
	moveq #0,d4
	bra rt_gmake
.no:	rts

	export add_slider,(lllllll)b	; number, x, y, width, lowest, highest, value; the value stands on its right
add_slider:	bsr rt_gready
	tst.l d0
	beq .no
	move.l 28(sp),d4
	moveq #11,d5
	lea rt_nothing(pc),a2
	bsr rt_gnew
	tst.l d0
	beq.s .no
	move.l 4(sp),GVAL(a3)
	lea rt_wtags(a4),a0
	move.l #$80080026,(a0)+		; GTSL_Min
	move.l 12(sp),(a0)+
	move.l #$80080027,(a0)+		; GTSL_Max
	move.l 8(sp),(a0)+
	move.l #$80080028,(a0)+		; GTSL_Level
	move.l 4(sp),(a0)+
	move.l #$80080029,(a0)+		; GTSL_MaxLevelLen
	move.l #6,(a0)+
	move.l #$8008002a,(a0)+		; GTSL_LevelFormat
	lea rt_long(pc),a1
	move.l a1,(a0)+
	move.l #$8008002b,(a0)+		; GTSL_LevelPlace
	move.l #2,(a0)+
	move.l #$80030016,(a0)+		; GA_RelVerify
	move.l #1,(a0)+
	clr.l (a0)
	move.l 24(sp),d0
	move.l 20(sp),d1
	move.l 16(sp),d2
	moveq #12,d3
	moveq #0,d4
	bra rt_gmake
.no:	rts
rt_long:	dc.b "%ld"
rt_nothing:	dc.b 0
	even

	export add_choice,(llllsl)b		; number, x, y, width, "one|two|three", which one: 0 is the first
add_choice:	bsr rt_gready
	tst.l d0
	beq .no
	move.l 24(sp),d4
	moveq #7,d5
	move.l 8(sp),a2
	bsr rt_gnew
	tst.l d0
	beq .no
	move.l 4(sp),d2
	bsr rt_glabels
	tst.l d0
	beq .no
	move.l GVAL(a3),d0
	lea rt_wtags(a4),a0
	move.l #$8008000e,(a0)+		; GTCY_Labels
	move.l GLABS(a3),(a0)+
	move.l #$8008000f,(a0)+		; GTCY_Active
	move.l d0,(a0)+
	clr.l (a0)
	move.l 20(sp),d0
	move.l 16(sp),d1
	move.l 12(sp),d2
	moveq #14,d3
	moveq #0,d4
	bra rt_gmake
.no:	rts

; cut the text of the record a3 at each |, d2 is the chosen one; d0 = 0: no memory, the record is free
rt_glabels:
	move.l d2,d6
	move.l GTEXT(a3),a0		; how many texts
	moveq #1,d3
.count:	move.b (a0)+,d0
	beq.s .end
	cmp.b #'|',d0
	bne.s .count
	addq.l #1,d3
	bra.s .count
.end:	move.l d3,GCOUNT(a3)
	move.l d3,d0
	addq.l #1,d0
	lsl.l #2,d0
	moveq #0,d1
	bsr rt_alloc
	move.l d0,GLABS(a3)
	beq.s .bad
	move.l d0,a1
	move.l GTEXT(a3),a0
.one:	move.l a0,(a1)+
.skip:	move.b (a0)+,d0
	beq.s .done
	cmp.b #'|',d0
	bne.s .skip
	clr.b -1(a0)
	bra.s .one
.done:	move.l d6,d0
	cmp.l GCOUNT(a3),d0
	bcs.s .in
	moveq #0,d0
.in:	move.l d0,GVAL(a3)
	moveq #1,d0
	rts
.bad:	move.l a3,d0
	bsr rt_free
	moveq #0,d0
	rts

; the window has to tell more: INTUITICKS, GADGETDOWN, MOUSEMOVE
rt_gclock:
	move.l rt_syswin(a4),a0
	move.l 82(a0),d0
	or.l #$400030,d0
	move.l rt_intui(a4),a6
	jmp -150(a6)			; ModifyIDCMP

	export add_radio,(lllsl)b	; number, x, y, "one|two|three", which one: all are seen, one under the other
add_radio:
	bsr rt_gready
	tst.l d0
	beq .no
	move.l 20(sp),d4
	moveq #5,d5
	move.l 8(sp),a2
	bsr rt_gnew
	tst.l d0
	beq .no
	move.l 4(sp),d2
	bsr rt_glabels
	tst.l d0
	beq .no
	bsr.s rt_gclock
	lea rt_wtags(a4),a0
	move.l #$80080009,(a0)+		; GTMX_Labels
	move.l GLABS(a3),(a0)+
	move.l #$8008000a,(a0)+		; GTMX_Active
	move.l GVAL(a3),(a0)+
	move.l #$8008003d,(a0)+		; GTMX_Spacing: 12 from one to the next
	move.l #4,(a0)+
	clr.l (a0)
	move.l 16(sp),d0
	move.l 12(sp),d1
	moveq #17,d2
	moveq #9,d3
	moveq #2,d4			; PLACETEXT_RIGHT
	bra rt_gmake
.no:	rts

	export add_number,(llllll)b	; number, x, y, width, value, so many digits
add_number:
	bsr rt_gready
	tst.l d0
	beq.s .no
	move.l 24(sp),d4
	moveq #3,d5
	lea rt_nothing(pc),a2
	bsr rt_gnew
	tst.l d0
	beq.s .no
	move.l 4(sp),d0
	bgt.s .low
	moveq #1,d0
.low:	cmp.l #11,d0
	ble.s .max
	moveq #11,d0
.max:	lea rt_wtags(a4),a0
	move.l #$8008002f,(a0)+		; GTIN_Number
	move.l 8(sp),(a0)+
	move.l #$80080030,(a0)+		; GTIN_MaxChars
	move.l d0,(a0)+
	clr.l (a0)
	move.l 20(sp),d0
	move.l 16(sp),d1
	move.l 12(sp),d2
	moveq #14,d3
	moveq #0,d4
	bra rt_gmake
.no:	rts

	export add_scrollbar,(llllllll)b ; number, x, y, width, height, how much there is, how much is seen, the first
add_scrollbar:
	bsr rt_gready
	tst.l d0
	beq .no
	move.l 32(sp),d4
	moveq #9,d5
	lea rt_nothing(pc),a2
	bsr rt_gnew
	tst.l d0
	beq .no
	move.l 4(sp),GVAL(a3)
	bsr rt_gclock
	lea rt_wtags(a4),a0
	move.l #$80080016,(a0)+		; GTSC_Total
	move.l 12(sp),(a0)+
	move.l #$80080017,(a0)+		; GTSC_Visible
	move.l 8(sp),(a0)+
	move.l #$80080015,(a0)+		; GTSC_Top
	move.l 4(sp),(a0)+
	move.l #$8008003b,(a0)+		; GTSC_Arrows
	move.l #16,(a0)+
	move.l #$80030016,(a0)+		; GA_RelVerify
	move.l #1,(a0)+
	move.l 20(sp),d2
	move.l 16(sp),d3
	move.l #$80031001,(a0)+		; PGA_Freedom
	moveq #1,d0			; LORIENT_HORIZ
	cmp.l d2,d3
	ble.s .lies
	moveq #2,d0			; LORIENT_VERT
	move.l d0,(a0)+
	move.l #10,-20(a0)		; its arrows are low ones
	bra.s .end
.lies:	move.l d0,(a0)+
.end:	clr.l (a0)
	move.l 28(sp),d0
	move.l 24(sp),d1
	moveq #0,d4
	bra rt_gmake
.no:	rts

	export gadget_set_total,(lll)v	; a scrollbar: how much there is, how much is seen
gadget_set_total:
	move.l 12(sp),d0
	bsr rt_gfind
	beq.s .no
	cmp.l #9,GKIND(a3)
	bne.s .no
	move.l 8(sp),d1
	move.l #$80080016,d0		; GTSC_Total
	bsr rt_gset
	move.l 4(sp),d1
	move.l #$80080017,d0		; GTSC_Visible
	bra rt_gset
.no:	rts

	export add_list,(lllll)b	; number, x, y, width, height: gadget_add_line fills it
add_list:
	bsr rt_gready
	tst.l d0
	beq.s .no
	move.l 20(sp),d4
	moveq #4,d5
	lea rt_nothing(pc),a2
	bsr rt_gnew
	tst.l d0
	beq.s .no
	moveq #-1,d0
	move.l d0,GVAL(a3)
	bsr rt_gnodes
	bsr rt_gclock			; its arrows need it
	lea rt_wtags(a4),a0
	move.l #$80080006,(a0)+		; GTLV_Labels
	lea GLIST(a3),a1
	move.l a1,(a0)+
	move.l #$80080035,(a0)+		; GTLV_ShowSelected
	clr.l (a0)+
	clr.l (a0)
	move.l 16(sp),d0
	move.l 12(sp),d1
	move.l 8(sp),d2
	move.l 4(sp),d3
	moveq #0,d4
	bra rt_gmake
.no:	rts

; a3 = the list with the number d0, taken away so that it can be changed; the flags say 0: there is none
rt_glistof:
	bsr rt_gfind
	beq.s .no
	cmp.l #4,GKIND(a3)
	bne.s .bad
	st rt_gdirty(a4)
	tst.l GHID(a3)
	bne.s .no
	moveq #1,d0
	move.l d0,GHID(a3)
	move.l #$80080006,d0		; GTLV_Labels
	moveq #-1,d1
	bsr rt_gset
	moveq #1,d0
.no:	rts
.bad:	moveq #0,d0
	rts

	export gadget_add_line,(ls)b		; a line at the end of a list
gadget_add_line:
	move.l 8(sp),d0
	bsr.s rt_glistof
	beq.s .none
	move.l 4(sp),a2
	moveq #0,d3
	move.b (a2)+,d3
	moveq #16,d0
	add.l d3,d0
	moveq #0,d1
	bsr rt_alloc
	tst.l d0
	beq.s .no
	move.l d0,a1
	lea 14(a1),a0
	move.l a0,10(a1)		; ln_Name
	bra.s .in
.l:	move.b (a2)+,(a0)+
.in:	dbra d3,.l
	lea GLIST(a3),a0
	move.l 8(a0),a2			; the last one so far
	move.l a1,8(a0)
	addq.l #4,a0
	move.l a0,(a1)
	move.l a2,4(a1)
	move.l a1,(a2)
	addq.l #1,GCOUNT(a3)
	moveq #1,d0
.no:	rts
.none:	moveq #0,d0
	rts

	export gadget_clear_lines,(l)v		; all lines away
gadget_clear_lines:
	move.l 4(sp),d0
	bsr rt_glistof
	beq.s .no
	moveq #-1,d0
	move.l d0,GVAL(a3)
	bra rt_gnodes
.no:	rts

	export gadget_value,(l)l	; a checkbox 0 or 1, a slider its place, a choice and a list the line, -1 none
gadget_value:
	bsr rt_poll
	move.l 4(sp),d0
	bsr rt_gfind
	beq.s .no
	cmp.l #3,GKIND(a3)
	beq.s .number
	move.l GVAL(a3),d0
	rts
.number:
	move.l GGAD(a3),a0		; what is written there, also without Return
	move.l 34(a0),a0
	move.l (a0),a0
	moveq #0,d0
	moveq #0,d2
	cmp.b #'-',(a0)
	bne.s .digit
	addq.l #1,a0
	moveq #1,d2
.digit:	moveq #0,d1
	move.b (a0)+,d1
	sub.b #'0',d1
	bcs.s .sign
	cmp.b #9,d1
	bhi.s .sign
	add.l d0,d0
	add.l d0,d1
	lsl.l #2,d0
	add.l d1,d0
	bra.s .digit
.sign:	tst.l d2
	beq.s .plus
	neg.l d0
.plus:	rts
.no:	moveq #0,d0
	rts

	export gadget_set,(ll)v		; set what gadget_value returns
gadget_set:
	move.l 8(sp),d0
	bsr rt_gfind
	beq .no
	move.l 4(sp),d1
	move.l GKIND(a3),d2
	move.l #$80080004,d0		; GTCB_Checked
	cmp.w #2,d2
	beq.s .set
	move.l #$80080028,d0		; GTSL_Level
	cmp.w #11,d2
	beq.s .set
	move.l #$8008000f,d0		; GTCY_Active
	cmp.w #7,d2
	beq.s .set
	move.l #$8008000a,d0		; GTMX_Active
	cmp.w #5,d2
	beq.s .set
	move.l #$80080015,d0		; GTSC_Top
	cmp.w #9,d2
	beq.s .set
	move.l #$8008002f,d0		; GTIN_Number
	cmp.w #3,d2
	beq.s .set
	cmp.w #4,d2
	bne.s .no
	move.l d1,GVAL(a3)
	bsr rt_gdraw
	move.l GVAL(a3),d1
	move.l #$80080036,d0		; GTLV_Selected
	bsr rt_gset
	move.l GVAL(a3),d1
	bmi.s .no
	move.l #$80080005,d0		; GTLV_Top
	bra rt_gset
.set:	move.l d1,GVAL(a3)
	bra rt_gset
.no:	rts

	export gadget_text,(l)s		; what is in a field, or the chosen line
gadget_text:
	bsr rt_poll
	move.l 8(sp),a1
	clr.b (a1)
	move.l 4(sp),d0
	bsr rt_gfind
	beq.s .no
	move.l GKIND(a3),d2
	move.l GVAL(a3),d1
	cmp.w #12,d2
	beq.s .field
	cmp.w #3,d2
	beq.s .field
	cmp.w #7,d2
	beq.s .choice
	cmp.w #5,d2
	beq.s .choice
	cmp.w #4,d2
	beq.s .list
	move.l GTEXT(a3),a0
	bra.s .copy
.field:	move.l GGAD(a3),a0
	move.l 34(a0),a0		; its StringInfo
	move.l (a0),a0
	bra.s .copy
.choice:
	lsl.l #2,d1
	move.l GLABS(a3),a0
	move.l 0(a0,d1.l),a0
	bra.s .copy
.list:	tst.l d1
	bmi.s .no
	cmp.l GCOUNT(a3),d1
	bge.s .no
	move.l GLIST(a3),a0
	bra.s .in
.next:	move.l (a0),a0
.in:	dbra d1,.next
	move.l 10(a0),a0
.copy:	move.l 8(sp),a1
	bra rt_fromc
.no:	rts

; the text at a0 with a zero at its end -> the string at a1
rt_fromc:
	move.l a1,a2
	addq.l #1,a1
	moveq #126,d1
	moveq #0,d0
.l:	move.b (a0)+,d2
	beq.s .end
	move.b d2,(a1)+
	addq.b #1,d0
	dbra d1,.l
.end:	move.b d0,(a2)
	rts

	export gadget_set_text,(ls)v	; write into a field
gadget_set_text:
	move.l 8(sp),d0
	bsr rt_gfind
	beq.s .no
	cmp.l #12,GKIND(a3)
	bne.s .no
	move.l 4(sp),a0
	bsr rt_cstr
	move.l #$8008002d,d0		; GTST_String
	bra rt_gset
.no:	rts

	export gadget_enable,(lb)v	; false: it is grey and does nothing
gadget_enable:
	move.l 8(sp),d0
	bsr rt_gfind
	beq.s .no
	bsr rt_gdraw
	moveq #0,d1
	tst.b 7(sp)
	bne.s .on
	moveq #1,d1
.on:	move.l #$8003000e,d0		; GA_Disabled
	bra rt_gset
.no:	rts

	export gadget_select,(l)v	; put the cursor into a field
gadget_select:
	move.l 4(sp),d0
	bsr rt_gfind
	beq.s .no
	cmp.l #12,GKIND(a3)
	beq.s .field
	cmp.l #3,GKIND(a3)
	bne.s .no
.field:
	bsr rt_gdraw
	move.l GGAD(a3),a0
	move.l rt_syswin(a4),a1
	sub.l a2,a2
	move.l rt_intui(a4),a6
	jmp -462(a6)			; ActivateGadget
.no:	rts

; ---- windows of the system ----

; may one be opened? d0 = 0: our own screen would hide it, or Kickstart 1.x
rt_canask:
	tst.b rt_on(a4)
	beq.s .open
	tst.l rt_sysscr(a4)
	beq.s .no
.open:	lea rt_intname,a1
	moveq #36,d0
	move.l 4.w,a6
	jsr -552(a6)			; OpenLibrary
	tst.l d0
	rts
.no:	moveq #0,d0
	rts

	export ask_user,(ss)l		; a text and buttons "Yes|No|Cancel": which one was pressed, 1 is the first
ask_user:
	bsr.s rt_canask
	beq .no
	move.l d0,-(sp)
	bsr rt_gdraw
	move.l (sp)+,a6
	move.l 8(sp),a0
	bsr rt_cstr
	lea rt_cbuf2(a4),a1
	move.l 4(sp),a0
	moveq #1,d3			; how many buttons
	moveq #0,d0
	move.b (a0)+,d0
	bra.s .in
.l:	move.b (a0)+,d1
	move.b d1,(a1)+
	cmp.b #'%',d1
	bne.s .bar
	move.b d1,(a1)+
.bar:	cmp.b #'|',d1
	bne.s .in
	addq.l #1,d3
.in:	dbra d0,.l
	clr.b (a1)
	lea rt_es(a4),a1
	move.l #20,(a1)
	clr.l 4(a1)
	lea rt_wtitle(a4),a0
	tst.b (a0)
	bne.s .title
	sub.l a0,a0
.title:	move.l a0,8(a1)
	lea rt_string(pc),a0
	move.l a0,12(a1)
	lea rt_cbuf2(a4),a0
	move.l a0,16(a1)
	pea rt_cbuf(a4)
	move.l sp,a3
	move.l rt_syswin(a4),a0
	sub.l a2,a2
	jsr -588(a6)			; EasyRequestArgs
	addq.l #4,sp
	tst.l d0
	bgt.s .got
	move.l d3,d0			; the last one is 0 for the system
.got:	move.l d0,d3
	move.l a6,a1
	move.l 4.w,a6
	jsr -414(a6)
	move.l d3,d0
.no:	rts
rt_string:	dc.b "%s",0
rt_aslname:	dc.b "asl.library",0
	even

	export ask_file,(ssb)s		; title, a name to begin with, to save? The path that was chosen, "": none
ask_file:
	move.l 16(sp),a1
	clr.b (a1)
	bsr rt_canask
	beq .no
	move.l d0,a1
	move.l 4.w,a6
	jsr -414(a6)
	lea rt_aslname(pc),a1
	moveq #36,d0
	jsr -552(a6)
	tst.l d0
	beq .no
	move.l d0,-(sp)
	bsr rt_gdraw
	move.l (sp)+,a6
	move.l 12(sp),a0
	bsr rt_cstr			; the title
	move.l 8(sp),a0			; the name: directory and file
	lea rt_cbuf2(a4),a1
	moveq #0,d0
	move.b (a0)+,d0
	lea 130(a1),a2
	clr.b (a1)
	bra.s .in
.l:	move.b (a0)+,d1
	move.b d1,(a2)+
.in:	dbra d0,.l
	clr.b (a2)
	lea 130(a1),a0
	move.l a0,a2			; the file
.f:	move.b (a0)+,d1
	beq.s .split
	cmp.b #'/',d1
	beq.s .sep
	cmp.b #':',d1
	bne.s .f
.sep:	move.l a0,a2
	bra.s .f
.split:	lea 130(a1),a0
.dir:	cmp.l a0,a2
	beq.s .dend
	move.b (a0)+,(a1)+
	bra.s .dir
.dend:	clr.b (a1)
	lea rt_wtags(a4),a0
	move.l #$80080001,(a0)+		; ASLFR_TitleText
	lea rt_cbuf(a4),a1
	move.l a1,(a0)+
	move.l #$80080008,(a0)+		; ASLFR_InitialFile
	move.l a2,(a0)+
	move.l #$80080009,(a0)+		; ASLFR_InitialDrawer
	lea rt_cbuf2(a4),a1
	move.l a1,(a0)+
	move.l #$80080014,(a0)+		; ASLFR_Flags1
	moveq #0,d0
	tst.b 7(sp)
	beq.s .load
	moveq #32,d0			; FRF_DOSAVEMODE
.load:	move.l d0,(a0)+
	tst.l rt_syswin(a4)
	beq.s .nowin
	move.l #$80080002,(a0)+		; ASLFR_Window
	move.l rt_syswin(a4),(a0)+
.nowin:	clr.l (a0)
	moveq #0,d0			; ASL_FileRequest
	lea rt_wtags(a4),a0
	jsr -48(a6)			; AllocAslRequest
	move.l d0,d4
	beq.s .lib
	move.l d0,a0
	sub.l a1,a1
	jsr -60(a6)			; AslRequest
	tst.l d0
	beq.s .free
	move.l d4,a3
	move.l 8(a3),a0			; the directory
	lea rt_cbuf(a4),a1
	move.l #200,d0
.dc:	move.b (a0)+,(a1)+
	beq.s .dd
	subq.l #1,d0
	bne.s .dc
	clr.b (a1)
.dd:	move.l a6,-(sp)
	lea rt_cbuf(a4),a0
	move.l a0,d1
	move.l 4(a3),d2			; the file
	move.l #256,d3
	move.l rt_dos(a4),a6
	jsr -882(a6)			; AddPart
	move.l (sp)+,a6
	tst.l d0
	beq.s .free
	lea rt_cbuf(a4),a0
	move.l 16(sp),a1
	bsr rt_fromc
.free:	move.l d4,a0
	jsr -54(a6)			; FreeAslRequest
.lib:	move.l a6,a1
	move.l 4.w,a6
	jsr -414(a6)
.no:	rts

; ---- what the Workbench gave the program ----

	export icon_files,()l		; how many files were dropped on the program's icon or chosen with it
icon_files:
	moveq #0,d0
	move.l rt_wbmsg(a4),d1
	beq.s .no
	move.l d1,a0
	move.l 28(a0),d0		; sm_NumArgs
	beq.s .no
	subq.l #1,d0
.no:	rts

	export icon_file,(l)s		; the path of one of them, 1 is the first
icon_file:
	move.l 8(sp),a1
	clr.b (a1)
	bsr.s icon_files
	move.l 4(sp),d1
	ble.s .no
	cmp.l d0,d1
	bgt.s .no
	move.l rt_wbmsg(a4),a0
	move.l 36(a0),a2
	lsl.l #3,d1
	add.l d1,a2
	tst.l (a2)
	beq.s .no
	bsr rt_dos_in
	move.l (a2),d1
	jsr -96(a6)			; DupLock
	move.l d0,d4
	beq.s .no
	move.l a2,-(sp)
	move.l 12(sp),-(sp)		; the result
	clr.l -(sp)
	bsr rt_lockpath
	addq.l #8,sp
	move.l (sp)+,a2
	move.l 8(sp),a1			; its name behind the path
	moveq #0,d0
	move.b (a1),d0
	lea 1(a1,d0.w),a0
	move.l 4(a2),a2
.l:	cmp.b #127,d0
	beq.s .end
	move.b (a2)+,d1
	beq.s .end
	move.b d1,(a0)+
	addq.b #1,d0
	bra.s .l
.end:	move.b d0,(a1)
.no:	rts

	export icon_setting,(s)s	; a tool type of the program's icon: what stands behind the =, "yes" if there is none
icon_setting:
	move.l 8(sp),a1
	clr.b (a1)
	bsr rt_dos_in
	bsr rt_dos_out
	lea rt_iconname(pc),a1
	moveq #0,d0
	move.l 4.w,a6
	jsr -552(a6)			; OpenLibrary
	move.l d0,rt_iconlib(a4)
	beq .no
	move.l rt_wbmsg(a4),d0
	beq.s .cli
	move.l d0,a0
	move.l 36(a0),d0		; sm_ArgList
	beq .lib
	move.l d0,a0
	move.l 4(a0),a2
	bra.s .open
.cli:	lea rt_cbuf2(a4),a0
	move.l a0,-(sp)
	bsr program_name
	addq.l #4,sp
	lea rt_cbuf2(a4),a0
	bsr rt_cstr
	move.l d1,a2
.open:	move.l rt_iconlib(a4),a6
	move.l a2,a0
	jsr -78(a6)			; GetDiskObject
	move.l d0,d4
	beq.s .lib
	move.l 4(sp),a0
	bsr rt_cstr
	move.l d1,a1
	move.l d4,a0
	move.l 54(a0),d0		; do_ToolTypes
	beq.s .free
	move.l d0,a0
	jsr -96(a6)			; FindToolType
	tst.l d0
	beq.s .free
	move.l d0,a0
	tst.b (a0)
	bne.s .text
	lea rt_yes(pc),a0
.text:	move.l 8(sp),a1
	bsr rt_fromc
.free:	move.l d4,a0
	jsr -90(a6)			; FreeDiskObject
.lib:	move.l rt_iconlib(a4),a1
	move.l 4.w,a6
	jsr -414(a6)
.no:	rts
rt_yes:	dc.b "yes",0
rt_iconname:	dc.b "icon.library",0
	even
