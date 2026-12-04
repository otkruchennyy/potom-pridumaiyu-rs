use crate::document::base::Element;
use thiserror::Error;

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
    pub id: u32,
    pub color: MarkerColor,
    pub content: Vec<Element>,
}

enum ContentGroup {
    Group,
    Layer,
}

pub struct Group {
    pub id: u32,
    pub color: MarkerColor,
    pub content: Vec<ContentGroup>,
}

impl Group {
    fn delete(id: u32, mut root_group: &Group) {
        for el in &root_group.content {
            match el {
                ContentGroup::Group => ,
                ContentGroup::Layer =>,
            }
        }
    }
    /*

    получем корень -> нужно удалить по id

    структура выглядет так:
    1 слой - Group где нам нужно открыть content
    2 слой - root_group.content - это Vec<ContentGroup> то есть enum(ы), тут нужен match для обработки событий
    3 слой - если это Group => ищем в его .content, если же layer, то сравниваем id с нужным

    из всего следует, что фанкция - рекурсивная, а значит должна иметь под собой функцию поиска по id и вызывать себя каждый раз, как встречает группу в группе. пусть возвращает
    Result<(), DocumentError::IdNotFound>

    */
}

#[cfg(test)]
mod tests {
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
