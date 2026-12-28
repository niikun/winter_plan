/// 地理座標系の緯度。-90.0<= lat <= 90.0
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Latitude {
    latitude: f64,
}

impl Latitude {
    pub fn new(latitude: f64) -> Result<Self, String> {
        if (-90.0..=90.0).contains(&latitude) {
            Ok(Latitude { latitude })
        } else {
            let error = format!(
                "latitude:{:?}は、‐90.0~90.0の範囲のfloatでなければいけません。",
                latitude
            );
            Err(error)
        }
    }

    pub fn get(&self) -> f64 {
        self.latitude
    }
}

/// 地理座標系の経度。-180.0<= lat <= 180.0
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Longitude {
    longitude: f64,
}

impl Longitude {
    pub fn new(longitude: f64) -> Result<Self, String> {
        if (-180.0..=180.0).contains(&longitude) {
            Ok(Longitude { longitude })
        } else {
            let error = format!(
                "longitude:{:?}は、‐180.0~180.0の範囲のfloatでなければいけません。",
                longitude
            );
            Err(error)
        }
    }

    pub fn get(&self) -> f64 {
        self.longitude
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeoPoint {
    latitude: Latitude,
    longitude: Longitude,
}

impl GeoPoint {
    pub fn new(latitude: Latitude, longitude: Longitude) -> GeoPoint {
        GeoPoint {
            latitude,
            longitude,
        }
    }

    pub fn get_point(&self) -> (Latitude, Longitude) {
        (self.latitude, self.longitude)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_wrong_lat() {
        let v1 = -90.1;
        let v2 = 90.1;
        let v3 = 90.0;
        let v4 = -90.0;
        let v5 = f64::NAN;
        let v6 = f64::INFINITY;
        assert!(Latitude::new(v1).is_err());
        assert!(Latitude::new(v2).is_err());
        assert!(Latitude::new(v3).is_ok());
        assert!(Latitude::new(v4).is_ok());
        assert!(Latitude::new(v5).is_err());
        assert!(Latitude::new(v6).is_err());
    }
    #[test]
    fn test_wrong_lon() {
        let v1 = -180.1;
        let v2 = 180.1;
        let v3 = 180.0;
        let v4 = -180.0;
        let v5 = f64::NAN;
        let v6 = f64::INFINITY;
        assert!(Longitude::new(v1).is_err());
        assert!(Longitude::new(v2).is_err());
        assert!(Longitude::new(v3).is_ok());
        assert!(Longitude::new(v4).is_ok());
        assert!(Longitude::new(v5).is_err());
        assert!(Longitude::new(v6).is_err());
    }

    #[test]
    fn test_read() {
        let lat = Latitude::new(10.0).unwrap();
        let lon = Longitude::new(20.0).unwrap();
        let coordinates = GeoPoint::new(lat, lon);
        assert_eq!(coordinates.get_point(), (lat, lon));
    }

    #[test]
    fn test_get_latitude() {
        let lat = Latitude::new(10.0).unwrap();
        assert_eq!(lat.get(), 10.0);
    }

    #[test]
    fn test_get_longitude() {
        let lon = Longitude::new(10.0).unwrap();
        assert_eq!(lon.get(), 10.0);
    }
}
