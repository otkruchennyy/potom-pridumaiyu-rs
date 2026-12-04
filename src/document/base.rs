#[derive(Debug)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Debug)]
pub struct Transform {
    pub x: f32,
    pub y: f32,
    pub scale: f32,
    pub rotation: f32, // градусы
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            scale: 1.0,
            rotation: 0.0,
        }
    }
}

#[derive(Debug)]
pub struct IdCounter {
    pub next_id: u32,
}

impl IdCounter {
    pub fn new() -> Self {
        IdCounter { next_id: 0 }
    }
    pub fn next(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id
    }
}
