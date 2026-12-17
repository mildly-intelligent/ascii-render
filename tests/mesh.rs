use ascii_render::prelude::*;
use nalgebra::{Matrix4, Point3};

#[test]
fn init() {
    let mut cube = Mesh::new(PointCloud::new(&[
        (-1., -1., -1.),
        ( 1., -1., -1.),
        ( 1.,  1., -1.),
        (-1.,  1., -1.),
        (-1., -1.,  1.),
        ( 1., -1.,  1.),
        ( 1.,  1.,  1.),
        (-1.,  1.,  1.),
    ]));
    cube.add_face(&[0,1,2,3])
        .add_face(&[4,5,6,7])
        .add_face(&[0,1,4,5])
        .add_face(&[2,3,6,7])
        .add_face(&[0,3,4,7])
        .add_face(&[1,2,5,6]);

    assert_eq!(cube.vertex(0), Point3::new(-1., -1., -1.));
}

#[test]
fn transform() {
    let mut cube = Mesh::new(PointCloud::new(&[
        (-1., -1., -1.),
        ( 1., -1., -1.),
        ( 1.,  1., -1.),
        (-1.,  1., -1.),
        (-1., -1.,  1.),
        ( 1., -1.,  1.),
        ( 1.,  1.,  1.),
        (-1.,  1.,  1.),
    ]));
    cube.add_face(&[0,1,2,3])
        .add_face(&[4,5,6,7])
        .add_face(&[0,1,4,5])
        .add_face(&[2,3,6,7])
        .add_face(&[0,3,4,7])
        .add_face(&[1,2,5,6]);

    cube.transform(Matrix4::new(
        1., 0., 0., 5.,
        0., 1., 0., 0.,
        0., 0., 1., 0.,
        0., 0., 0., 1.,
    ));

    assert_eq!(cube.vertex(0), Point3::new(4., -1., -1.));
}