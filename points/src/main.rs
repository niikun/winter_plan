use std::error::Error;
use std::env;
use points::{load, z_histogram};


fn main() -> Result<(),Box<dyn Error>>{
    let file_path = env::args().nth(1).ok_or("file_pathが指定されていません。")?;
    let pd = load(&file_path)?;
    let hists = z_histogram(&pd, 5u64)?;
    println!("z_min, count");
    for hist in hists{
        println!("{:?},{:?}",hist.0,hist.1);
    }
    Ok(())
}
