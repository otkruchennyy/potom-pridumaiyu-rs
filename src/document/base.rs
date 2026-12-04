pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

pub enum Element {}

pub struct IdCounter {
    pub next_id: usize,
}

impl IdCounter {
    pub fn new() -> Self {
        IdCounter { next_id: 0 }
    }
    pub fn next(&mut self) -> usize {
        self.next_id += 1;
        self.next_id
    }
}
