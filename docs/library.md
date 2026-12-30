# The L68KN library

Made by tools/docs.py from library.txt.

## Program and time

| Function | |
|---|---|
| `exit(code)` | End the program now. 0 means all is well. |
| `args() -> string` | The command line behind the program's name. |
| `program_name() -> string` | The name the program was started with, or the name of the icon. |
| `aga() -> bool` | Is this an Amiga with the AGA chips (A1200, A4000)? |
| `console()` | print and write go to the Shell window; no screen is opened. |
| `run_program(name) -> long` | Run another L68KN program and come back: its exit code, -1 if it could not be loaded. |
| `program_stack(address)` | The program started by the next run_program uses these 64 KB of yours as its stack, for example an array, instead of taking new memory. |
| `program_args(text)` | What args() gives the program started by the next run_program. |
| `shell(command) -> bool` | Give AmigaDOS a command, such as "copy a to ram:". Our own screen is away until it has ended; Run in front of it lets both go on. false: it could not be started. |
| `debug_program(name) -> long` | For debuggers: like run_program, for a program that the editor made for its debugger. -2: it has stopped at its first statement and waits. |
| `debug_go(how) -> long` | The program goes on; -2 when it stops again. 0: to a breakpoint or F10, 1: one statement, 2: not into functions, 3: out of the function, 4: end it, 5: show its picture until a key is pressed. |
| `debug_info() -> long` | The address of longs about the stopped program: +20 where it stands, +24 its frame (a5), +28 its small variables (a4), +36 the number of breakpoints and from +40 on their addresses, +80 its first hunk. |
| `frames() -> long` | Frames since the program started, 50 a second. |
| `vsync()` | Wait for the next frame. |
| `pause(n)` | Wait for n frames. |

## Numbers

| Function | |
|---|---|
| `abs(x)` | The value without its sign. Also for fixed. |
| `min(a, b)` | The smaller one. Also for fixed. |
| `max(a, b)` | The bigger one. Also for fixed. |
| `clamp(x, low, high)` | x, but not under low and not over high. |
| `sqrt(x) -> long` | The whole part of the square root. |
| `sin(angle) -> fixed` | Sine; 256 is a full turn. |
| `cos(angle) -> fixed` | Cosine; 256 is a full turn. |
| `atan2(down, right) -> long` | The direction of a point seen from 0, 0: 0 right, 64 down, 128 left, 192 up. |
| `round(x) -> long` | A fixed number rounded to a whole one. |
| `random(n) -> long` | A random number from 0 to n - 1. |
| `seed(n)` | Start the random numbers at a known place. |

## Texts

| Function | |
|---|---|
| `len(x) -> long` | The length of a string, or the elements of an array. |
| `str(x) -> string` | A value as text; .. does it by itself. |
| `sub(text, first, count) -> string` | Part of a text. The first character is number 0. |
| `find(text, what) -> long` | Where what begins in text, or NOT_FOUND. |
| `val(text) -> long` | The number at the start of a text. |
| `chr(code) -> string` | A text of one character. |
| `asc(text, position) -> long` | The code of a character, 0 outside the text. |
| `hex(n, digits) -> string` | n as hexadecimal digits. |
| `upper(text) -> string` | In capital letters. |
| `lower(text) -> string` | In small letters. |
| `print(...)` | Values with a space between them, then a new line. |
| `write(...)` | Values with nothing between or behind them. |
| `write_mem(address, length)` | Print characters from memory. |
| `at(row, column)` | Where the next text goes; both start at 0. |
| `text_at_pixel(x, y, text)` | Letters at any place, not only at rows and columns. What is behind them stays; it is slower than write. |
| `ink(colour)` | The colour of letters. |
| `paper(colour)` | The colour behind letters; TRANSPARENT draws only the letters. |
| `text_columns() -> long` | Characters in a line of the screen. |
| `text_rows() -> long` | Text lines on the screen. |

## Screen

