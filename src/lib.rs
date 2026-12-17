mod mesh;
mod project;
mod reader;

pub trait Num
  : nalgebra::Scalar
  + nalgebra::RealField
  + num_traits::Zero
  + num_traits::One
  + std::ops::AddAssign
  + std::ops::MulAssign
  + std::ops::Neg<Output = Self>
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

    pub use nl::*;

    pub use crate::Num;
}