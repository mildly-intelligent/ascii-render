use std::{fmt::Display};

use crate::{internal_prelude::*, mesh::face::{Face, IndexedFace}, project::Camera};

mod face;
pub mod utils;

#[derive(Debug, Clone)]
pub struct PointCloud<T: Num>(pub Vec<Point3<T>>);
impl<T: Num> PointCloud<T> {
    pub fn new(points: &[(T, T, T)]) -> Self {
        Self(points.iter().map(|(x, y, z)| Point3::new(x.clone(),y.clone(),z.clone())).collect())
    }

    pub fn vertex(&self, id: usize) -> Point3<T> {
        self.0.get(id).unwrap().clone()
    }

    pub fn map(&mut self, f: impl FnMut(&Point3<T>) -> Point3<T>) {
        self.0 = self.0.iter().map(f).collect()
    }

    pub fn transformed(&self, mat: &Matrix4<T>) -> Self {
        let mut new = self.clone();
        new.transform(mat);
        new
    }

    pub fn transform(&mut self, mat: &Matrix4<T>) -> &mut Self{
        self.map(|a| mat.transform_point(a));
        self
    }

    pub fn points(&self) -> Vec<Point3<T>> {
        self.0.clone()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn cast<U: Num + simba::scalar::SupersetOf<T>>(&self) -> PointCloud<U> {
        PointCloud(self.0.iter().map(|a| a.cast()).collect())
    }

    pub fn center_of_mass(&self) -> Vector3<T> {
        let mut avg = Vector3::zeros();
        for point in self.points() {
            avg += point.coords;
        }
        avg / T::from_usize(self.len()).unwrap()
    }

    pub fn center(&mut self) {
        let c = self.center_of_mass();
        self.transform(&Translation3::new(c.x, c.y, c.z).inverse().to_homogeneous());
    }
}

#[derive(Debug, Clone)]
pub struct Mesh<T: Num> {
    pub points: PointCloud<T>,
    pub faces: Vec<face::IndexedFace>,
    pub normals: Vec<Vector3<T>>,
    pub face_normals: Vec<Vector3<T>>,
}
impl<T: Num> Mesh<T> {
    pub fn new(points: PointCloud<T>) -> Self {
        Self {
            points,
            faces: Vec::new(),
            normals: Vec::new(),
            face_normals: Vec::new(),
        }
    }

    pub fn add_normals(&mut self, normals: Vec<Vector3<T>>) {
        self.normals = normals
    }

    pub fn recalculate_normals(&mut self) {
        self.face_normals = self.faces.iter().map(|a| a.normal(self)).collect()
    }

    pub fn add_tri(&mut self, p1: usize, p2: usize, p3: usize) -> &mut Self {
        let face = IndexedFace::new(p1, p2, p3);
        
        self.faces.push(face);
        
        self.face_normals.push(face.normal(self));

        self
    }

    pub fn add_face(&mut self, points: &[usize]) -> &mut Self {
        // hope the points are coplanar
        for i in 1..=points.len()-2 {
            self.add_tri(
                points[0],
                points[i],
                points[i+1],
            );
        }

        self
    }

    pub fn vertex(&self, id: usize) -> Point3<T> {
        self.points.vertex(id)
    }

    pub fn normal(&self, id: usize) -> Vector3<T> {
        self.normals.get(id).unwrap_or(&self.vertex(id).coords.normalize()).clone()
    }

    pub fn vertices(&self) -> Vec<Point3<T>> {
        self.points.0.iter().cloned().collect()
    }

    pub fn faces(&self) -> Vec<Face<T>> {
        self.faces.iter().map(|a| a.clone().into_raw(self)).collect()
    }

    pub fn face(&self, id: usize) -> Face<T> {
        self.faces().get(id).unwrap().clone()
    }
    pub fn face_normal(&self, id: usize) -> Vector3<T> {
        self.face_normals.get(id).unwrap().clone()
    }

    pub fn transformed(&self, mat: Matrix4<T>) -> Self {
        let mut new = self.clone();
        new.transform(mat);
        
        new
    }

    pub fn transform(&mut self, mat: impl utils::Transform<T>) -> &mut Self {
        self.points.transform(&mat.to_matrix());

        self
    }

    pub fn project(&mut self, cam: Camera<T>) -> &mut Self {
        self.transform(cam.get_narcissus());
        self.recalculate_normals();
        self.points.map(|a| cam.get_projection().project_point(a));
        self
    }

    pub fn center(&mut self) {
        self.points.center();
    }
}
impl<T: Num> Into<Matrix3xX<T>> for Mesh<T> {
    fn into(self) -> Matrix3xX<T> {
        let vertices: Vec<_> = self.vertices().iter().map(|a| a.coords.clone()).collect();
        Matrix3xX::from_columns(&vertices)
    }
}
impl<T: Num + Display> Display for Mesh<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for p in &self.points.points() {
            writeln!(f, "({},{},{})", p.x, p.y, p.z)?
        }
        for face in &self.faces {
            writeln!(f, "{}/{}/{}", face.0, face.1, face.2)?
        }

        Ok(())
    }
}