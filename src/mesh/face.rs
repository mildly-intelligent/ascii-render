use crate::internal_prelude::*;

pub struct Face<T: Num>(pub Point3<T>, pub Point3<T>, pub Point3<T>);
impl<T: Num> Face<T> {
    pub fn new(p1: Point3<T>, p2: Point3<T>, p3: Point3<T>) -> Self {
        Self(p1, p2, p3)
    }

    pub fn cast<U: Num + simba::scalar::SupersetOf<T>>(&self) -> Face<U> {
        Face::new(self.0.cast(), self.1.cast(), self.2.cast())
    }
}

#[derive(Debug, Clone)]
pub struct IndexedFace(pub usize, pub usize, pub usize);
impl IndexedFace {
    pub fn new(p1: usize, p2: usize, p3: usize) -> Self {
        Self ( p1, p2, p3 )
    }

    pub fn into_raw<T: Num>(self, mesh: &super::Mesh<T>) -> Face<T> {
        Face (
            mesh.vertex(self.0),
            mesh.vertex(self.1),
            mesh.vertex(self.2),
        )
    }
}