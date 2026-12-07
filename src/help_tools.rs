use std::fmt::Debug;

pub trait VecTools<T: Debug + PartialEq>: Debug + PartialEq {
    type Vector: ?Sized;
    fn contains_vec(&self, vec: &Self::Vector) -> bool;
}

impl<T: Debug + PartialEq> VecTools<T> for Vec<T> {
    type Vector = Vec<T>;
    fn contains_vec(&self, vec: &Self::Vector) -> bool {
        for i in vec {
            if self.contains(&i) {
                return true;
            }
        }
        false
    }
}

impl<T: Debug + PartialEq> VecTools<T> for [T] {
    type Vector = [T];
    fn contains_vec(&self, vec: &Self::Vector) -> bool {
        for i in vec {
            if self.contains(&i) {
                return true;
            }
        }
        false
    }
}
