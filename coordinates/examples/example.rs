use coordinates::{Latitude, Longitude, Coordinate};

fn main() {
    let lat = Latitude::new(15.0).unwrap();
    let lon = Longitude::new(10.0).unwrap();
    let point = Coordinate::new(lat,lon);
    println!("{:?}",point);
}