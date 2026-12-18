use std::path::Path;

// use nalgebra::*;
use ascii_render::prelude::*;

use macroquad::prelude as mq;
use nalgebra::point;

fn window_conf() -> mq::Conf {
    mq::Conf {
        window_title: "Window name".to_owned(),
        sample_count: 4,        
        ..Default::default()
    }
}
#[macroquad::main(window_conf)]
pub async fn main() {
    let (w,h) = (mq::screen_width(), mq::screen_height());
    // let target = mq::render_target(w as u32, h as u32);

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
    let path = &std::env::args().collect::<Vec<_>>()[1];
    let mut obj = read(Path::new(path)).unwrap();
    obj.center();
    let bb = obj.bounding_box();
    let size = (bb.vertex(7) - bb.vertex(0)).magnitude();
    obj.transform(Scale::from_scalar(10./size));
    
    #[allow(unused_mut)]
    let mut cam = Camera {
        pos: point![0., 0., -50.],
        aspect: w/h,
        ..Default::default()
    };
    cam.clip = obj.optimal_clip(cam.pos);

    let cam_dir = cam.direction();

    loop {
        let (w,h) = (mq::screen_width(), mq::screen_height());
        cam.aspect = w/h;
        cam.angle.pitch = (mq::get_time().cos()/15.) as f32;
        // cam.fov += mq::get_frame_time()*0.05;

        obj.transform(Rotation::from_yaw(mq::get_frame_time()));
        obj.recalculate_normals();

        let mut projected = obj.clone();
        projected
            .project(cam)
            .transform(Scale::from_scalar(1000.))
            .transform(Translation::new(1., 1., 0.))
            .transform(Scale::new(w/2., h/2., 1.));

        mq::clear_background(mq::BLACK);

        let mut iter = projected.faces.iter()
            .enumerate()
            .collect::<Vec<_>>();
        iter.sort_by(|(_,a), (_,b)| a.into_raw(&obj).partial_cmp(&b.into_raw(&obj)).unwrap());

        for (i, fi) in iter {
            let f = fi.into_raw(&projected);
            let angle_diff = cam_dir.dot(&obj.face_normal(i));
            if angle_diff.signum() == 1. { continue }

            let brightness = angle_diff.abs() ;//*  f.center().z;

            // let color = color_from_normal(obj.face_normal(i));
            let color = mq::Color::new(brightness,brightness,brightness, 1.);
            mq::draw_triangle(
                macroquad::math::vec2(f.0.x, f.0.y),
                macroquad::math::vec2(f.1.x, f.1.y),
                macroquad::math::vec2(f.2.x, f.2.y),
                color
            );

            // mq::draw_circle(f.0.x, f.0.y, 0.5, color_from_normal(obj.normal(fi.0)));
            // mq::draw_circle(f.1.x, f.1.y, 0.5, color_from_normal(obj.normal(fi.1)));
            // mq::draw_circle(f.2.x, f.2.y, 0.5, color_from_normal(obj.normal(fi.2)));
        }

        // mq::draw_texture_ex(&target.texture, 0., 0., mq::WHITE, 
        //     mq::DrawTextureParams {
        //         dest_size: Some(mq::vec2(mq::screen_width(), mq::screen_height())),
        //         ..Default::default()
        //     },
        // );

        mq::next_frame().await
    }
}

fn color_from_normal(v: nl::Vector3<f32>) -> mq::Color {
    mq::Color::new(v.x*0.5+0.5, v.y*0.5+0.5, v.z*0.5+0.5, 1.0)
}