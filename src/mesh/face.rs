use crate::internal_prelude::*;

use std::ops::{AddAssign, MulAssign};
use num_traits::identities::{One,Zero};

pub struct Face<T>(Point3<T>, Point3<T>, Point3<T>) where T
  : Scalar
  + Zero + One
  + AddAssign + MulAssign
;
impl<T> Face<T> where T
  : Scalar
  + Zero + One
  + AddAssign + MulAssign
{
    pub fn new(p1: Point3<T>, p2: Point3<T>, p3: Point3<T>) -> Self {
        Self(p1, p2, p3)
    }
}

#[derive(Clone)]
pub struct IndexedFace(usize, usize, usize);
impl IndexedFace {
    pub fn new(p1: usize, p2: usize, p3: usize) -> Self {
        Self ( p1, p2, p3 )
    }

    pub fn into_raw<T>(self, mesh: &super::Mesh<T>) -> Face<T> where T
  : Scalar
  + Zero + One
  + AddAssign + MulAssign
{
        Face (
            mesh.vertex(self.0),
            mesh.vertex(self.1),
            mesh.vertex(self.2),
        )
    }
}