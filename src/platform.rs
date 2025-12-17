/**
 *  SDL2 management, window, render and input
 */ 

use sdl2::{
    event::Event,
    keyboard::Keycode,
    pixels::PixelFormatEnum,
    render::{Canvas, TextureCreator},
    video::{Window, WindowContext},
};

pub struct Platform {
    canvas: Canvas<Window>,
    texture_creator: TextureCreator<WindowContext>,
    event_pump: sdl2::EventPump,
    texture_width: u32,
    texture_height: u32, 
}

impl Platform {
    pub fn new (
        title: &str, 
        window_width: u32, 
        window_height: u32, 
        texture_width: u32, 
        texture_height: u32
    ) -> Result<Self, String> {
        let sdl_context = sdl2::init()?;
        let video_subsystem = sdl_context.video()?;
        let event_pump = sdl_context.event_pump()?;
        
        let window = video_subsystem
            .window(title, window_width, window_height)
            .position_centered()
            .build()
            .map_err(|e| e.to_string())?;

        let canvas = window
            .into_canvas()
            .accelerated()
            .build()
            .map_err(|e| e.to_string())?;
        
        let texture_creator = canvas.texture_creator(); 

        Ok(Self {
            canvas,
            texture_creator,
            event_pump,
            texture_width,
            texture_height,
        })
    }

    pub fn update(&mut self, buffer: &[u8])  -> Result<(), String> {
        // Gray scale conversion (0x00/0xFF) to RGB
        let mut rgb_buffer = vec![0u8; (self.texture_width * self.texture_height * 3) as usize];
        for i in 0..(self.texture_width * self.texture_height) as usize {
            let pixel = buffer[i];
            let idx = i * 3;
            rgb_buffer[idx] = pixel;         // R
            rgb_buffer[idx + 1] = pixel;     // G
            rgb_buffer[idx + 2] = pixel;     // B
        }

         let mut texture = self
            .texture_creator
            .create_texture_streaming(
                PixelFormatEnum::RGB24, 
                self.texture_width, 
                self.texture_height
            ).map_err(|e| e.to_string())?;
        
        texture
            .update(None, &rgb_buffer, (self.texture_width * 3) as usize)
            .map_err(|e| e.to_string())?;

        self.canvas.clear();
        let (win_width, win_height) = self.canvas.output_size()?;
        let dest_rect = sdl2::rect::Rect::new(0, 0, win_width, win_height);
        self.canvas.copy(&texture, None, Some(dest_rect))?;
        self.canvas.present();

        Ok(())
    }

    pub fn process_input(&mut self, keys: &mut [u8; 16]) -> bool {
        let events: Vec<_> = self.event_pump.poll_iter().collect();
        for event in events {
            match event {
                Event::Quit { .. } => return true,
                Event::KeyDown { keycode: Some(k),  ..} => {
                    if k == Keycode::Escape {
                        return true;
                    }
                    if let Some(i) = self.map_keycode(k) {
                        keys[i] = 1;        
                    }
                }
                Event::KeyUp { keycode: Some(k), .. } => {
                    if let Some(i) = self.map_keycode(k) {
                        keys[i] = 0;
                    }
                }
                _ => {}
            }
        }
        return false;
    }

    fn map_keycode(&mut self, k: Keycode) -> Option<usize> {
        match k {
            Keycode::Num1 => Some(0x1),
            Keycode::Num2 => Some(0x2),
            Keycode::Num3 => Some(0x3),
            Keycode::Num4 => Some(0xC),
            Keycode::Q => Some(0x4),
            Keycode::W => Some(0x5),
            Keycode::E => Some(0x6),
            Keycode::R => Some(0xD),
            Keycode::A => Some(0x7),
            Keycode::S => Some(0x8),
            Keycode::D => Some(0x9),
            Keycode::F => Some(0xE),
            Keycode::Z => Some(0xA),
            Keycode::X => Some(0x0),
            Keycode::C => Some(0xB),
            Keycode::V => Some(0xF),
            _ => None
        }
    }
}