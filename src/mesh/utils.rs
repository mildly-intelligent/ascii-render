use crate::internal_prelude::*;

pub trait Transform<T: Num> {
    fn to_matrix(&self) -> Matrix4<T>;
}

pub struct Rotation<T: Num>(nl::Rotation3<T>);
impl<T: Num> Rotation<T> {
    pub fn new(pitch: T, yaw: T, roll: T) -> Self {
        Self(Rotation3::from_euler_angles(pitch, yaw, roll))
    }

    pub fn from_pitch(pitch: T) -> Self { Self::new(pitch,     T::zero(), T::zero()) }
    pub fn from_yaw(yaw: T) ->     Self { Self::new(T::zero(), yaw,       T::zero()) }
    pub fn from_roll(roll: T) ->   Self { Self::new(T::zero(), T::zero(), roll) }
}
impl<T: Num> Transform<T> for Rotation<T> {
    fn to_matrix(&self) -> Matrix4<T> { self.0.to_homogeneous() }
}

pub struct Translation<T: Num>(nl::Translation3<T>);
impl<T: Num> Translation<T> {
    pub fn new(x: T, y: T, z: T) -> Self {
        Self(Translation3::new(x, y, z))
    }

    pub fn from_x(x: T) -> Self { Self::new(x,         T::zero(), T::zero()) }
    pub fn from_y(y: T) -> Self { Self::new(T::zero(), y,         T::zero()) }
    pub fn from_z(z: T) -> Self { Self::new(T::zero(), T::zero(), z) }
}
impl<T: Num> Transform<T> for Translation<T> {
    fn to_matrix(&self) -> Matrix4<T> { self.0.to_homogeneous() }
}

pub struct Scale<T: Num>(nl::Scale3<T>);
impl<T: Num> Scale<T> {
    pub fn new(x: T, y: T, z: T) -> Self {
        Self(Scale3::new(x, y, z))
    }

    pub fn from_x(x: T) -> Self { Self::new(x,         T::zero(), T::zero()) }
    pub fn from_y(y: T) -> Self { Self::new(T::zero(), y,         T::zero()) }
    pub fn from_z(z: T) -> Self { Self::new(T::zero(), T::zero(), z) }

    pub fn from_scalar(v: T) -> Self { Self::new(v,v,v) }
}
impl<T: Num> Transform<T> for Scale<T> {
    fn to_matrix(&self) -> Matrix4<T> { self.0.to_homogeneous() }
}

impl<T: Num> Transform<T> for Matrix4<T> {
    fn to_matrix(&self) -> Matrix4<T> { *self }
}