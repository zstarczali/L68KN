# Changelog

## 1.5.1

- `l68win` has rulers above and at the left of the window, which show the place of the pointer and of the marked thing, and lines to
  put things at: a click in a ruler makes one, or it is pulled out of the ruler with the mouse
- What you move goes to these lines, to the sides of other things and to the middle of the window when it comes near, a
  label to the letters of the thing beside it; with Shift it goes pixel by pixel. The title tells the numbers
- Things can be made bigger at all sides and corners, also downwards; Ctrl and a cursor key does it, too
- `gadget_height(height)` makes the next button, field, number, slider or choice higher than usual
- Labels of `l68win` can stand at any pixel
- The editor (**IDE 2.2.1**, `l68ide` and `l68wb`) finishes names: Tab behind the first letters writes the rest, or shows a list to
  choose from with the functions of the library and what they want, the names of your program, of its other open texts and of the
  included files. Behind a point it knows the fields and methods of the variable
- In the brackets of a function the last row shows what it wants and marks the part that comes next; while you write a name it
  shows the names of the library that begin like it
- The editor shows the names of the open texts with their ending where there is room. A name saved without one gets `.l68kn`: a program
  could not be run without it
- Nothing stays behind of the menu Edit when it closes
- The package for the Amiga is an `.lha` archive: a drawer with its icon, ready to use where it is unpacked

## 1.5.0

Programs for the Workbench. The editor is **IDE 2.1.0**.

- `open_window` opens a window on the Workbench, where the program runs beside the others: `print`, lines, shapes and pictures go
  there, `inkey` and `wait_key` return keys, menus, buttons, `WINDOW_CLOSE` and `WINDOW_SIZE`; `window_sizes`, `window_title`
- `open_dialog` opens a small window in front of it with everything a window can have; `close_dialog` goes back to the one behind
- Buttons, checkboxes, fields, sliders, choices, radio buttons, scroll bars and lists that look like those of the system (Kickstart 2.0): `add_button`,
  `add_checkbox`, `add_field`, `add_number`, `add_slider`, `add_choice`, `add_radio`, `add_scrollbar`, `add_list`, and `gadget_...` to ask and change them
- `ask_user` asks a question, `ask_file` lets the user choose a file; `icon_files`, `icon_file` and `icon_setting` tell what the
  Workbench gave the program
- `text_at_pixel(x, y, text)` writes letters at any place, on screens of your own too
- `l68win`, an editor for windows: put everything in with the mouse, try it, and `include` the file that it writes. F6 in
  the line `include "main.win"` opens it
- A program that opens a window gets an icon when it is compiled
- `wait_key` lets other programs work while it waits, also on a `system_screen`; circles and pictures are drawn there now
- Examples `window.l68kn`, `degrees.l68kn` and `dialog.l68kn`, a chapter in the manual

## 1.4.0

A program can be made from the first line to the finished floppy without a PC.

The editor has a version of its own from now on. This is **IDE 2.0.0**; Help -> About shows both.

- Debugger in the editor (Ctrl D): steps, over and out of functions, places to stop (F9), F10 stops a running program,
  the variables with their values, which can be changed, and the functions that called each other
- `l68paint`, a program for sprites and pictures of up to 16 colours, with frames that can be seen moving; IFF ILBM
- `l68map`, a program for maps made of the tiles of a picture, with flags for each tile; `asset level = map("level.map")`,
  `draw_map`, `map_get`, `map_set`, `map_flags`, `map_width`, `map_height`, with the example `village.l68kn`
- Projects: Ctrl P saves the main program, the open texts and the places to stop in a file, Ctrl O opens them again
- F6 opens what the line at the cursor names: a map in `l68map`, a picture in `l68paint` or another program that you set, a sound, an
  included text
- F8 writes the program to a floppy that starts it, with its icon and the files of the drawer `disk`; or to an `.adf` file
- An installer for your own programs on that floppy, with the Installer of AmigaOS: S in the same window, on the PC
  `l68knc --setup`. `--adf` puts the icon and the directory `disk` on the floppy, too
- Ctrl K makes a text the main program, which Ctrl R, Ctrl B and Ctrl D then take. An error in an included file opens it
- The editor opens the texts of the last time again
- `l68knc -g`, on the PC and the Amiga: lines and names of functions in the program for debuggers such as MonAm
- A second floppy, `l68kn2.adf`: `l68knc`, the compiler for the Shell, which was on the first one, the sources of
  L68KN and the manual. The first one has more room for your programs, and one drive is enough for it