| Function | |
|---|---|
| `screen(width, height, planes) -> bool` | Open a screen: 320 or 640 wide, 100-256 high. OCS: up to 5 planes (6 is half-brite), 4 at 640. AGA: up to 8. false: this Amiga cannot do it. |
| `big_screen(width, height, planes) -> bool` | Open a screen that is bigger than what is seen, 320-960 x 100-1000. 320 x 256 of it are shown, scroll_to moves them. OCS: up to 6 planes, AGA: 8. |
| `dual_screen(width, height) -> bool` | Open two layers over each other, both this big and with 8 colours: 0-7 in front, 8-15 behind. Colour 0 of the front layer is transparent. |
| `layer(n)` | Draw into and scroll layer 1 (in front) or 2 (behind) of a dual_screen. |
| `scroll_to(x, y)` | This point of the screen or layer is seen in the left top corner. It costs no time. With double_buffer it happens at the next flip. |
| `screen_close()` | Close the screen and give its memory back, for example before run_program. The next screen or print opens one again. |
| `system_screen(title)` | screen() opens a screen of the system with this title among the others, with Kickstart 2.0 as big as the Workbench; text_columns, screen_width tell its size. It shows letters, lines, shapes and pictures, but no objects (bob), sprites and copper colours. "": screens of our own again. For a program among others on the Workbench use open_window. |
| `screen_back()` | Put a system screen behind the others. |
| `menu_add(title)` | A menu for the next system screen or window, opened with the right mouse button. |
| `menu_item(text, number)` | An item of the last menu; inkey() returns the number when it is chosen: 402 or more is no key. |
| `screen_width() -> long` | The width in pixels. |
| `screen_height() -> long` | The height in pixels. |
| `color(number, $RRGGBB)` | Set a colour. OCS uses the upper 4 bits of each part. |
| `get_color(number) -> long` | A colour set before. |
| `rgb(red, green, blue) -> long` | A colour value from three parts, 0-255. |
| `copper_color(line, number, $RRGGBB)` | From this screen line down the colour is another one. Call with rising lines. |
| `copper_clear()` | Forget all copper_color calls. |
| `double_buffer() -> bool` | From now on draw on a hidden second screen. |
| `flip()` | Show what was drawn at the next frame and draw on the other screen. |
| `copy_screen()` | Copy the picture that is seen to the hidden screen, so that both are the same. |
| `scroll_lines(y, lines, n)` | Move part of the screen up by n lines, down if n is negative. |
| `scroll_pixels(y, lines, n)` | Move these lines left by n pixels (up to 15), right if n is negative. Draw the new columns at the edge yourself. |

## Workbench

| Function | |
|---|---|
| `open_window(title, width, height) -> bool` | Open a window on the Workbench, so big inside; all that draws and prints goes there. false: it does not fit or there is no memory. screen_close() closes it. |
| `open_dialog(title, width, height) -> bool` | A small window in front of the other: until close_dialog() everything is drawn there, and the buttons, fields and events are those of the dialog. The window behind it stays as it is and waits. A dialog can open another one. Without a window it is one itself. |
| `close_dialog()` | Close the dialog; the window behind it goes on. |
| `window_sizes(low_width, low_height, high_width, high_height)` | Before open_window: the user may change the size within these limits; inkey() then returns WINDOW_SIZE. 0, 0, 0, 0: it stays as it is. |
| `window_title(text)` | Another title for the window. |
| `add_button(number, x, y, width, text) -> bool` | A button, 14 high. inkey() and wait_key() return its number when it is pressed. All add_ functions need Kickstart 2.0, otherwise they return false. |
| `add_checkbox(number, x, y, text, on) -> bool` | A box to check, 26 x 11, with the text on its right. |
| `add_field(number, x, y, width, text, letters) -> bool` | A field for a text of up to so many letters (127), 14 high. Its number comes after Return; gadget_text(number) tells what is in it at any time. |
| `add_slider(number, x, y, width, lowest, highest, value) -> bool` | A slider, 12 high; the value stands on its right. Its number comes while it is moved. |
| `add_number(number, x, y, width, value, digits) -> bool` | A field for a whole number, 14 high; gadget_value(number) tells it at any time. |
| `add_radio(number, x, y, texts, which) -> bool` | One of several texts, "Red|Green|Blue", all of them to be seen, one under the other, 12 points each. 0 is the first. |
| `add_scrollbar(number, x, y, width, height, total, seen, first) -> bool` | A scroll bar with arrows, upright if it is higher than wide: so many lines there are, so many of them are seen, the first one of them. Its number comes while it is moved. |
| `add_choice(number, x, y, width, texts, which) -> bool` | One of several texts, "Red|Green|Blue"; a click shows the next one. 0 is the first. |
| `add_list(number, x, y, width, height) -> bool` | A list to choose a line from; gadget_add_line fills it. |
| `gadget_height(height)` | Before add_button, add_field, add_number, add_slider or add_choice: this one is higher than usual. |
| `gadget_add_line(number, text) -> bool` | Another line at the end of a list. |
| `gadget_clear_lines(number)` | Empty a list. |
| `gadget_value(number) -> long` | A checkbox: 0 or 1; a slider or a number: its value; a scroll bar: the first line that is seen; a choice, radio buttons or a list: the line, 0 is the first, -1: none. |
| `gadget_set(number, value)` | Set what gadget_value returns. |
| `gadget_text(number) -> string` | What is in a field, or the text of the chosen line of a choice, radio buttons or a list. |
| `gadget_set_text(number, text)` | Another text in a field. |
| `gadget_set_total(number, total, seen)` | Another length for a scroll bar. |
| `gadget_enable(number, on)` | false: it is grey and does nothing. |
| `gadget_select(number)` | Put the cursor into a field. |
| `gadgets_clear()` | Take all buttons, fields and so on away; cls(0) wipes what they looked like. |
| `ask_user(text, buttons) -> long` | A small window with a text and buttons, "Save|Forget it|Cancel": which one was pressed, 1 is the first. It also works without a window of your own; 0: Kickstart 1.3, or a screen() of our own is open. |
| `ask_file(title, name, save) -> string` | Let the user choose a file, beginning with this name; save is true if it will be written. Its path, or an empty text. Needs Kickstart 2.0 and asl.library. |
| `icon_files() -> long` | How many files were dropped on the program's icon, or chosen together with it. |
| `icon_file(which) -> string` | The path of one of them, 1 is the first. |
| `icon_setting(name) -> string` | A tool type of the program's icon: for SPEED=5 the text "5", "yes" for a word alone, an empty text if there is none. |

