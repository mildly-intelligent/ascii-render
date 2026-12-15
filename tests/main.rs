use ascii_render::prelude::*;
use rust_3d::*;

fn tetrahedron() -> Mesh {
    let mut mesh = Mesh::default();

    mesh.add_vertex(Point3D::new( 1.,  1.,  1.)); // 0
    mesh.add_vertex(Point3D::new(-1.,  1.,  1.)); // 1
    mesh.add_vertex(Point3D::new( 1., -1.,  1.)); // 2
    mesh.add_vertex(Point3D::new(-1., -1.,  1.)); // 3
    mesh.add_vertex(Point3D::new( 1.,  1., -1.)); // 4
    mesh.add_vertex(Point3D::new(-1.,  1., -1.)); // 5
    mesh.add_vertex(Point3D::new( 1., -1., -1.)); // 6
    mesh.add_vertex(Point3D::new(-1., -1., -1.)); // 7

    mesh
}

fn get_desmos(mesh: &Mesh) {
    print!("[");
    for i in 0..mesh.num_vertices() {
        let point = mesh.vertex(VId(i)).unwrap();
        print!("({}, {}, {}), ", point.x, point.y, point.z);
    }
    print!("\x08\x08]\n");
}

#[test]
fn test_tetrahedron() {
    let tetrahedron = tetrahedron();

    let camera = Camera::new(
        (0., 0., -5.),
        (0., 0., 0.),
        (1., 7.5), 4.5,
    );
    let projected = project(camera, tetrahedron);
    get_desmos(&projected);
}