- `shell`, `floppy`, `program_args`, `debug_program`, `debug_go`, `debug_info`; the example `blocks.l68kn`

## 1.3.0

- `Install` on the floppy puts L68KN on a hard disk, with the Installer of AmigaOS
- Workbench icons for the floppy, the editor, the installer, the examples and the drawer L68KN is installed in
- `l68wb`: the editor on a screen of the system, as big as the Workbench, on graphics cards too, with menus on the right
  mouse button
- Editor: format code (Ctrl L)
- Editor: a window says so when there is no room or memory for another text or a file cannot be read or written
- Editor: a splash screen, also in Help -> About
- Editor: the file window goes to the directories above the current one and to other drives; names are sorted, any
  number of them up to 400, a letter jumps to a name, and it remembers the directory
- Editor: scroll bars for the text, the help, the file window and the list of functions; the names of the texts end at
  the right edge
- Editor: compiling shows its steps and their times in a window in the middle of the screen, errors too
- `dir_drives`, `dir_path`, with the example `drives.l68kn`; `system_screen`, `screen_back`, `menu_add`, `menu_item`,
  `program_name`, with `screens.l68kn`

## 1.2.0

- `plot_list` draws many points in one call, for example the stars of a game
- `sprite_set` is faster for sprites of 16 pixels
- `shooter.l68kn` runs with 50 pictures a second on an A500, until now it was about 19: the ship and its missiles are
  hardware sprites

## 1.1.1

- Faster, measured on an A500 with 5 planes: `cls` 1.7 times, texts 2 times (transparent 1.4), filled circles and
  triangles 1.3 to 1.8 times, `copy_screen` and `scroll_pixels` 1.2 times, images and `bob` 1.1 times
- `*`, `/` and `%` with a constant are up to 3 times as fast
- The manual gave a wrong time for `cls`

## 1.1.0

- Hardware scrolling: `big_screen`, `scroll_to`; two layers with `dual_screen`, `layer`; `copy_screen`
- Moving objects that restore the background: `bob`, `bob_part`, `bobs_restore`
- Sprites with 15 colours, on AGA 32 and 64 pixels wide: `sprite("x.png", 32, 15)`, `sprite_width`
- IFF files: ILBM pictures for `image` and `sprite`, 8SVX sounds for `sample`
- `continue`, `enum`, starting values of fields; a method of a child class replaces the one of its parent for every
  caller. Until now a method of the parent kept calling its own version
- Editor: up to 6 texts, replace (Ctrl E), a list of functions (F2)
- A program started from the editor has much more memory, 180 KB instead of 60 on an Amiga with 1 MB, and is written
  to the floppy faster; `screen_close`, `program_stack`
- Fixed: without memory for its screen a program crashed the Amiga, now it ends with a message; reading or writing a
  file that could not be opened is harmless
- 6 more examples, 39 in all
- 6 planes on AGA are 64 real colours, not half-brite

## 1.0.0

- ProTracker modules: `asset tune = music("tune.mod")`, `music_play`, `music_once`, `music_stop`, `music_playing`,
  `music_volume`, `music_channels`, `music_level`
- Drawing: `ellipse`, `fill_ellipse`, `triangle`, `fill_triangle`, `scroll_pixels`, `draw_image_flip`,
  `draw_image_part_flip`; `sprite_collision`, exact to the pixel
- `super.method()`, `atan2`, `any_key`, `sample_stop`, `sample_playing`, `note_hertz`, `file_append`, `file_seek`,
  `file_pos`, `file_getc`, `file_exists`; names for the first 16 colours and all letter and function keys
- `include` paths start at the directory of the including file; a program may use the name of a library constant itself
- A detailed manual, on the Amiga too: contents, pages, search, and F1 on keywords as well as on functions
- The examples of LZ80N, 33 in all
- Fixed: lines in more than one bitplane were drawn wrong on real chips

## 0.1.0

First version: the compiler for PC and Amiga, the runtime library for OCS and AGA, the editor on the Amiga,
the VS Code extension and nine examples. The compiler on the Amiga assembles `asm` blocks and
reads PNG and WAV files itself.
