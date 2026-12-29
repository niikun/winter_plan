use std::error::Error;
use std::time::Instant;
use std::collections::HashMap;
use las::{PointData, Reader};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
    pub z: f64
}

impl Point {
    pub fn new(x:f64, y:f64, z:f64) -> Self {
        Point {x, y, z}
    }
}

pub fn read_las(path:&str) -> Result<Vec<Point>,Box<dyn Error>> {
    let pd = load(path)?;
    let points = to_points(&pd);
    Ok(points)
}

pub fn load(path:&str) -> Result<PointData, Box<dyn Error>> {
    let mut reader = Reader::from_path(path)?;
    let pd = reader.read_all()?;
    Ok(pd)
}

pub fn to_points(pd:&PointData) -> Vec<Point> {
    pd.x().zip(pd.y()).zip(pd.z())
            .map(|((x,y), z)| Point::new(x, y, z))
            .collect()
}

pub fn z_histogram(pd:&PointData, scale:u64) -> Vec<(u64,u64)> {
    let mut hists = HashMap::new();
    pd.z().for_each(|z| {
        let z_scaled = z as u64 / scale;
        let key = z_scaled * scale;
        *hists.entry(key).or_insert(0u64) += 1u64;
    });
    let mut sorted:Vec<(u64, u64)> = hists.into_iter().collect();
    sorted.sort_by_key(|&(k, _)|k);
    sorted
}

#[cfg(test)]
mod test{
    use super::*;
    #[test]
    fn test_z_hist() {
        let path = "../datas/09KC7495.las";
        let pd = load(path).unwrap();
        let points = to_points(&pd);
        let point_counts = points.len();
        let hists = z_histogram(&pd, 5u64);
        let mut hist_counts = 0;
        hists.iter().for_each(|(_, c)| hist_counts += c);
        assert_eq!(point_counts as u64, hist_counts);
    }

}

