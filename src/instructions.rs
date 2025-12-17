/**
 * CHIP-8 instructions implementation
 */

use crate::chip8::Chip8;
use crate::constants::{DISP_HEIGHT, DISP_WIDTH, FONTSET_START_ADDRESS};

impl Chip8 {
    pub(crate) fn op_00e0(&mut self) {
        self.video.fill(0);
    }

    pub(crate) fn op_00ee(&mut self) {
        self.sp -= 1;
        self.pc = self.stack[self.sp];
    }

    pub(crate) fn op_1nnn(&mut self) {
        let addr: u16 = self.opcode & 0x0FFF;
        self.pc = addr;
    }

    pub(crate) fn op_2nnn(&mut self) {
        let addr: u16 = self.opcode & 0x0FFF;
        self.stack[self.sp] = self.pc;
        self.sp += 1;
        self.pc = addr;
    }

    pub(crate) fn op_3xkk(&mut self) {
        let vx: usize = ((self.opcode & 0x0F00) >> 8) as usize;
        let byte: u8 = (self.opcode & 0x00FF) as u8;
        if self.registers[vx] == byte {
            self.pc += 2;
        }
    }

    pub(crate) fn op_4xkk (&mut self) {
        let vx: usize = ((self.opcode & 0x0F00) >> 8) as usize;
        let byte: u8 = (self.opcode & 0x00FF) as u8;
        if self.registers[vx] != byte {
            self.pc += 2;
        }
    }

    pub(crate) fn op_5xy0(&mut self) {
        let vx: usize = ((self.opcode & 0x0F00) >> 8) as usize;
        let vy: usize = ((self.opcode & 0x00F0) >> 4) as usize;
        if self.registers[vx] == self.registers[vy] {
            self.pc += 2;
        }
    }

    pub(crate) fn op_6xkk(&mut self) {
        let vx: usize = ((self.opcode & 0x0F00) >> 8) as usize;
        let byte: u8 = (self.opcode & 0x00FF) as u8;
        self.registers[vx] = byte;
    }

    pub(crate) fn op_7xkk (&mut self) {
        let vx: usize = ((self.opcode & 0x0F00) >> 8) as usize;
        let byte: u8 = (self.opcode & 0x00FF) as u8;
        self.registers[vx] = self.registers[vx].wrapping_add(byte);
    }

    pub(crate) fn op_8xy0(&mut self) {
        let vx: usize = ((self.opcode & 0x0F00) >> 8) as usize;
        let vy: usize = ((self.opcode & 0x00F0) >> 4) as usize;
        self.registers[vx] = self.registers[vy];
    }

    pub(crate) fn op_8xy1(&mut self) {
        let vx: usize = ((self.opcode & 0x0F00) >> 8) as usize;
        let vy: usize = ((self.opcode & 0x00F0) >> 4) as usize;
        self.registers[vx] |= self.registers[vy];
    }

    pub(crate) fn op_8xy2(&mut self) {
        let vx: usize = ((self.opcode & 0x0F00) >> 8) as usize;
        let vy: usize = ((self.opcode & 0x00F0) >> 4) as usize;
        self.registers[vx] &= self.registers[vy];
    }

    pub(crate) fn op_8xy3(&mut self) {
        let vx: usize = ((self.opcode & 0x0F00) >> 8) as usize;
        let vy: usize = ((self.opcode & 0x00F0) >> 4) as usize;
        self.registers[vx] ^= self.registers[vy];
    }

    pub(crate) fn op_8xy4(&mut self) {
        let vx: usize = ((self.opcode & 0x0F00) >> 8) as usize;
        let vy: usize = ((self.opcode & 0x00F0) >> 4) as usize;
        let sum: u16 = self.registers[vx] as u16 + self.registers[vy] as u16;
        if sum > 255 {
            self.registers[0xF] = 1;
        }
        else {
            self.registers[0xF] = 0;
        }
        self.registers[vx] = (sum & 0xFF) as u8;
    }

    pub(crate) fn op_8xy5(&mut self) {
        let vx: usize = ((self.opcode & 0x0F00) >> 8) as usize;
        let vy: usize = ((self.opcode & 0x00F0) >> 4) as usize;
        if self.registers[vx] > self.registers[vy] {
            self.registers[0xF] = 1;
        }
        else {
            self.registers[0xF] = 0;
        }
        self.registers[vx] = self.registers[vx].wrapping_sub(self.registers[vy]);
    }

    pub(crate) fn op_8xy6(&mut self) {
        let vx: usize = ((self.opcode & 0x0F00) >> 8) as usize;
        self.registers[0xF] = self.registers[vx] & 0x1;
        self.registers[vx] >>= 1;
    }

    pub(crate) fn op_8xy7(&mut self) {
        let vx: usize = ((self.opcode & 0x0F00) >> 8) as usize;
        let vy: usize = ((self.opcode & 0x00F0) >> 4) as usize;
        if self.registers[vx] < self.registers[vy] {
            self.registers[0xF] = 1;
        }
        else {
            self.registers[0xF] = 0;
        }
        self.registers[vx] = self.registers[vy] - self.registers[vx];
    }

