use crate::{internal_prelude::*, mesh::face::{Face, IndexedFace}};

use std::ops::{AddAssign, MulAssign};
use num_traits::identities::{One,Zero};

mod face;

#[derive(Clone)]
pub struct PointCloud<T: Scalar>(Vec<Point3<T>>);
impl<T> PointCloud<T> where T
    : Scalar
    + Zero + One
    + AddAssign + MulAssign
{
    pub fn new(points: &[(T, T, T)]) -> Self {
        Self(points.iter().map(|(x, y, z)| Point3::new(x.clone(),y.clone(),z.clone())).collect())
    }

    pub fn vertex(&self, id: usize) -> Point3<T> {
        self.0.get(id).unwrap().clone()
    }

    pub fn transform(&self, mat: &Matrix4<T>) -> Self {
        let mut points = Vec::new();

        for v in self.0.iter() {
            let p = v.to_homogeneous();
            points.push(mat * p);
        }

        let points = points.iter().map(|a| (a.x.clone(), a.y.clone(), a.z.clone())).collect::<Vec<_>>();

        Self::new(&points)
    }
}

#[derive(Clone)]
pub struct Mesh<T> where T
  : Scalar
  + Zero + One
  + AddAssign + MulAssign
{
    pub points: PointCloud<T>,
    pub faces: Vec<face::IndexedFace>,
}
impl<T> Mesh<T> where T
  : Scalar
  + Zero + One
  + AddAssign + MulAssign
{
    pub fn new(points: PointCloud<T>) -> Self {
        Self {
            points,
            faces: Vec::new(),
        }
    }

    pub fn add_tri(mut self, p1: usize, p2: usize, p3: usize) -> Self {
        self.faces.push(
            IndexedFace::new(p1, p2, p3)
        );

        self
    }

    pub fn add_face(mut self, points: &[usize]) -> Self {
        // hope the points are coplanar
        for i in 0..points.len()-2 {
            self = self.add_tri(
                points[i],
                points[i+1],
                points[i+2],
            )
        }

        self
    }

    pub fn vertex(&self, id: usize) -> Point3<T> {
        self.points.vertex(id)
    }

    pub fn vertices(&self) -> Vec<Point3<T>> {
        self.points.0.iter().cloned().collect()
    }

    pub fn faces(&self) -> Vec<Face<T>> {
        self.faces.iter().map(|a| a.clone().into_raw(self)).collect()
    }
}
impl<T> Into<Matrix3xX<T>> for Mesh<T> where T
  : Scalar
  + Zero + One
  + AddAssign + MulAssign
{
    fn into(self) -> Matrix3xX<T> {
        let vertices: Vec<_> = self.vertices().iter().map(|a| a.coords.clone()).collect();
        Matrix3xX::from_columns(&vertices)
    }
}