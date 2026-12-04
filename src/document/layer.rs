use crate::document::base::Element;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MarkerColor {
    #[default]
    White,
    Red,
    Green,
    Blue,
}

impl MarkerColor {
    pub const fn rgb(self) -> (u8, u8, u8) {
        match self {
            MarkerColor::White => (255, 255, 255),
            MarkerColor::Red => (255, 0, 0),
            MarkerColor::Green => (0, 255, 0),
            MarkerColor::Blue => (0, 0, 255),
        }
    }
}

pub struct Layer {
    pub id: usize,
    pub color: MarkerColor,
    pub content: Vec<Element>,
}

pub struct Group{
    pub id: usize,
    pub color: MarkerColor,
    pub content: Vec<Layer>,
}

#[cfg(test)]
mod tests {
    use super::*
    use crate::document::base::IdCounter;

    #[test]
    fn first_id_is_one() {
        let mut counter = IdCounter::new();
        assert_eq!(counter.next(), 1);
    }

    #[test]
    fn ids_are_sequential() {
        let mut counter = IdCounter::new();
        assert_eq!(counter.next(), 1);
        assert_eq!(counter.next(), 2);
        assert_eq!(counter.next(), 3);
    }
}
