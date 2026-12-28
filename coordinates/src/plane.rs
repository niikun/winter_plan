#[derive(Debug, PartialEq)]
pub enum CoordError {
    OutOfRange(String),
    InvalidValue(String),
    DifferentZone(String),
    InsufficientPoints(String)
}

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
    pub fn new(x: f64) -> Result<Self, CoordError> {
        if !x.is_finite() {
            Err(CoordError::InvalidValue(format!("{:?}は不正な数字です。",x)))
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
    pub fn new(y: f64) -> Result<Self, CoordError> {
        if !y.is_finite() {
            Err(CoordError::InvalidValue(format!("{:?}は不正な数字です。",y)))
        } else {
            Ok(PlaneY { y })
        }
    }

    pub fn get(&self) -> f64 {
        self.y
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
    pub fn get_distance(&self, target: PlanePoint) -> Result<f64, CoordError> {
        let start_zone = self.get_zone();
        let end_zone = target.get_zone();
        if start_zone != end_zone {
            return Err(CoordError::DifferentZone(format!("{:?}と{:?}が異なっています。",start_zone, end_zone)));
        }
        let start_x = self.x();
        let start_y = self.y();
        let end_x = target.x();
        let end_y = target.y();
        Ok(((end_x - start_x).powf(2.0) + (end_y - start_y).powf(2.0)).powf(0.5))
    }
    pub fn x(&self) -> f64 {
        self.x.get()
    }

    pub fn y(&self) -> f64 {
        self.y.get()
    }
}

/// 多角形をPlanePointのVectorで表す。
#[derive(Clone, Debug, PartialEq)]
pub struct Polygon {
    points: Vec<PlanePoint>,
}

impl Polygon {
    pub fn new(points: Vec<PlanePoint>) -> Result<Polygon, CoordError> {
        if points.len() < 3 {
            return Err(CoordError::InsufficientPoints(format!("pointsの数が{:?}点しかありません。pointsは3点以上必要です。",points.len())));
        }
        let zone = points[0].get_zone();
        for (i, point) in points.iter().enumerate().skip(1) {
            if point.get_zone() != zone {
                return Err(CoordError::InsufficientPoints(format!("pointsの数が{:?}点しかありません。pointsは3点以上必要です。",points.len())));
            }
        }
        Ok(Polygon { points })
    }
    /// 多角形の面積をplane pointsのベクトルから算出する。
    pub fn get_area(&self) -> f64 {
        let points = &self.points;
        let point_len = points.len();
        let mut sum: f64 = 0.0;
        for i in 0..point_len {
            let j = (i + 1) % point_len;
            let point_i_x = points[i].x();
            let point_i_y = points[i].y();
            let point_j_x = points[j].x();
            let point_j_y = points[j].y();
            sum += point_i_x * point_j_y - point_j_x * point_i_y;
        }
        // s = 1/2 |sigma x_i * y_j - x_j * y_i|
        sum.abs() / 2.0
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
        assert_eq!(distance1, 1.0);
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
        let area = poly1.get_area();
        assert_eq!(area, 6.0);
    }
    #[test]
    fn test_get_area() {
        let p1 = PlanePoint::new(
            Zone::IX,
            PlaneX::new(0.0).unwrap(),
            PlaneY::new(0.0).unwrap(),
        );
        let p2 = PlanePoint::new(
            Zone::IX,
            PlaneX::new(2.0).unwrap(),
            PlaneY::new(0.0).unwrap(),
        );
        let p3 = PlanePoint::new(
            Zone::IX,
            PlaneX::new(2.0).unwrap(),
            PlaneY::new(2.0).unwrap(),
        );
        let p4 = PlanePoint::new(
            Zone::IX,
            PlaneX::new(0.0).unwrap(),
            PlaneY::new(2.0).unwrap(),
        );
        let polygon: Polygon = Polygon::new(vec![p1, p2, p3, p4]).unwrap();
        assert_eq!(polygon.get_area(), 4.0);
    }

    #[test]
    fn test_get_area_reverse() {
        let p1 = PlanePoint::new(
            Zone::IX,
            PlaneX::new(2.0).unwrap(),
            PlaneY::new(0.0).unwrap(),
        );
        let p2 = PlanePoint::new(
            Zone::IX,
            PlaneX::new(0.0).unwrap(),
            PlaneY::new(-2.0).unwrap(),
        );
        let p3 = PlanePoint::new(
            Zone::IX,
            PlaneX::new(-2.0).unwrap(),
            PlaneY::new(0.0).unwrap(),
        );
        let p4 = PlanePoint::new(
            Zone::IX,
            PlaneX::new(0.0).unwrap(),
            PlaneY::new(2.0).unwrap(),
        );
        let polygon: Polygon = Polygon::new(vec![p1, p2, p3, p4]).unwrap();
        assert_eq!(polygon.get_area(), 8.0);
    }

    #[test]
    fn test_polygon_new_different_zone() {
        let p1 = PlanePoint::new(
            Zone::IX,
            PlaneX::new(2.0).unwrap(),
            PlaneY::new(0.0).unwrap(),
        );
        let p2 = PlanePoint::new(
            Zone::IX,
            PlaneX::new(0.0).unwrap(),
            PlaneY::new(-2.0).unwrap(),
        );
        let p3 = PlanePoint::new(
            Zone::I,
            PlaneX::new(-2.0).unwrap(),
            PlaneY::new(0.0).unwrap(),
        );
        let p4 = PlanePoint::new(
            Zone::IX,
            PlaneX::new(0.0).unwrap(),
            PlaneY::new(2.0).unwrap(),
        );
        assert!(Polygon::new(vec![p1, p2, p3, p4]).is_err());
    }

    #[test]
    fn test_polygon_new_less_points() {
        let p1 = PlanePoint::new(
            Zone::IX,
            PlaneX::new(2.0).unwrap(),
            PlaneY::new(0.0).unwrap(),
        );
        let p2 = PlanePoint::new(
            Zone::IX,
            PlaneX::new(0.0).unwrap(),
            PlaneY::new(-2.0).unwrap(),
        );
        assert!(Polygon::new(vec![p1, p2]).is_err());
    }
}
