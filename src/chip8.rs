use std::fs::File;
use std::io::{self, Read};
use rand::thread_rng;
use rand::distributions::{Distribution, Uniform};

use crate::constants::*;

pub struct Chip8 {
    pub registers: [u8; 16],
    pub memory: [u8; 4096],
    pub index: usize,
    pub pc: u16,
    pub stack: [u16; 16],
    pub sp: usize,
    pub delay_timer: u8,
    pub sound_timer: u8,
    pub keypad: [u8; 16],
    pub video: [u8; (DISP_WIDTH*DISP_HEIGHT) as usize],
    pub opcode: u16,
}

impl Chip8 {
    pub fn new() -> Self {
        let mut instance = Self { 
            registers : [0; 16],
            memory : [0; 4096],
            index : 0,
            pc : START_ADDRESS as u16,
            stack : [0; 16],
            sp : 0,
            delay_timer : 0,
            sound_timer : 0,
            keypad : [0; 16],
            video : [0; (DISP_WIDTH*DISP_HEIGHT) as usize],
            opcode: 0,
        };
        instance.initialize_font_memory();
        instance
    }

    fn initialize_font_memory(&mut self) {
        for i in 0..FONTSET_SIZE {
            self.memory[FONTSET_START_ADDRESS + i] = FONTSET[i];
        }
    }

    pub fn load_rom(&mut self, filename: &str) -> io::Result<()> {
        let mut file = File::open(filename)?;
        let mut buffer = Vec::new();
        file.read_to_end(&mut buffer)?;
        let end = START_ADDRESS + buffer.len();
        self.memory[START_ADDRESS..end].copy_from_slice(&buffer);
        println!("ROM was loaded successfully with size: {} bytes", buffer.len());
        Ok(())
    }

    pub(crate) fn get_random_byte(&mut self) -> u8 {
        let mut rand_gen = thread_rng();
        let rand_byte = Uniform::from(0..=255);
        rand_byte.sample(&mut rand_gen)
    }

    pub fn cycle (&mut self)  {
        // CPU cycle
        self.opcode = ((self.memory[self.pc as usize] as u16) << 8) |
                       (self.memory[(self.pc + 1) as usize] as u16);
        self.pc += 2;
        // Decode and execute
        self.execute_instruction();
    }

    fn execute_instruction(&mut self) {
        match self.opcode & 0xF000 {
            0x0000 => match self.opcode {
                0x00E0 => self.op_00e0(),
                0x00EE => self.op_00ee(),
                _ => panic!("Unknown 0x0000 opcode: {:04X}", self.opcode),
            },

            0x1000 => self.op_1nnn(),
            0x2000 => self.op_2nnn(),
            0x3000 => self.op_3xkk(),
            0x4000 => self.op_4xkk(),
            0x5000 => self.op_5xy0(),
            0x6000 => self.op_6xkk(),
            0x7000 => self.op_7xkk(),

            0x8000 => match self.opcode & 0x000F {
                0x0 => self.op_8xy0(),
                0x1 => self.op_8xy1(),
                0x2 => self.op_8xy2(),
                0x3 => self.op_8xy3(),
                0x4 => self.op_8xy4(),
                0x5 => self.op_8xy5(),
                0x6 => self.op_8xy6(),
                0x7 => self.op_8xy7(),
                0xE => self.op_8xye(),
                _ => panic!("Unknown 0x8000 opcode: {:04X}", self.opcode),
            },

            0x9000 => self.op_9xy0(),
            0xA000 => self.op_annn(),
            0xB000 => self.op_bnnn(),
            0xC000 => self.op_cxkk(),
            0xD000 => self.op_dxyn(),

            0xE000 => match self.opcode & 0x00FF {
                0x9E => self.op_ex9e(),
                0xA1 => self.op_exa1(),
                _ => panic!("Unknown 0xE000 opcode: {:04X}", self.opcode),
            },

            0xF000 => match self.opcode & 0x00FF {
                0x07 => self.op_fx07(),
                0x0A => self.op_fx0a(),
                0x15 => self.op_fx15(),
                0x18 => self.op_fx18(),
                0x1E => self.op_fx1e(),
                0x29 => self.op_fx29(),
                0x33 => self.op_fx33(),
                0x55 => self.op_fx55(),
                0x65 => self.op_fx65(),
                _ => panic!("Unknown 0xF000 opcode: {:04X}", self.opcode),
            },

            _ => panic!("Unknown opcode: {:04X}", self.opcode),
        }
    }

    pub fn update_timers(&mut self) {
        if self.delay_timer > 0 {
            self.delay_timer -= 1;
        }

        if self.sound_timer > 0 {
            self.sound_timer -= 1;
        }
    }

    pub fn get_video_buffer(&self) -> &[u8] {
        &self.video
    }
}


impl Default for Chip8 {
    fn default() -> Self {
        Self::new()
    }
}