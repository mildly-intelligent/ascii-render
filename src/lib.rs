mod project;
mod aliases;

/// Module containing public exports
pub mod prelude {
    use rust_3d::*;

    pub use crate::aliases::*;
    pub use crate::project::*;
    pub type Mesh = Mesh3D<Point3D, PointCloud3D<Point3D>, Vec<usize>>;
}

mod internal_prelude {
    pub use rust_3d::*;
    pub use crate::prelude::*;
}