use coordinates::{GeoPoint, Latitude, Longitude};

fn main() {
    let lat = Latitude::new(15.0).unwrap();
    let lon = Longitude::new(10.0).unwrap();
    let point = GeoPoint::new(lat, lon);
    println!("{:?}", point);
}
