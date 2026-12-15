use crate::internal_prelude::*;

pub struct Face<T: Scalar>(Point3<T>, Point3<T>, Point3<T>);
impl<T: Scalar> Face<T> {
    pub fn new(p1: Point3<T>, p2: Point3<T>, p3: Point3<T>) -> Self {
        Self(p1, p2, p3)
    }

    pub fn from_mesh(mesh: super::Mesh<T>, p1: usize, p2: usize, p3: usize) -> Self {
        MeshFace::new(mesh, p1, p2, p3).into()
    }
}

#[derive(Clone)]
pub struct MeshFace<T: Scalar> {
    mesh: super::Mesh<T>,
    points: (usize, usize, usize),
}
impl<T: Scalar> MeshFace<T> {
    pub fn new(mesh: super::Mesh<T>, p1: usize, p2: usize, p3: usize) -> Self {
        Self {
            mesh,
            points: (p1, p2, p3)
        }
    }
}
impl<T: Scalar> Into<Face<T>> for MeshFace<T> {
    fn into(self) -> Face<T> {
        Face::new(self.mesh.vertex(self.points.0), self.mesh.vertex(self.points.0), self.mesh.vertex(self.points.0))
    }
}