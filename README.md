# CHIP-8 Emulator

This emulator replicates the CHIP-8 virtual machine and can run classic games like Tetris, Pong, Space Invaders, and more. Written in Rust with SDL2 for graphics rendering.

## Features

- ✅ CHIP-8 instruction set implementation
- ✅ Timing (CPU @ 700Hz, Timers @ 60Hz)
- ✅ Monochrome display rendering (64x32 pixels)
- ✅ Keyboard input support
- ✅ ROM loading and execution

## Prerequisites

- SDL2 library

### Installing SDL2

#### Windows
Download SDL2 development libraries from [libsdl.org](https://www.libsdl.org/download-2.0.php) and follow the [Rust-SDL2 setup instructions](https://github.com/Rust-SDL2/rust-sdl2#windows-msvc).

#### Linux (Ubuntu/Debian)
```
sudo apt-get install libsdl2-dev
```

## Building

Clone the repository and build the project:

```
git clone https://github.com/YOUR_USERNAME/chip8-emulator.git
cd chip8-emulator
cargo build --release
```

## Usage

Run the emulator with a ROM file:

```
cargo run --release -- <SCALE> <ROM_PATH>
```

### Parameters

- `SCALE`: Integer value for window scaling (e.g., 10 for 640x320 window)
- `ROM_PATH`: Path to the CHIP-8 ROM file

### Example

```
cargo run --release -- 10 roms/tetris.ch8
```

## Controls

### CHIP-8 Keypad Layout

The CHIP-8 has a 16-key hexadecimal keypad (0-F), mapped to your keyboard as follows:

```
CHIP-8 Keypad:          Your Keyboard:
┌─┬─┬─┬─┐              ┌─┬─┬─┬─┐
│1│2│3│C│              │1│2│3│4│
├─┼─┼─┼─┤              ├─┼─┼─┼─┤
│4│5│6│D│      →       │Q│W│E│R│
├─┼─┼─┼─┤              ├─┼─┼─┼─┤
│7│8│9│E│              │A│S│D│F│
├─┼─┼─┼─┤              ├─┼─┼─┼─┤
│A│0│B│F│              │Z│X│C│V│
└─┴─┴─┴─┘              └─┴─┴─┴─┘
```

**ESC**: Exit emulator

## Project Structure

```
chip8-emulator/
├── src/
│   ├── main.rs          # Entry point and main loop
│   ├── chip8.rs         # CHIP-8 emulator core logic
│   ├── instructions.rs  # All 35 CHIP-8 instructions
│   ├── platform.rs      # SDL2 rendering and input handling
│   └── constants.rs     # Global constants and configuration
├── Cargo.toml
└── README.md
```

## Technical details

### Timing
- **CPU Frequency**: ~700 Hz
- **Timer Frequency**: 60 Hz
- **Display**: 64x32 monochrome pixels

### Memory Map
- `0x000-0x1FF`: Reserved (interpreter/font data)
- `0x050-0x0A0`: Font set (built-in)
- `0x200-0xFFF`: Program ROM and work RAM

### Instruction Set
35 CHIP-8 instructions including:
- Display operations (clear, draw sprites)
- Flow control (jump, call, return)
- Arithmetic and logic operations
- Memory operations
- Timer operations
- Input handling

## Popular games you may try:
- Tetris
- Pong
- Space Invaders
- Breakout
- Pac-Man

## Roadmap

Potential future improvements:
- [ ] Sound/audio support
- [ ] Pause/Reset functionality
- [ ] SUPER-CHIP instruction set support
- [ ] Save/load state functionality
- [ ] ROM selection menu

## References

- [Cowgod's CHIP-8 Technical Reference](http://devernay.free.fr/hacks/chip8/C8TECH10.HTM)
- [CHIP-8 Wikipedia](https://en.wikipedia.org/wiki/CHIP-8)
- [Guide to making a CHIP-8 emulator](https://tobiasvl.github.io/blog/write-a-chip-8-emulator/)

## Author

I enjoy playing video games, especially retro games. Since emulators are currently the best way to play them, I wanted to try building my own. While my ultimate goal is to create an emulator for a console from my childhood, I decided to start with something simpler to explore emulator development with Rust. CHIP-8 seemed like the perfect starting point.
