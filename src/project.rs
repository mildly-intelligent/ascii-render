use crate::internal_prelude::*;

pub struct Camera {
    pos: Point3D,
    angle: Angle,
    focal_length: f64,
    clip: (f64, f64),
}
impl Camera {
    pub fn new(
        (x,y,z): (f64,f64,f64),
        (pitch,yaw,roll): (f64,f64,f64),
        clip: (f64, f64), fov: f64
    ) -> Self {
        Self {
            pos: Point3D::new(x, y, z),
            angle: Angle { pitch: Rad(pitch), yaw: Rad(yaw), roll: Rad(roll) },
            focal_length: fov,
            clip,
        }
    }

    pub fn get_perspective(&self) -> Matrix4 {
        let Self {
            pos: _, angle: _,
            focal_length: fov, clip: (near, far)
        } = self;
        Matrix4::perspective(*near, *far, Rad(*fov))
    }

    pub fn get_narcissus(&self) -> (Matrix4, Matrix4) {
        let Self {
            pos: Point3D { x, y, z },
            angle: Angle { pitch, yaw, roll },
            focal_length: _, clip: _
        } = self;
        let translate = Matrix4::translation(-x, -y, -z);
        let rotate = Matrix4::rotation(*pitch, *yaw, *roll);

        (translate, rotate)
    }
}

pub struct Angle {
    pitch: Rad,
    yaw: Rad,
    roll: Rad,
}

fn get_desmos(mesh: &Mesh) {
    print!("[");
    for i in 0..mesh.num_vertices() {
        let point = mesh.vertex(VId(i)).unwrap();
        print!("({}, {}, {}), ", point.x, point.y, point.z);
    }
    print!("\x08\x08]\n");
}

pub fn project(camera: Camera, mesh: Mesh) -> Mesh {
    let (translate, rotate) = camera.get_narcissus();
    let projection = camera.get_perspective();

    get_desmos(&mesh.transformed(&translate));

    mesh.transformed(&translate).transformed(&rotate).transformed(&projection)
}