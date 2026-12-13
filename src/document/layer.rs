use crate::document::base::Transform;
use crate::document::geometry_operations::{Circle, Triangle};
use crate::error::DocumentError;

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

#[derive(Debug)]
pub enum Element {
    Triangle(Triangle),
    Circle(Circle),
}

#[derive(Debug)]
pub struct Layer {
    pub id: u32,
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub transform: Transform,
    pub color: MarkerColor,
    pub content: Vec<Element>,
}

#[derive(Debug)]
pub enum ContentGroup {
    Group(Group),
    Layer(Layer),
}

impl ContentGroup {
    pub fn id(&self) -> u32 {
        match self {
            ContentGroup::Group(g) => g.id,
            ContentGroup::Layer(l) => l.id,
        }
    }
}

#[derive(Debug)]
pub struct Group {
    pub id: u32,
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub transform: Transform,
    pub color: MarkerColor,
    pub content: Vec<ContentGroup>,
}

impl Group {
    pub fn take(&mut self, id: u32) -> Result<ContentGroup, DocumentError> {
        let mut delete_index = None;
        for (i, el) in self.content.iter_mut().enumerate() {
            if el.id() == id {
                delete_index = Some(i);
                break;
            } else if let ContentGroup::Group(group) = el {
                if let Ok(el) = group.take(id) { return Ok(el); }
            }
        }
        let i = delete_index.ok_or(DocumentError::IdNotFound(id))?;
        Ok(self.content.remove(i))
    }

    pub fn find_group_mut(&mut self, id: u32) -> Option<&mut Group> {
        if self.id == id {
            return Some(self);
        }
        for el in self.content.iter_mut() {
            if let ContentGroup::Group(group) = el {
                if let Some(found) = group.find_group_mut(id) {
                    return Some(found);
                }
            }
        }
        None
    }

    pub fn add(&mut self, element: ContentGroup, target_group_id: u32, index: u32) -> Result<(), DocumentError> {
        let current_group = self.find_group_mut(target_group_id).ok_or(DocumentError::IdNotFound(target_group_id))?;
        if index as usize > current_group.content.len() {Err(DocumentError::IdOutOfRange(index))} else {
            current_group.content.insert(index as usize, element);
            Ok(())
        }

    }

    pub fn delete(&mut self, id: u32) -> Result<(), DocumentError> {
        self.take(id)?;
        Ok(())
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::document::base::IdCounter;
    use crate::document::base::Transform;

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

    #[test]
    fn delete_layer_from_group() {
        let mut root = Group {
            id: 1,
            name: "Root".to_string(),
            visible: true,
            locked: false,
            transform: Transform::default(),
            color: MarkerColor::White,
            content: vec![ContentGroup::Layer(Layer {
                id: 10,
                name: "Background".to_string(),
                visible: true,
                locked: false,
                transform: Transform::default(),
                color: MarkerColor::Blue,
                content: Vec::new(),
            })],
        };

        assert_eq!(root.content.len(), 1);
        assert!(root.delete(10).is_ok());
        assert_eq!(root.content.len(), 0);

        assert!(root.delete(10).is_err());
        assert_eq!(root.content.len(), 0);
    }

    #[test]
    fn delete_group_with_layer_inside() {
        let mut root = Group {
            id: 1,
            name: "Root".to_string(),
            visible: true,
            locked: false,
            transform: Transform::default(),
            color: MarkerColor::White,
            content: vec![ContentGroup::Group(Group {
                id: 2,
                name: "Mid".to_string(),
                visible: true,
                locked: false,
                transform: Transform::default(),
                color: MarkerColor::Red,
                content: vec![ContentGroup::Layer(Layer {
                    id: 20,
                    name: "Mid Layer".to_string(),
                    visible: true,
                    locked: false,
                    transform: Transform::default(),
                    color: MarkerColor::Blue,
                    content: Vec::new(),
                })],
            })],
        };

        assert_eq!(root.content.len(), 1);

        // удаляем Group в .content есть layer с id =  20
        assert!(root.delete(2).is_ok());
        assert_eq!(root.content.len(), 0);

        assert!(root.delete(20).is_err());
    }

    #[test]
    fn delete_nested_layer_three_levels() {
        // Root(1) -> Group(2) -> Group(3) -> Layer(30), Layer(31)
        let mut root = Group {
            id: 1,
            name: "Root".to_string(),
            visible: true,
            locked: false,
            transform: Transform::default(),
            color: MarkerColor::White,
            content: vec![ContentGroup::Group(Group {
                id: 2,
                name: "Mid".to_string(),
                visible: true,
                locked: false,
                transform: Transform::default(),
                color: MarkerColor::Red,
                content: vec![ContentGroup::Group(Group {
                    id: 3,
                    name: "Deep".to_string(),
                    visible: true,
                    locked: false,
                    transform: Transform::default(),
                    color: MarkerColor::Green,
                    content: vec![
                        ContentGroup::Layer(Layer {
                            id: 30,
                            name: "Deep A".to_string(),
                            visible: true,
                            locked: false,
                            transform: Transform::default(),
                            color: MarkerColor::Green,
                            content: Vec::new(),
                        }),
                        ContentGroup::Layer(Layer {
                            id: 31,
                            name: "Deep B".to_string(),
                            visible: true,
                            locked: false,
                            transform: Transform::default(),
                            color: MarkerColor::Red,
                            content: Vec::new(),
                        }),
                    ],
                })],
            })],
        };

        assert!(root.delete(31).is_ok());

        let mid = match &root.content[0] {
            ContentGroup::Group(g) => g,
            _ => panic!(),
        };
        let deep = match &mid.content[0] {
            ContentGroup::Group(g) => g,
            _ => panic!(),
        };

        assert_eq!(deep.content.len(), 1);
        match &deep.content[0] {
            ContentGroup::Layer(l) => assert_eq!(l.id, 30),
            _ => panic!(),
        }

        assert!(root.delete(31).is_err());
    }
}
