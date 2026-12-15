use crate::{internal_prelude::*, mesh::face::Face};

mod face;

#[derive(Clone)]
struct PointCloud<T: Scalar>(Vec<Point3<T>>);
impl<T: Scalar> PointCloud<T> {
    pub fn new(points: Vec<(T, T, T)>) -> Self {
        Self(points.iter().map(|(x, y, z)| Point3::new(x.clone(),y.clone(),z.clone())).collect())
    }

    pub fn vertex(&self, id: usize) -> Point3<T> {
        self.0.get(id).unwrap().clone()
    }
}

#[derive(Clone)]
struct Mesh<T: Scalar> {
    points: PointCloud<T>,
    faces: Vec<face::MeshFace<T>>,
}
impl<T: Scalar> Mesh<T> {
    pub fn vertex(&self, id: usize) -> Point3<T> {
        self.points.vertex(id)
    }

    pub fn vertices(&self) -> Vec<Point3<T>> {
        self.points.0.iter().cloned().collect()
    }

    pub fn faces(&self) -> Vec<Face<T>> {
        self.faces.iter().map(|a| a.clone().into()).collect()
    }
}
impl<T: Scalar> Into<Matrix3xX<T>> for Mesh<T> {
    fn into(self) -> Matrix3xX<T> {
        let vertices: Vec<_> = self.vertices().iter().map(|a| a.coords.clone()).collect();
        Matrix3xX::from_columns(&vertices)
    }
}