## Drawing

| Function | |
|---|---|
| `cls(colour)` | Fill the screen; text starts at the top again. |
| `plot(x, y, colour)` | A pixel. |
| `plot_list(xs, ys, count, colour)` | Many pixels: xs and ys are the addresses of two word arrays, addr(x) and addr(y). Much faster than plot in a loop. |
| `point(x, y) -> long` | The colour of a pixel, 0 outside the screen. |
| `line(x0, y0, x1, y1, colour)` | A line. |
| `hline(x, y, length, colour)` | A horizontal line. |
| `vline(x, y, length, colour)` | A vertical line. |
| `rect(x, y, width, height, colour)` | The outline of a rectangle. |
| `fill_rect(x, y, width, height, colour)` | A filled rectangle. |
| `circle(x, y, radius, colour)` | The outline of a circle. |
| `fill_circle(x, y, radius, colour)` | A filled circle. |
| `ellipse(x, y, across, down, colour)` | The outline of an ellipse; across and down are its two radii. |
| `fill_ellipse(x, y, across, down, colour)` | A filled ellipse. |
| `triangle(x0, y0, x1, y1, x2, y2, colour)` | The outline of a triangle. |
| `fill_triangle(x0, y0, x1, y1, x2, y2, colour)` | A filled triangle. |

## Pictures and sprites

| Function | |
|---|---|
| `draw_image(picture, x, y)` | Draw an image asset; its transparent pixels stay free. |
| `draw_image_part(picture, x, y, from_x, from_y, width, height)` | Draw a part of a picture. |
| `draw_image_flip(picture, x, y, flips)` | Draw a picture mirrored: FLIP_X left and right, FLIP_Y upside down, FLIP_X | FLIP_Y both. The first FLIP_X of a picture makes a copy in chip memory. |
| `draw_image_part_flip(picture, x, y, from_x, from_y, width, height, flips)` | Draw a part of a picture mirrored. |
| `bob(picture, x, y) -> bool` | Draw a picture as an object: bobs_restore takes it away again. False if there is no memory, or more than 64 objects are on the screen (a picture may count twice). |
| `bob_part(picture, x, y, from_x, from_y, width, height, flips) -> bool` | The same with a part of a picture; flips is 0, FLIP_X, FLIP_Y or both. |
| `bobs_restore()` | Put back what was behind all objects drawn on this screen. Call it before drawing them at their new places. |
| `image_width(picture) -> long` | The width in pixels. |
| `image_height(picture) -> long` | The height in pixels. |
| `image_palette(picture)` | Take over the colours of a picture. |
| `draw_map(map, picture, x, y, column, row, columns, rows)` | Draw a part of a map asset with the tiles of a picture: so many cells from this one on. Cells with 0 stay free. |
| `map_get(map, column, row) -> long` | The tile in this cell: 0 nothing, 1 the first one of the picture. 0 outside the map. |
| `map_set(map, column, row, tile)` | Another tile in this cell; draw_map shows it. |
| `map_flags(map, column, row) -> long` | The flags that l68map gave to the tile there, 1 + 2 + 4 ... + 128. |
| `map_width(map) -> long` | The width of a map in cells. |
| `map_height(map) -> long` | The height in cells. |
| `sprite_set(n, asset, frame) -> bool` | Give hardware sprite 0-7 a picture. 0+1, 2+3, 4+5 and 6+7 share colours; 0 is the mouse pointer. A picture with 15 colours takes such a pair. False if it is wider than sprite_width. |
| `sprite_width(pixels) -> bool` | How wide sprites may be from now on: 16, 32 or 64. More than 16 needs AGA, otherwise it returns false. All sprites are hidden. |
| `sprite_move(n, x, y)` | Place a sprite, in pixels of a 320 wide screen. |
| `sprite_hide(n)` | Take a sprite away. |
| `sprite_collision(a, b) -> bool` | Do these two sprites touch? Only pixels that are not transparent count. |

