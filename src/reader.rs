use std::{fs, path::Path};

use crate::internal_prelude::*;

pub fn read<T>(path: &Path) -> Result<Mesh<T>, std::io::Error> where T
  : Num
  + std::str::FromStr<Err: std::fmt::Debug> 
{
    let file = fs::read_to_string(path)?;
    let lines = file.lines();

    let mut points = Vec::new();
    let mut normals = Vec::new();
    let mut faces = Vec::new();

    for line in lines {
        let line = line.trim();
        if line.starts_with('#') {
            continue
        } else if line.starts_with("vn") {
            let line  = &line.split(' ').collect::<Vec<_>>();
            let vec = (line[1].parse::<T>().unwrap(), line[2].parse::<T>().unwrap(), line[3].parse::<T>().unwrap());
            normals.push(Vector3::new(vec.0, vec.1, vec.2));
        } else if line.starts_with("v ") {
            let line  = &line.split(' ').collect::<Vec<_>>();
            points.push((line[1].parse::<T>().unwrap(), line[2].parse::<T>().unwrap(), line[3].parse::<T>().unwrap()));
        } else if line.starts_with("f ") {
            let line  = &line.split(' ').collect::<Vec<_>>();
            let line = &line[1..line.len()];
            let line = line.iter().map(|a| a.split("//").nth(0).unwrap().parse::<usize>().unwrap()-1).collect::<Vec<_>>();
            faces.push(line);
        } else {
            continue
        }
    }

    let mut mesh = Mesh::new(PointCloud::new(&points));
    for f in faces {
        mesh.add_face(&f);
    }
    mesh.add_normals(normals);

    Ok(mesh)
}