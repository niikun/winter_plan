use las::Reader;
use std::error::Error;

pub fn read_las(path:&str) -> Result<(usize, Vec<(f64, f64, f64)>),Box<dyn Error>> {
    let mut point_counts = 0;
    let mut points: Vec<(f64, f64, f64)> = Vec::new();
    let mut reader = Reader::from_path(path)?;
    let pd = reader.read_all()?;
    for wrapped_point in pd.points() {
        let point = wrapped_point?;
        points.push((point.x, point.y, point.z));
        point_counts += 1;
    }
    Ok((point_counts, points))
}
