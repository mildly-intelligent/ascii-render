use std::path::Path;

use nalgebra::*;
use ascii_render::prelude::*;

use macroquad::{color::*, shapes::*, window::*};

#[macroquad::main("jlkzLKFJLDS")]
pub async fn main() {
    // #[allow(unused_mut)]
    // let mut cube: Mesh<f64> = Mesh::new(PointCloud::new(&[
    //     (-1., -1., -1.),
    //     ( 1., -1., -1.),
    //     ( 1.,  1., -1.),
    //     (-1.,  1., -1.),
    //     (-1., -1.,  1.),
    //     ( 1., -1.,  1.),
    //     ( 1.,  1.,  1.),
    //     (-1.,  1.,  1.),

    // ]))
    //     .add_face(&[0,1,2,3])
    //     .add_face(&[4,5,6,7])
    //     .add_face(&[0,1,4,5])
    //     .add_face(&[2,3,6,7])
    //     .add_face(&[0,3,4,7])
    //     .add_face(&[1,2,5,6])
    //     .to_owned();
    let mut monke = read(Path::new("suzanne.obj")).unwrap();
    monke.center();
    
    #[allow(unused_mut)]
    let mut cam = Camera::new(
        (0., 0., -15.),
        (0., 0., 0.),
        1.,
        7.5,
        (0.01, 1000.)
    );

    loop {
        monke.transform(Rotation3::from_euler_angles(0., 0.01, 0.).to_homogeneous());

        let mut projected = monke.clone();
        projected
            .project(cam)
            .transform(Translation3::new(0.5, 0.5, 0.5).to_homogeneous())
            .transform(Scale3::new(1000., 1000., 1000.).to_homogeneous());
        let points = projected.points.cast::<f32>();

        clear_background(BLACK);

        // for p in points.points() {
        //     draw_circle(p.x, p.y, 10., WHITE);
        // }
        for f in projected.faces.iter().map(|a| a.clone().into_raw(&projected).cast::<f32>()) {
            draw_line(f.0.x, f.0.y, f.1.x, f.1.y, 1., WHITE);
            draw_line(f.1.x, f.1.y, f.2.x, f.2.y, 1., WHITE);
            draw_line(f.2.x, f.2.y, f.0.x, f.0.y, 1., WHITE);
        }

        next_frame().await
    }
}
