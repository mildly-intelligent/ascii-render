use crate::internal_prelude::*;

pub struct Angle<T: Num> {
    pitch: T,
    yaw: T,
    roll: T,
}
impl<T: Num> Angle<T> {
    pub fn new(a: T, b: T, c: T) -> Self {
        Self {
            pitch: a,
            yaw: b,
            roll: c,
        }
    }

    pub fn as_rot(&self) -> Rotation3<T> {
        Rotation3::from_euler_angles(self.roll, self.pitch, self.yaw)
    }
}

pub struct Camera<T: Num> {
    pos: Point3<T>,
    angle: Angle<T>,
    aspect: T,
    fov: T,
    clip: (T, T),
}
impl<T: Num> Camera<T> {
    pub fn new(
        (x,y,z): (T,T,T),
        (a,b,c): (T,T,T),
        aspect: T,
        fov: T,
        clip: (T,T)
    ) -> Self {
        Self {
            pos: Point3::new(x, y, z),
            angle: Angle::new(a, b, c),
            aspect,
            fov,
            clip,
        }
    }

    pub fn get_narcissus(&self) -> Matrix4<T> {
        (Translation3::from(self.pos.coords).inverse() * self.angle.as_rot()).to_homogeneous()
    }

    pub fn get_projection(&self) -> Perspective3<T> {
        Perspective3::new(self.aspect, self.fov, self.clip.0, self.clip.1)
    }
}