## Input

| Function | |
|---|---|
| `inkey() -> long` | The next key typed or 0: a character code, or 256 + raw code for special keys. |
| `wait_key() -> long` | Wait for a key. |
| `key(raw) -> bool` | Is this key held down? Use the KEY_ names. |
| `any_key() -> bool` | Is any key held down? |
| `key_shift() -> bool` | Was Shift down with the last key from inkey? |
| `key_ctrl() -> bool` | Was Ctrl down with it? |
| `key_amiga() -> bool` | Was an Amiga key down with it? |
| `joy(port) -> long` | The joystick, usually port 1: JOY_UP + JOY_DOWN + JOY_LEFT + JOY_RIGHT + JOY_FIRE. |
| `mouse_show(on)` | Show or hide the pointer. |
| `mouse_x() -> long` | The pointer's place. |
| `mouse_y() -> long` | The pointer's place. |
| `mouse_button(n) -> bool` | Is the button held: 0 left, 1 right? |
| `mouse_clicks() -> long` | Left clicks since the last call. |

## Sound

| Function | |
|---|---|
| `play(channel, tune)` | Play notes in the background. c d e f g a b, + sharp, - flat, r rest, a number is the length in frames; o4 octave, > < up and down, l10 usual length, v64 volume. |
| `play_loop(channel, tune)` | The same over and over. |
| `playing(channel) -> bool` | Is a tune or beep going on? |
| `beep(channel, note, length)` | A note for some frames; 57 is 440 Hz. |
| `tone(channel, hertz, volume)` | A steady tone. |
| `note_hertz(note) -> long` | The frequency of a note, for tone(); 57 is 440 Hz. |
| `noise(channel, period, volume)` | Noise; period 124 is the brightest. |
| `sample_play(channel, asset, volume)` | Play a sample once. |
| `sample_loop(channel, asset, volume)` | Repeat a sample. |
| `sample_stop(channel)` | Stop a sample. |
| `sample_playing(channel) -> bool` | Is a sample still going on? |
| `volume(channel, volume)` | Volume 0-64. |
| `sound_off(channel)` | Silence a channel, 0-3. |
| `sound_reset()` | Silence everything. |
| `music_play(asset)` | Play a ProTracker module over and over; the frame interrupt does it. |
| `music_once(asset)` | Play a module once. |
| `music_stop()` | Stop it. |
| `music_playing() -> bool` | Is a module going on? |
| `music_volume(volume)` | The volume of the whole module, 0-64. |
| `music_channels(set)` | The channels the music may use: 1 + 2 + 4 + 8 for 0 to 3. 7 keeps channel 3 free for sound effects. |
| `music_level(channel) -> long` | How loud the music is on this channel now, 0-64. |

## Files and memory

