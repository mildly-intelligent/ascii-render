use crate::internal_prelude::*;

use nl::{
    Rotation3, Translation3, Scale3,
};

pub trait Transform<T: Num> {
    fn to_matrix(&self) -> Matrix4<T>;
    fn inverse(&self) -> Self;
    fn transform_point(&self, p: &Point3<T>) -> Point3<T> { self.to_matrix().transform_point(p) }
    fn transform_vector(&self, p: &Vector3<T>) -> Vector3<T> { self.to_matrix().transform_vector(p) }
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
    fn inverse(&self) -> Self { Self(self.0.inverse()) }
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
    fn inverse(&self) -> Self { Self(self.0.inverse()) }
}
impl<T: Num> From<Vector3<T>> for Translation<T> {
    fn from(value: Vector3<T>) -> Self {
        Self::new(value.x, value.y, value.z)
    }
}

pub struct Scale<T: Num>(nl::Scale3<T>);
impl<T: Num> Scale<T> {
    pub fn new(x: T, y: T, z: T) -> Self {
        Self(Scale3::new(x, y, z))
    }

    pub fn from_x(x: T) -> Self { Self::new(x,        T::one(), T::one()) }
    pub fn from_y(y: T) -> Self { Self::new(T::one(), y,        T::one()) }
    pub fn from_z(z: T) -> Self { Self::new(T::one(), T::one(), z) }

    pub fn from_scalar(v: T) -> Self { Self::new(v,v,v) }
}
impl<T: Num> Transform<T> for Scale<T> {
    fn to_matrix(&self) -> Matrix4<T> { self.0.to_homogeneous() }
    fn inverse(&self) -> Self { Self(self.0.try_inverse().unwrap()) }
}

impl<T: Num> Transform<T> for Matrix4<T> {
    fn to_matrix(&self) -> Matrix4<T> { *self }
    fn inverse(&self) -> Self { panic!("stop") }
}