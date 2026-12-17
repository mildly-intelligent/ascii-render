use crate::internal_prelude::*;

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

    pub fn as_rot(&self) -> Rotation3<T> {
        Rotation3::from_euler_angles(self.pitch, self.yaw, self.roll)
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
        (self.angle.as_rot() * Translation3::from(self.pos.coords).inverse()).to_homogeneous()
    }

    pub fn get_projection(&self) -> Perspective3<T> {
        Perspective3::new(self.aspect, self.fov, self.clip.0, self.clip.1)
    }
}