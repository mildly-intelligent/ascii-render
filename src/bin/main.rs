use std::path::Path;

use nalgebra::*;
use ascii_render::prelude::*;

use macroquad::{color::*, shapes::*, window::{self, *}};

fn window_conf() -> Conf {
    Conf {
        window_title: "Window name".to_owned(),
        sample_count: 4,        
        ..Default::default()
    }
}
#[macroquad::main(window_conf)]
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
        let (w,h) = (screen_width(), screen_height());
        cam.aspect = w/h;

        monke.transform(Rotation3::from_euler_angles(0., 0.01, 0.));

        let mut projected = monke.clone();
        projected
            .project(cam)
            .transform(Translation3::new(1., 1., 0.))
            .transform(Scale3::new(w/2., h/2., 1.));

        clear_background(BLACK);

        for (fi, f) in projected.faces.iter().map(|a| (a.clone(), a.clone().into_raw(&projected).cast::<f32>())) {
            let color = Color::new(f.normal.x, f.normal.y, f.normal.z, 1.);
            draw_triangle_lines(
                macroquad::math::vec2(f.points.0.x, f.points.0.y),
                macroquad::math::vec2(f.points.1.x, f.points.1.y),
                macroquad::math::vec2(f.points.2.x, f.points.2.y),
                0.25, WHITE,
            );

            draw_circle(f.points.0.x, f.points.0.y, 1., color_from_normal(monke.normal(fi.0)));
            draw_circle(f.points.1.x, f.points.1.y, 1., color_from_normal(monke.normal(fi.1)));
            draw_circle(f.points.2.x, f.points.2.y, 1., color_from_normal(monke.normal(fi.2)));
        }

        next_frame().await
    }
}

fn color_from_normal(v: Vector3<f32>) -> Color {
    Color::new(v.x, v.y, v.z, 1.0)
}