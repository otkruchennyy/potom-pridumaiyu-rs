#[derive(Debug)]
pub struct Triangle {
    pub dot_a: f32,
    pub dot_b: f32,
    pub dot_c: f32,
    pub center: f32,
    pub opacity: u8,
}

#[derive(Debug)]
pub struct Circle {
    pub radius: f32,
    pub center: f32,
    pub opacity: f32,
}
