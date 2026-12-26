/// 国土地理院が定める全国19に平面直角座標系を指定する
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Zone {
    I,
    II,
    III,
    IV,
    V,
    VI,
    VII,
    VIII,
    IX,
    X,
    XI,
    XII,
    XIII,
    XIV,
    XV,
    XVI,
    XVII,
    XVIII,
    XIX,
}
/// 直角座標系のx軸：南北の軸。北側がプラスで南側がマイナス。無限大、NaNはエラーにする。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlaneX {
    x: f64,
}
impl PlaneX {
    pub fn new(x: f64) -> Result<Self, String> {
        if !x.is_finite() {
            Err(format!(
                "xに{}を入れることはできません。数値を入力してください。",
                x
            ))
        } else {
            Ok(PlaneX { x })
        }
    }

    pub fn get(&self) -> f64 {
        self.x
    }
}
/// 直角座標系のy軸：東西の軸。東側がプラスで西側がマイナス。無限大、NaNはエラーにする。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlaneY {
    y: f64,
}

impl PlaneY {
    pub fn new(y: f64) -> Result<Self, String> {
        if !y.is_finite() {
            Err(format!(
                "yに{}を入れることはできません。数値を入力してください。",
                y
            ))
        } else {
            Ok(PlaneY { y })
        }
    }

    pub fn get(&self) -> f64 {
        self.y
    }
}
/// 多角形をPlanePointのVectorで表す。
#[derive(Clone, Debug, PartialEq)]
pub struct Polygon {
    points:Vec<PlanePoint>
}

