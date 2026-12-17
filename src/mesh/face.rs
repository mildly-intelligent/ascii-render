use crate::internal_prelude::*;

pub struct Face<T: Num> {
    pub points: (Point3<T>, Point3<T>, Point3<T>),
    pub normal: Vector3<T>,
}
impl<T: Num> Face<T> {
    pub fn new(p1: Point3<T>, p2: Point3<T>, p3: Point3<T>, normal: Vector3<T>) -> Self {
        Self {
            points: (p1, p2, p3),
            normal,
        }
    }

    pub fn cast<U: Num + simba::scalar::SupersetOf<T>>(&self) -> Face<U> {
        Face::new(self.points.0.cast(), self.points.1.cast(), self.points.2.cast(), self.normal.cast())
    }
}

#[derive(Debug, Clone)]
pub struct IndexedFace(pub usize, pub usize, pub usize);
impl IndexedFace {
    pub fn new(p1: usize, p2: usize, p3: usize) -> Self {
        Self ( p1, p2, p3 )
    }

    pub fn into_raw<T: Num>(self, mesh: &super::Mesh<T>) -> Face<T> {
        let p1 = mesh.vertex(self.0);
        let p2 = mesh.vertex(self.1);
        let p3 = mesh.vertex(self.2);
        let a = p2 - p1;
        let b = p3 - p1;
        let normal = a.cross(&b);
        Face {
            points: (p1, p2, p3),
            normal,
        }
    }
}