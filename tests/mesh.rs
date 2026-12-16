use ascii_render::prelude::*;
use nalgebra::Point3;

#[test]
fn init() {
    let cube = Mesh::new(PointCloud::new(&[
        (-1., -1., -1.),
        ( 1., -1., -1.),
        ( 1.,  1., -1.),
        (-1.,  1., -1.),
        (-1., -1.,  1.),
        ( 1., -1.,  1.),
        ( 1.,  1.,  1.),
        (-1.,  1.,  1.),
    ]))
        .add_face(&[0,1,2,3])
        .add_face(&[4,5,6,7])
        .add_face(&[0,1,4,5])
        .add_face(&[2,3,6,7])
        .add_face(&[0,3,4,7])
        .add_face(&[1,2,5,6]);

    assert_eq!(cube.vertex(0), Point3::new(-1., -1., -1.));
}