    pub(crate) fn op_8xye(&mut self) {
        let vx: usize = ((self.opcode & 0x0F00) >> 8) as usize;
        self.registers[0xF] = (self.registers[vx] & 0x80) >> 7;
        self.registers[vx] <<= 1;
    }

    pub(crate) fn op_9xy0(&mut self) {
        let vx: usize = ((self.opcode & 0x0F00) >> 8) as usize;
        let vy: usize = ((self.opcode & 0x00F0) >> 4) as usize;
        if self.registers[vx] != self.registers[vy] {
            self.pc += 2;
        }
    }

    pub(crate) fn op_annn(&mut self) {
        let addr: usize = (self.opcode & 0x0FFF) as usize;
        self.index = addr;
    }

    pub(crate) fn op_bnnn(&mut self) {
        let addr: u16 = self.opcode & 0x0FFF;
        self.pc = self.registers[0] as u16 + addr;
    }

    pub(crate) fn op_cxkk(&mut self) {
        let vx: usize = ((self.opcode & 0x0F00) >> 8) as usize;
        let byte: u8 = (self.opcode & 0x00FF) as u8;
        self.registers[vx] = self.get_random_byte() & byte;
    }

    pub(crate) fn op_dxyn(&mut self) {
        let vx: usize = ((self.opcode & 0x0F00) >> 8) as usize;
        let vy: usize = ((self.opcode & 0x00F0) >> 4) as usize;
        let height: usize = (self.opcode & 0x000F) as usize;
        // Avoid going beyond the boundaries
        let x_pos: usize = (self.registers[vx] as u16 % DISP_WIDTH) as usize;
        let y_pos: usize = (self.registers[vy] as u16 % DISP_HEIGHT) as usize;

        self.registers[0xF] = 0;
        for row in 0..height {
            let sprite_byte: u8 = self.memory[self.index + row];
            for col in 0..8 {
                let sprite_pixel = sprite_byte & (0x80 >> col);
                if sprite_pixel != 0 {
                    let x = (x_pos + col) % DISP_WIDTH as usize;
                    let y = (y_pos + row) % DISP_HEIGHT as usize;
                    let index = y * DISP_WIDTH as usize + x;
                    if self.video[index] == 0xFF {
                        self.registers[0xF] = 1;
                    }
                    self.video[index] ^= 0xFF;
                }
            }
        }      
    }

    pub(crate) fn op_ex9e(&mut self) {
        let vx: usize = ((self.opcode & 0x0F00) >> 8) as usize;
        let key: usize = self.registers[vx] as usize;
        if self.keypad[key] != 0 {
            self.pc += 2;
        }
    }

    pub(crate) fn op_exa1(&mut self) {
        let vx: usize = ((self.opcode & 0x0F00) >> 8) as usize;
        let key: usize = self.registers[vx] as usize;
        if self.keypad[key] == 0 {
            self.pc += 2;
        }
    }

    pub(crate) fn op_fx07(&mut self) {
        let vx: usize = ((self.opcode & 0x0F00) >> 8) as usize;
        self.registers[vx] = self.delay_timer;
    }

    pub(crate) fn op_fx0a(&mut self) {
        let vx: usize = ((self.opcode & 0x0F00) >> 8) as usize;
        // Find first pressed key
        if let Some(key) = self.keypad.iter().position(|&k| k != 0) {
            self.registers[vx] = key as u8;
        } else {    // No key was pressed
            self.pc -= 2;
        }
    }

    pub(crate) fn op_fx15 (&mut self) {
        let vx: usize = ((self.opcode & 0x0F00) >> 8) as usize;
        self.delay_timer = self.registers[vx];
    }

    pub(crate) fn op_fx18 (&mut self) {
        let vx: usize = ((self.opcode & 0x0F00) >> 8) as usize;
        self.sound_timer = self.registers[vx];
    }

    pub(crate) fn op_fx1e(&mut self) {
        let vx: usize = ((self.opcode & 0x0F00) >> 8) as usize;
        self.index += self.registers[vx] as usize;
    }

    pub(crate) fn op_fx29(&mut self) {
        let vx: usize = ((self.opcode & 0x0F00) >> 8) as usize;
        let digit: u8 = self.registers[vx];
        self.index = FONTSET_START_ADDRESS + (5 * digit as usize);
    }

    pub(crate) fn op_fx33(&mut self) {
        let vx: usize = ((self.opcode & 0x0F00) >> 8) as usize;
        let mut value: u8 = self.registers[vx];
        self.memory[self.index + 2] = value % 10;
        value /= 10;
        self.memory[self.index + 1] = value % 10;
        value /= 10;
        self.memory[self.index] = value % 10;
    }

    pub(crate) fn op_fx55(&mut self) {
        let vx: usize = ((self.opcode & 0x0F00) >> 8) as usize;
        for i in 0..=vx {
            self.memory[self.index + i] = self.registers[i];
        }
    }

    pub(crate) fn op_fx65(&mut self) {
        let vx: usize = ((self.opcode & 0x0F00) >> 8) as usize;
        for i in 0..=vx {
            self.registers[i] = self.memory[self.index + i];
        }
    }


}