impl Polygon {
    fn new(points:Vec<PlanePoint>) -> Result<Polygon,String> {
        if points.len() < 3{
            return Err(format!("pointsの要素が{}個しかありません。3個以上が必要です。",points.len()));
        } 
        Ok(Polygon{points:points})
    }
    pub fn get_triangle_area(&self) -> Result<f64, String> {
        let points = &self.points;
        if points.len() != 3{
            return Err("pointsは3点でなければいけません。".to_string())
        }
        let p1 = points[0];
        let p2 = points[1];
        let p3 = points[2];
        let zone_1 = p1.get_zone();
        let zone_2 = p2.get_zone();
        let zone_3 = p3.get_zone();
        if zone_1 != zone_2 || zone_2 != zone_3 || zone_3 != zone_1 {
            return Err(format!("3点の座標系が{:?},{:?},{:?}と異なっています。", zone_1, zone_2, zone_3 ));
        } 
        let (p1_px, p1_py) = p1.get_point();
        let (p2_px, p2_py) = p2.get_point();
        let (p3_px, p3_py) = p3.get_point();
        let p1_x = p1_px.get();
        let p1_y = p1_py.get();
        let p2_x = p2_px.get();
        let p2_y = p2_py.get();
        let p3_x = p3_px.get();
        let p3_y = p3_py.get();
        let delta1 = (p1_y - p2_y) / (p1_x - p2_x);
        let delta2 = (p1_y - p3_y) / (p1_x - p3_x);
        // s  = 1/2 |sigma(x_k * y_k+1 - x_k+1 * y_k))|
        let s1 = p1_x * p2_y - p2_x * p1_y;
        let s2 = p2_x * p3_y - p3_x * p2_y;
        let s3 = p3_x * p1_y - p1_x * p3_y;
        Ok(0.5 * (s1 + s2 + s3).abs())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanePoint {
    zone: Zone,
    x: PlaneX,
    y: PlaneY,
}

impl PlanePoint {
    pub fn new(zone: Zone, x: PlaneX, y: PlaneY) -> Self {
        PlanePoint { zone, x, y }
    }
    pub fn get_point(&self) -> (PlaneX, PlaneY) {
        (self.x, self.y)
    }
    pub fn get_zone(&self) -> Zone {
        self.zone
    }
    pub fn get_distance(&self, target: PlanePoint) -> Result<f64, String> {
        let start_zone = self.get_zone();
        let end_zone = target.get_zone();
        if start_zone != end_zone {
            return Err(format!(
                "self:{:?},target:{:?}で、座標の系が異なります。",
                start_zone, end_zone
            ));
        }
        let (start_px, start_py) = self.get_point();
        let (end_px, end_py) = target.get_point();
        let start_x = start_px.get();
        let start_y = start_py.get();
        let end_x = end_px.get();
        let end_y = end_py.get();
        Ok(((end_x - start_x).powf(2.0) + (end_y - start_y).powf(2.0)).powf(0.5))
    }
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn test_plane_point() {
        let zone = Zone::IX;
        let x = PlaneX::new(10.0).unwrap();
        let y = PlaneY::new(20.0).unwrap();
        let point = PlanePoint::new(zone, x, y);
        assert_eq!(point.get_point(), (x, y));
        assert_eq!(point.get_zone(), zone);
    }

    #[test]
    fn test_planex_infinite_value() {
        let val1 = f64::INFINITY;
        assert!(PlaneX::new(val1).is_err());
    }

    #[test]
    fn test_planex_neg_infinite_value() {
        let val2 = f64::NEG_INFINITY;
        assert!(PlaneX::new(val2).is_err());
    }

    #[test]
    fn test_planex_nan_value() {
        let val3 = f64::NAN;
        assert!(PlaneX::new(val3).is_err());
    }

    #[test]
    fn test_planey_infinite_value() {
        let val1 = f64::INFINITY;
        assert!(PlaneY::new(val1).is_err());
    }

    #[test]
    fn test_planey_neg_infinite_value() {
        let val2 = f64::NEG_INFINITY;
        assert!(PlaneY::new(val2).is_err());
    }

    #[test]
    fn test_planey_nan_value() {
        let val3 = f64::NAN;
        assert!(PlaneY::new(val3).is_err());
    }
    #[test]
    fn test_get_distance() {
        let p1 = PlanePoint::new(
            Zone::IX,
            PlaneX::new(1.0).unwrap(),
            PlaneY::new(2.0).unwrap(),
        );
        let p2 = PlanePoint::new(
            Zone::IX,
            PlaneX::new(1.0).unwrap(),
            PlaneY::new(1.0).unwrap(),
        );
        let distance1 = p1.get_distance(p2).unwrap();
        let p3 = PlanePoint::new(
            Zone::IX,
            PlaneX::new(3.0).unwrap(),
            PlaneY::new(0.0).unwrap(),
        );
        let p4 = PlanePoint::new(
            Zone::IX,
            PlaneX::new(0.0).unwrap(),
            PlaneY::new(4.0).unwrap(),
        );
        let distance2 = p3.get_distance(p4).unwrap();
        assert_eq!(distance2, 5.0);
        let p5 = PlanePoint::new(
            Zone::IX,
            PlaneX::new(0.0).unwrap(),
            PlaneY::new(0.0).unwrap(),
        );
        let p6 = PlanePoint::new(
            Zone::IX,
            PlaneX::new(0.0).unwrap(),
            PlaneY::new(0.0).unwrap(),
        );
        let distance3 = p5.get_distance(p6).unwrap();
        assert_eq!(distance3, 0.0);
    }

    #[test]
    fn test_get_distance_wrong_zone() {
        let p1 = PlanePoint::new(
            Zone::I,
            PlaneX::new(1.0).unwrap(),
            PlaneY::new(2.0).unwrap(),
        );
        let p2 = PlanePoint::new(
            Zone::IX,
            PlaneX::new(1.0).unwrap(),
            PlaneY::new(1.0).unwrap(),
        );
        assert!(p1.get_distance(p2).is_err());
    }
    #[test]
    fn test_triangle_area() {
        let p1 = PlanePoint::new(
            Zone::IX,
            PlaneX::new(0.0).unwrap(),
            PlaneY::new(0.0).unwrap(),
        );
        let p2 = PlanePoint::new(
            Zone::IX,
            PlaneX::new(3.0).unwrap(),
            PlaneY::new(0.0).unwrap(),
        );
        let p3 = PlanePoint::new(
            Zone::IX,
            PlaneX::new(0.0).unwrap(),
            PlaneY::new(4.0).unwrap(),
        );
        let points = vec![p1, p2, p3];
        let poly1 = Polygon::new(points).unwrap();
        let area = poly1.get_triangle_area().unwrap();
        assert_eq!(area, 6.0);
    }
}
