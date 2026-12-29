; L68KN runtime: maps made of tiles, from l68map.
;
; width.w, height.w (cells), width.w, height.w of a tile, the name of the picture (56 bytes,
; for l68map), 256 bytes of flags by tile, then a byte for each cell: 0 is nothing, 1 the
; first tile of the picture. In a file 16 bytes are in front of it, they begin with L68T.
MAPFLAGS equ 64
MAPCELLS equ 320

	var rt_mp,44			; rows, columns, from y, from x, y, x, picture, map; column loop

	export map_width,(p)l
map_width:
	move.l 4(sp),a0
	moveq #0,d0
	move.w (a0),d0
	rts
	export map_height,(p)l
map_height:
	move.l 4(sp),a0
	moveq #0,d0
	move.w 2(a0),d0
	rts

; a2 = map, d0 = x, d1 = y -> a0 = the cell, d0 = its tile; outside: 0 and a0 = 0. Keeps a2
rt_cell:
	moveq #0,d2
	move.w (a2),d2
	cmp.l d2,d0
	bcc.s .no
	moveq #0,d3
	move.w 2(a2),d3
	cmp.l d3,d1
	bcc.s .no
	mulu d2,d1
	add.l d0,d1
	lea MAPCELLS(a2),a0
	add.l d1,a0
	moveq #0,d0
	move.b (a0),d0
	rts
.no:	moveq #0,d0
	sub.l a0,a0
	rts

	export map_get,(pll)l		; map, x, y: the tile, 0 outside
map_get:
	movem.l 4(sp),d1/d2/a0
	move.l a0,a2
	move.l d2,d0
	bra.s rt_cell

	export map_flags,(pll)l		; the flags of the tile there
map_flags:
	movem.l 4(sp),d1/d2/a0
	move.l a0,a2
	move.l d2,d0
	bsr.s rt_cell
	move.b MAPFLAGS(a2,d0.w),d0
	rts

	export map_set,(plll)v		; map, x, y, tile
map_set:
	movem.l 8(sp),d1/d2/a0
	move.l a0,a2
	move.l d2,d0
	bsr.s rt_cell
	move.l a0,d0
	beq.s .no
	move.b 7(sp),(a0)
.no:	rts

	export draw_map,(ppllllll)v	; map, picture, x, y, from column, from row, columns, rows
draw_map:
	bsr rt_nosys
	movem.l 4(sp),d0-d7
	movem.l d0-d7,rt_mp(a4)
.row:	tst.l rt_mp(a4)
	ble .done
	move.l rt_mp+4(a4),rt_mp+32(a4)
	move.l rt_mp+12(a4),rt_mp+36(a4)
	move.l rt_mp+20(a4),rt_mp+40(a4)
.col:	tst.l rt_mp+32(a4)
	ble .nextrow
	move.l rt_mp+28(a4),a2
	move.l rt_mp+36(a4),d0
	move.l rt_mp+8(a4),d1
	bsr rt_cell
	subq.w #1,d0
	bmi.s .skip
	moveq #0,d4
	move.w 4(a2),d4			; a tile
	moveq #0,d5
	move.w 6(a2),d5
	move.l rt_mp+24(a4),a2
	moveq #0,d1
	move.w (a2),d1
	divu d4,d1			; so many in a row of the picture
	beq.s .skip
	divu d1,d0
	moveq #0,d1
	move.w d0,d1
	mulu d5,d1
	swap d0
	mulu d4,d0
	lea rt_im(a4),a3
	move.l d0,IMSX(a3)
	move.l d1,IMSY(a3)
	move.l d4,IMW(a3)
	move.l d5,IMH(a3)
	move.l rt_mp+40(a4),IMX(a3)
	move.l rt_mp+16(a4),IMY(a3)
	clr.l IMF(a3)
	bsr rt_image
.skip:	subq.l #1,rt_mp+32(a4)
	addq.l #1,rt_mp+36(a4)
	move.l rt_mp+28(a4),a2
	moveq #0,d0
	move.w 4(a2),d0
	add.l d0,rt_mp+40(a4)
	bra .col
.nextrow:
	subq.l #1,rt_mp(a4)
	addq.l #1,rt_mp+8(a4)
	move.l rt_mp+28(a4),a2
	moveq #0,d0
	move.w 6(a2),d0
	add.l d0,rt_mp+16(a4)
	bra .row
.done:	rts
