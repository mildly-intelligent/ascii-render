mod mesh;
mod project;
mod reader;

pub trait Num
  : nalgebra::Scalar
  + nalgebra::RealField
  + num_traits::Num
  + num_traits::Float
  + std::ops::AddAssign
  + std::ops::MulAssign
  + std::ops::Neg<Output = Self>
  + From<f32>
  + PartialOrd
  + Clone + Copy {}
impl Num for f64 {}
impl Num for f32 {}

pub mod prelude {
    pub use nalgebra as nl;

    pub use crate::mesh::{Mesh, PointCloud, utils::*};

    pub use crate::project::*;
    pub use crate::reader::read;
}

mod internal_prelude {
    pub use crate::prelude::*;
    pub use crate::mesh::utils::Transform;

    pub use nl::{
        point,
        Point3,
        Vector3,
        Matrix4,
    };

    pub use crate::Num;
}