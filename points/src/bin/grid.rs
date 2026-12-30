use std::env;
use std::error::Error;
use points::{grid, load};

fn main() -> Result<(),Box<dyn Error>>{
    let file_path = env::args().nth(1).ok_or("file_pathが指定されていません。")?;
    let pd = load(&file_path)?;
    let grid = grid(&pd,1);
    println!("x,y,count,z_min,z_max,mean,height");
    grid.iter()
        .for_each(|(cell_key, cell_value)|{
            println!("{:?},{:?},{:?},{:?},{:?},{:?},{:?}",
                cell_key.0,cell_key.1,cell_value.point_counts, cell_value.z_min,cell_value.z_max,cell_value.mean().unwrap(),cell_value.height().unwrap());
        });
    Ok(())
}