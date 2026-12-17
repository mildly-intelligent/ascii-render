use crate::internal_prelude::*;

#[derive(Clone, PartialEq)]
pub struct Face<T: Num> (pub Point3<T>, pub Point3<T>, pub Point3<T>);
impl<T: Num> Face<T> {
    pub fn new(p1: Point3<T>, p2: Point3<T>, p3: Point3<T>) -> Self {
        Self(p1, p2, p3)
    }

    pub fn cast<U: Num + simba::scalar::SupersetOf<T>>(&self) -> Face<U> {
        Face::new(self.0.cast(), self.1.cast(), self.2.cast())
    }

    pub fn center(&self) -> Point3<T> {
        ((self.0.coords + self.1.coords + self.2.coords) / T::from_f64(3.).unwrap()).into()
    }

    pub fn normal(&self) -> Vector3<T> {
        let a = self.0 - self.2;
        let b = self.1 - self.2;
        b.cross(&a).normalize()
    }
}
impl<T: Num> PartialOrd for Face<T> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.center().z.partial_cmp(&other.center().z)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct IndexedFace(pub usize, pub usize, pub usize);
impl IndexedFace {
    pub fn new(p1: usize, p2: usize, p3: usize) -> Self {
        Self ( p1, p2, p3 )
    }

    pub fn into_raw<T: Num>(self, mesh: &super::Mesh<T>) -> Face<T> {
        let p1 = mesh.vertex(self.0);
        let p2 = mesh.vertex(self.1);
        let p3 = mesh.vertex(self.2);
        Face(p1, p2, p3)
    }

    pub fn normal<T: Num>(&self, mesh: &Mesh<T>) -> Vector3<T> {
        let a = mesh.vertex(self.0) - mesh.vertex(self.2);
        let b = mesh.vertex(self.1) - mesh.vertex(self.2);
        b.cross(&a).normalize()
    }
}