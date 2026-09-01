## uEmacs/rs

A new, very old editor.

This is uEmacs/PK 4.0, rewritten from scratch in Rust, in a real window,
with the same keybindings. Not *similar* keybindings. The same ones.

![uEmacs/rs in GNOME, editing src/editor.rs](docs/screenshot.png)

### Why does this exist?

Some people have been typing into uEmacs/PK since the late 1980s. Their
fingers know that `^Z` goes up a page, that `M-Z` saves everything and
leaves, that `^S` asks for a pattern and you finish it with ESC, and that
`M-F` lands on the *start* of the next word. Those fingers are not going
to be retrained, and nobody should try.

The C original keeps limping along, mostly so those fingers have somewhere
to go. It was written for 64kB machines and 1200 baud terminals. It is
proud of that, and it should be. But it is also a pile of global variables
that knows nothing about Unicode, Wayland, or anything that happened after
roughly 1996.

uEmacs/rs is the same editor for the same fingers, minus the crust:

 - The key table is transcribed from the original `ebind.h`, quirks and
   all. If a key does something different here, that is a bug.
 - The behaviour follows the original too: the kill buffer appends the same
   way, the mode line looks the same, the messages say the same things,
   and RET at the end of the last line still leaves you a blank line.
 - It is a proper desktop app, not a terminal in a window. It is made for
   Fedora and Ubuntu: it follows the GNOME settings for light or dark,
   your accent colour, and your interface and monospace fonts (Adwaita on
   Fedora, Yaru on Ubuntu), and changes along with them while it runs. On
   GNOME the title bar is libadwaita-style (via sctk-adwaita).
 - The editor core is plain Rust with no globals and no toolkit in it. The
   frontend hands it keys and paints the screen it returns, which means
   every command could run without a display.
 - It reads UTF-8 and doesn't fall over on it.

What it will not do is grow features that move your keys around. New
things only go on keys the original leaves unbound.

### Is it usable?

Not yet, unless your uemacs habits stay inside one window. This is a
prototype. Editing, motion, kill and yank, search and replace, files,
buffers, file locking and quitting all work the way you expect. The locks
are the same `flock()` the C original takes, so the two editors respect
each other: open a file in both and the second one asks "File in use,
override (y/n)?". Split windows, macros,
incremental search, paragraph fill, modes and startup files do not, yet:
the keys are bound and will tell you "not implemented yet" rather than
"(Key not bound)", so you at least know your fingers were right.

[TODO.md](TODO.md) has the full list.

### Building

You need a Rust toolchain (1.82 or newer) and a C linker. No GTK or
libadwaita development packages. On Fedora:

```bash
sudo dnf install rust cargo gcc
```

On Ubuntu, the packaged Rust is too old before 25.04, so use
[rustup](https://rustup.rs) and

```bash
sudo apt install build-essential
```

At runtime it uses what a stock Fedora Workstation or Ubuntu Desktop
install already has: Mesa, Wayland or X11, `gsettings`, fontconfig and the
desktop portal.

```bash
cargo build --release
```

### Credits

MicroEMACS was written by Dave G. Conroy and greatly modified by Daniel
M. Lawrence. uEmacs/PK is Petri H. Kutvonen's version of MicroEMACS 3.9e,
and has been kept alive for decades by Linus Torvalds and others because
their fingers would not let it die.

