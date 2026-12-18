use crate::internal_prelude::*;

use nl::Perspective3;

#[derive(Clone, Copy)]
pub struct Angle<T: Num> {
    pub pitch: T,
    pub yaw: T,
    pub roll: T,
}
impl<T: Num> Angle<T> {
    pub fn new(pitch: T, yaw: T, roll: T) -> Self {
        Self {
            pitch,
            yaw,
            roll,
        }
    }

    pub fn as_rot(&self) -> Rotation<T> {
        Rotation::new(self.pitch, self.yaw, self.roll)
    }
}
impl<T: Num> Default for Angle<T> {
    fn default() -> Self {
        Self {
            pitch: T::zero(),
            yaw: T::zero(),
            roll: T::zero(),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Camera<T: Num> {
    pub pos: Point3<T>,
    pub angle: Angle<T>,
    pub aspect: T,
    pub fov: T,
    pub clip: (T, T),
}
impl<T: Num> Camera<T> {
    pub fn axis(&self) -> (Vector3<T>, Vector3<T>, Vector3<T>) {
        let rot = self.angle.as_rot();
        (
            rot.transform_vector(&Vector3::x()),
            rot.transform_vector(&Vector3::y()),
            rot.transform_vector(&Vector3::z()),
        )
    }

    pub fn direction(&self) -> Vector3<T> { self.axis().2 }

    pub fn get_narcissus(&self) -> Matrix4<T> {
        self.angle.as_rot().to_matrix() * Translation::from(self.pos.coords).inverse().to_matrix()
    }

    pub fn get_projection(&self) -> Perspective3<T> {
        Perspective3::new(self.aspect, self.fov, self.clip.0, self.clip.1)
    }
}
impl<T: Num> Default for Camera<T> {
    fn default() -> Self {
        Self {
            pos: Default::default(),
            angle: Default::default(),
            aspect: T::one(),
            fov: 2.268928.into(),
            clip: (0.01.into(), 1000.0.into()),
        }
    }
}