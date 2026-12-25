#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Latitude {
    latitude: f64
}

impl Latitude {
    pub fn new(latitude:f64) -> Result<Self, String> {
        if -90.0 < latitude && latitude < 90.0 {
            Ok(Latitude {latitude})
        } else {
            let error = format!("latitude:{:?}は、‐90.0~90.0の範囲のfloatでなければいけません。",latitude);
            Err(error)
        }
    }

    pub fn read(&self) -> f64 {
        self.latitude
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Longitude {
    longitude: f64
}

impl Longitude {
    pub fn new(longitude:f64) -> Result<Self, String> {
        if - 180.0 < longitude && longitude < 180.0 {
            Ok(Longitude{longitude})
        } else {
            let error = format!("longitude:{:?}は、‐180.0~180.0の範囲のfloatでなければいけません。",longitude);
            Err(error)
        }
    }

    pub fn read(&self) -> f64 {
        self.longitude
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coordinate {
    latitude:Latitude,
    longitude:Longitude
}

impl Coordinate {
    pub fn new(latitude:Latitude, longitude:Longitude) -> Coordinate {
        Coordinate{
                latitude,
                longitude
        }
    }

    pub fn read_coordinate(&self) ->(Latitude, Longitude) {
        (self.latitude, self.longitude)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    #[should_panic]
    #[test]
    fn test_wrong_lat(){
        let value = -200.0;
        let _lat = Latitude::new(value).unwrap();
    }

    #[test]
    fn test_read() {
        let lat = Latitude::new(10.0).unwrap();
        let lon = Longitude::new(20.0).unwrap();
        let coordinates = Coordinate::new(lat, lon);
        assert_eq!(coordinates.read_coordinate(),(lat,lon));
    }

    #[test]
    fn test_read_latitude(){
        let lat = Latitude::new(10.0).unwrap();
        assert_eq!(lat.read(), 10.0);
    }

    #[test]
    fn test_read_longitude(){
        let lon = Longitude::new(10.0).unwrap();
        assert_eq!(lon.read(), 10.0);
    }
}