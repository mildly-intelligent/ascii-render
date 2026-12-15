pub mod mesh;

mod internal_prelude {
    pub type Num = f64;

    pub use nalgebra as nl;
    pub use nl::*;
}