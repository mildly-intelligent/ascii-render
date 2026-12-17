use std::path::Path;

// use nalgebra::*;
use ascii_render::prelude::*;

use macroquad::{color::*, shapes::*, time::{self, get_frame_time}, window::{self, *}};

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
    let mut obj = read(Path::new("suzanne.obj")).unwrap();
    obj.center();
    
    #[allow(unused_mut)]
    let mut cam = Camera::new(
        (0., 0., -25.),
        (0., 0., 0.),
        1.,
        7.5,
        (0.01, 1000.)
    );

    let cam_dir = cam.direction();

    loop {
        let (w,h) = (screen_width(), screen_height());
        cam.aspect = w/h;

        cam.pos = Rotation::from_yaw(get_frame_time()).to_matrix().transform_point(&cam.pos);
        // cam.angle.yaw -= get_frame_time();
        obj.recalculate_normals();

        let mut projected = obj.clone();
        projected
            .project(cam)
            .transform(Scale::from_scalar(7.5))
            .transform(Translation::new(1., 1., 0.))
            .transform(Scale::new(w/2., h/2., 1.));

        clear_background(BLACK);


        let mut iter = projected.faces.iter()
            .enumerate()
            .collect::<Vec<_>>();
        iter.sort_by(|(_,a), (_,b)| a.into_raw(&obj).partial_cmp(&b.into_raw(&obj)).unwrap());

        for (i, fi) in iter {
            let f = fi.into_raw(&projected);
            let angle_diff = cam_dir.dot(&obj.face_normal(i));
            if angle_diff.signum() == 1. { continue }

            let brightness = angle_diff.abs();

            // let color = Color::new(monke.face_normal(i).x, monke.face_normal(i).y, monke.face_normal(i).z, 1.);
            let color = Color::new(brightness,brightness,brightness, 1.);
            draw_triangle(
                macroquad::math::vec2(f.0.x, f.0.y),
                macroquad::math::vec2(f.1.x, f.1.y),
                macroquad::math::vec2(f.2.x, f.2.y),
                color
            );
            draw_circle(f.center().x, f.center().y, 1., color);

            // draw_circle(f.0.x, f.0.y, 2.5, color_from_normal(monke.normal(fi.0)));
            // draw_circle(f.1.x, f.1.y, 2.5, color_from_normal(monke.normal(fi.1)));
            // draw_circle(f.2.x, f.2.y, 2.5, color_from_normal(monke.normal(fi.2)));
        }

        next_frame().await
    }
}

fn color_from_normal(v: nl::Vector3<f32>) -> Color {
    Color::new(v.x, v.y, v.z, 1.0)
}