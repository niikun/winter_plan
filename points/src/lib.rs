use std::error::Error;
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

#[derive(Clone, Copy, Debug)]
pub struct CellDatas {
    pub z_min:f64,
    pub z_max:f64,
    pub point_counts:u64,
    pub z_sum:f64
}

impl CellDatas {
    pub fn new() -> Self {
        CellDatas { 
            z_min: f64::INFINITY, 
            z_max: f64::NEG_INFINITY, 
            point_counts: 0u64, 
            z_sum: 0.0f64 }
    }
    pub fn add_point(&mut self, z:f64) {
        if self.z_min > z {
            self.z_min = z;
        }
        if self.z_max < z {
            self.z_max = z;
        }
        self.point_counts += 1;
        self.z_sum += z;
    }

    pub fn mean(&self) -> Option<f64> {
        if self.point_counts == 0 {
            None
        } else{
            Some(self.z_sum / self.point_counts as f64)
        }
    }

    pub fn height(&self) -> Option<f64> {
        if self.point_counts == 0 {
            None
        } else {
            Some(self.z_max - self.z_min)
        }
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

pub fn z_histogram(pd:&PointData, scale:i64) -> Vec<(i64,u64)> {
    let mut hists = HashMap::new();
    pd.z().for_each(|z| {
        let key = bin_key(z, scale);
        *hists.entry(key).or_insert(0u64) += 1u64;
    });
    let mut sorted:Vec<(i64, u64)> = hists.into_iter().collect();
    sorted.sort_by_key(|&(k, _)|k);
    sorted
}

fn bin_key(val:f64, scale:i64) -> i64 {
    let z_scaled = (val  / scale as f64).floor();
    z_scaled as i64 * scale
}

pub fn grid(pd: &PointData, cell_size:i64) -> HashMap<(i64,i64), CellDatas> {
    let mut cell_map: HashMap<(i64, i64),CellDatas> = HashMap::new();
    pd.x().zip(pd.y()).zip(pd.z()).for_each(|((x,y),z)|{
        let cell_key = (bin_key(x, cell_size), bin_key(y, cell_size));
        cell_map.entry(cell_key).or_insert(CellDatas::new())
            .add_point(z);
    });
    cell_map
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
        let hists = z_histogram(&pd, 5i64);
        let mut hist_counts = 0;
        hists.iter().for_each(|(_, c)| hist_counts += c);
        assert_eq!(point_counts as u64, hist_counts);
    }
    #[test]
    fn test_bin_key() { 
        let scale = 5i64;
        let z0 = 5.0;
        let z1 = 5.1;
        let z2 = 4.9;
        let z3 = -5.0;
        let z4 = -5.1;
        let z5 = -4.9;
        assert_eq!(bin_key(z0, scale),5);
        assert_eq!(bin_key(z1, scale),5);
        assert_eq!(bin_key(z2, scale),0);
        assert_eq!(bin_key(z3, scale),-5);
        assert_eq!(bin_key(z4, scale),-10);
        assert_eq!(bin_key(z5, scale),-5);
    }

    #[test]
    fn test_celldatas_add() {
        let mut celldatas = CellDatas::new();
        assert_eq!(celldatas.height(), None);
        assert_eq!(celldatas.mean(), None);
        let zs = [10.0, 30.0, 20.0, -10.0];
        zs.iter().for_each(|z| celldatas.add_point(*z));
        assert_eq!(celldatas.z_min, -10.0);
        assert_eq!(celldatas.z_max, 30.0);
        assert_eq!(celldatas.point_counts,4);
        assert_eq!(celldatas.z_sum, 50.0);
        assert_eq!(celldatas.height().unwrap(), 40.0);
        assert_eq!(celldatas.mean().unwrap(),12.5);
    }
    #[test]
    fn test_grid() {
        let path = "../datas/09KC7495.las";
        let pd = load(path).unwrap();
        let pd_counts = pd.x().count();
        let grids = grid(&pd, 1);
        let grid_counts = grids
                            .values()
                            .map(|celldatas| celldatas.point_counts)
                            .sum();
        let mut grid_num = 0u64;
        grids.iter().for_each(|(_,_)| grid_num += 1u64);
        assert_eq!(pd_counts as u64, grid_counts);
        assert_eq!(grid_num, 119_999u64);
    }
}

