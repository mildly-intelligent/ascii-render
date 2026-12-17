use std::path::Path;

// use nalgebra::*;
use ascii_render::prelude::*;

use macroquad::{color::*, shapes::*, time, window::{self, *}};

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
    let cam_dir = cam.direction();

    dbg!("BEFORE LOOP");

    loop {
        let (w,h) = (screen_width(), screen_height());
        cam.aspect = w/h;

        monke.transform(Rotation::new(0., 0.01, 0.));

        let mut projected = monke.clone();
        projected
            .project(cam)
            .transform(Scale::from_scalar(7.5))
            .transform(Translation::new(1., 1., 0.))
            .transform(Scale::new(w/2., h/2., 1.));

        clear_background(BLACK);

        dbg!("BEFORE DRAW");

        let t0 = time::get_time();
        for (i, fi) in projected.faces.iter().enumerate() {            
            let f = fi.into_raw(&projected);
            // println!("FACE DEREF took {}s", time::get_time()-t1);

            let color = Color::new(monke.face_normal(i).x, monke.face_normal(i).y, monke.face_normal(i).z, 1.);
            draw_triangle(
                macroquad::math::vec2(f.0.x, f.0.y),
                macroquad::math::vec2(f.1.x, f.1.y),
                macroquad::math::vec2(f.2.x, f.2.y),
                color
            );
            draw_circle(f.center().x, f.center().y, 1., color);

            draw_circle(f.0.x, f.0.y, 2.5, color_from_normal(monke.normal(fi.0)));
            draw_circle(f.1.x, f.1.y, 2.5, color_from_normal(monke.normal(fi.1)));
            draw_circle(f.2.x, f.2.y, 2.5, color_from_normal(monke.normal(fi.2)));
        }
        println!("DRAW took {}s", time::get_time()-t0);

        next_frame().await
    }
}

fn color_from_normal(v: nl::Vector3<f32>) -> Color {
    Color::new(v.x, v.y, v.z, 1.0)
}