| Function | |
|---|---|
| `file_load(name, where, most) -> long` | Load a file to an array or address: the bytes read, or -1. |
| `file_save(name, from, length) -> bool` | Write a file. |
| `file_size(name) -> long` | Its length, or -1 if there is none. |
| `file_open(name, new) -> long` | Open to read (false) or to write a new file (true); 0: it failed. |
| `file_append(name) -> long` | Open to write on at the end of a file; it is made if there is none. |
| `file_read(file, where, most) -> long` | Read on: the bytes read. |
| `file_write(file, from, length) -> bool` | Write on. |
| `file_getc(file) -> long` | The next byte, -1 at the end. For big files file_read is much faster. |
| `file_seek(file, place) -> bool` | Go on reading or writing at this byte. |
| `file_pos(file) -> long` | The place in the file. |
| `file_close(file)` | Close it. |
| `file_exists(name) -> bool` | Is there a file or directory with this name? |
| `file_delete(name) -> bool` | Delete a file. |
| `file_rename(from, to) -> bool` | Rename a file. |
| `make_dir(name) -> bool` | Make a directory. |
| `dir_open(name) -> bool` | Start listing a directory, "" is the current one. |
| `dir_next() -> string` | The next name, "" at the end. |
| `dir_is_dir() -> bool` | Is the last name a directory? |
| `dir_close()` | End the list. |
| `dir_drives()` | Start listing the drives: dir_next then returns DF0:, DH0:, RAM: ... |
| `dir_path(name) -> string` | The whole path of a directory, such as Work:games/; "" is the current one. An empty text if there is none. |
| `floppy(drive, command, address, length, place) -> long` | For whole tracks: a command of trackdisk.device for drive 0 to 3, the address is chip memory. 2: read, 3: write, 4: write what waits, 9: motor (length 1 or 0), 11: format, 14: is no disk in the drive?, 15: is it write-protected? Less than 0: an error. |
| `alloc(bytes) -> long` | Memory full of zeros, or 0. It is given back at the end. |
| `alloc_chip(bytes) -> long` | Memory the chips can reach. |
| `free(address)` | Give it back earlier. |
| `free_memory() -> long` | Free bytes. |
| `addr(variable) -> long` | The address of a variable or array. |
| `peek(address) -> long` | Read a byte. |
| `peekw(address) -> long` | Read a word. |
| `peekl(address) -> long` | Read a long. |
| `poke(address, value)` | Write a byte. |
| `pokew(address, value)` | Write a word. |
| `pokel(address, value)` | Write a long. |
| `mem_copy(from, to, length)` | Copy memory; the areas may overlap. |
| `mem_fill(address, length, value)` | Fill memory with a byte. |

## Constants

`KEY_SPACE`, `KEY_RETURN`, `KEY_ESC`, `KEY_TAB`, `KEY_BACKSPACE`, `KEY_DEL`, `KEY_UP`, `KEY_DOWN`, `KEY_RIGHT`, `KEY_LEFT`, `KEY_F1`, `KEY_HELP`, `KEY_1`, `KEY_2`, `KEY_3`, `KEY_4`, `KEY_5`, `KEY_6`, `KEY_7`, `KEY_8`, `KEY_9`, `KEY_0`, `KEY_Q`, `KEY_W`, `KEY_E`, `KEY_R`, `KEY_T`, `KEY_Y`, `KEY_U`, `KEY_I`, `KEY_O`, `KEY_P`, `KEY_A`, `KEY_S`, `KEY_D`, `KEY_F`, `KEY_G`, `KEY_H`, `KEY_J`, `KEY_K`, `KEY_L`, `KEY_Z`, `KEY_X`, `KEY_C`, `KEY_V`, `KEY_B`, `KEY_N`, `KEY_M`, `KEY_F2`, `KEY_F3`, `KEY_F4`, `KEY_F5`, `KEY_F6`, `KEY_F7`, `KEY_F8`, `KEY_F9`, `KEY_F10`, `KEY_SHIFT`, `KEY_CTRL`, `KEY_ALT`, `KEY_LSHIFT`, `KEY_RSHIFT`, `KEY_LALT`, `KEY_RALT`, `KEY_LAMIGA`, `KEY_RAMIGA`, `JOY_UP`, `JOY_DOWN`, `JOY_LEFT`, `JOY_RIGHT`, `JOY_FIRE`, `BLACK`, `WHITE`, `RED`, `GREEN`, `BLUE`, `YELLOW`, `CYAN`, `MAGENTA`, `GREY`, `DARK_RED`, `DARK_GREEN`, `DARK_BLUE`, `ORANGE`, `PINK`, `BROWN`, `LIGHT_GREY`, `TRANSPARENT`, `FLIP_X`, `FLIP_Y`, `NOT_FOUND`, `WINDOW_CLOSE`, `WINDOW_SIZE`
