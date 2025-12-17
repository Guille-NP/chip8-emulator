mod constants;
mod chip8;
mod platform;
mod instructions;

use std::env;
use std::process;
use std::time::{Duration, Instant};

use constants::*;
use chip8::Chip8;
use platform::Platform;

fn main() {
    // Args parsing
    let config = match parse_args() {
        Ok(config) => config,
        Err(e) => {
            eprintln!("Error: {}", e);
            print_usage();
            process::exit(1);
        }
    };

    // Platform init
    let mut platform = Platform::new(
        "CHIP-8 Emulator",
        DISP_WIDTH as u32 * config.video_scale,
        DISP_HEIGHT as u32 * config.video_scale,
        DISP_WIDTH as u32,
        DISP_HEIGHT as u32,
    )
    .unwrap_or_else(|e| {
        eprintln!("Failed to initialize platform: {}", e);
        process::exit(1);
    });

    // Emulator init
    let mut chip8 = Chip8::new();
    chip8.load_rom(&config.rom_path).unwrap_or_else(|e| {
        eprintln!("Failed to load ROM: {}", e);
        process::exit(1);
    });

    run_emulator(&mut chip8, &mut platform);
}



struct Config {
    video_scale: u32,
    rom_path: String,
}

fn parse_args() -> Result<Config, String> {
    let args: Vec<String> = env::args().collect();

    if args.len() != 3 {
        return Err("Invalid number of arguments".to_string());
    }

    let video_scale = args[1]
        .parse::<u32>()
        .map_err(|_| "Invalid scale value")?;

    let rom_path = args[2].clone();

    Ok(Config {
        video_scale,
        rom_path,
    })
}

fn print_usage() {
    eprintln!("Usage: chip8_emulator <Scale> <ROM>");
    eprintln!("  Scale: Video scale factor (e.g., 10)");
    eprintln!("  ROM:   Path to CHIP-8 ROM file");
    eprintln!("\nExample: chip8_emulator 10 roms/tetris.ch8");
}

/// Emulator main loop
fn run_emulator(chip8: &mut Chip8, platform: &mut Platform) {
    let mut last_cycle_time = Instant::now();
    let mut last_timer_time = Instant::now();
    
    let cycle_delay = Duration::from_micros(CYCLE_DELAY_MICROS);
    let timer_delay = Duration::from_micros(TIMER_DELAY_MICROS);

    loop {
        let current_time = Instant::now();

        // Input process
        if platform.process_input(&mut chip8.keypad) {
            println!("Exiting emulator...");
            break;
        }
        // ~700Hz CPU cycles
        if current_time.duration_since(last_cycle_time) >= cycle_delay {
            last_cycle_time = current_time;
            chip8.cycle();
            
            // Update screen
            if let Err(e) = platform.update(chip8.get_video_buffer()) {
                eprintln!("Failed to update display: {}", e);
                break;
            }
        }
        // 60Hz timers update
        if current_time.duration_since(last_timer_time) >= timer_delay {
            last_timer_time = current_time;
            chip8.update_timers();
        }
        std::thread::sleep(Duration::from_micros(100));
    }
}