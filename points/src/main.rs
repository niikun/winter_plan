use std::error::Error;
use std::env;
use points::read_las;

fn main() -> Result<(),Box<dyn Error>>{
    let file_path = env::args().nth(1).ok_or("file_pathが指定されていません。".to_string())?;
    let (point_counts, points) = read_las(&file_path).unwrap();
    println!("{:?}", point_counts);
    println!("{:?}", &points[0..5]);
    Ok(())
}
