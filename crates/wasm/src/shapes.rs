use ubiquitous_umbrella::{
    Capsule, Cone, Cuboid, Cylinder, Disk, Ellipsoid, Polygon, Rectangle, Shape, Sphere,
    Tetrahedron, Torus, Triangle, Triangle3D,
};

/// The memory of a page has 32-bit addresses, so more points can never fit.
const MOST_POINTS: f64 = 100_000_000.0;
/// Above this, a JavaScript number cannot hold every whole number.
const LARGEST_SEED: f64 = 9_007_199_254_740_991.0;

/// Returns `n` points in one flat list. A bad value gives a message for the
/// reader of the page.
pub fn sample(
    shape: &str,
    parameters: &[f64],
    surface: bool,
    n: f64,
    seed: f64,
) -> Result<Vec<f64>, String> {
    let n = whole(n, MOST_POINTS, "the number of points")? as usize;
    let seed = whole(seed, LARGEST_SEED, "the seed")?;
    let p = parameters;
    let request = Request { surface, n, seed };
    match shape {
        "disk" => {
            let [radius, x, y] = exactly(shape, p)?;
            request.fill(Disk::new(radius, [x, y]))
        }
        "rectangle" => {
            let [w, h, x, y] = exactly(shape, p)?;
            request.fill(Rectangle::new([w, h], [x, y]))
        }
        "triangle" => request.fill(Triangle::new(vertices(&exactly::<6>(shape, p)?))),
        "polygon" => {
            let (pairs, rest) = p.as_chunks::<2>();
            if !rest.is_empty() {
                return Err("polygon needs two numbers for each vertex".into());
            }
            request.fill(Polygon::new(pairs))
        }
        "sphere" => {
            let [radius, x, y, z] = exactly(shape, p)?;
            request.fill(Sphere::new(radius, [x, y, z]))
        }
        "cuboid" => {
            let [a, b, c, x, y, z] = exactly(shape, p)?;
            request.fill(Cuboid::new([a, b, c], [x, y, z]))
        }
        "cylinder" => {
            let [radius, height, x, y, z] = exactly(shape, p)?;
            request.fill(Cylinder::new(radius, height, [x, y, z]))
        }
        "cone" => {
            let [radius, height, x, y, z] = exactly(shape, p)?;
            request.fill(Cone::new(radius, height, [x, y, z]))
        }
        "capsule" => {
            let [radius, height, x, y, z] = exactly(shape, p)?;
            request.fill(Capsule::new(radius, height, [x, y, z]))
        }
        "ellipsoid" => {
            let [a, b, c, x, y, z] = exactly(shape, p)?;
            request.fill(Ellipsoid::new([a, b, c], [x, y, z]))
        }
        "torus" => {
            let [major, minor, x, y, z] = exactly(shape, p)?;
            request.fill(Torus::new(major, minor, [x, y, z]))
        }
        "tetrahedron" => request.fill(Tetrahedron::new(vertices(&exactly::<12>(shape, p)?))),
        "triangle3d" => request.fill(Triangle3D::new(vertices(&exactly::<9>(shape, p)?))),
        _ => Err(format!("there is no shape named {shape:?}")),
    }
}

struct Request {
    surface: bool,
    n: usize,
    seed: u64,
}

impl Request {
    fn fill<const D: usize>(
        &self,
        shape: Result<impl Shape<D>, impl ToString>,
    ) -> Result<Vec<f64>, String> {
        let shape = shape.map_err(|e| e.to_string())?;
        let mut points = Vec::new();
        // A normal allocation stops the whole program when it fails.
        points
            .try_reserve_exact(self.n)
            .map_err(|_| "there is not enough memory for so many points".to_string())?;
        points.resize(self.n, [0.0; D]);
        // One call for all the points: each call starts the random numbers
        // again from the first block.
        if self.surface {
            shape.fill_surface(&mut points, self.seed);
        } else {
            shape.fill_interior(&mut points, self.seed);
        }
        Ok(points.into_flattened())
    }
}

fn whole(value: f64, largest: f64, name: &str) -> Result<u64, String> {
    if value.fract() == 0.0 && (0.0..=largest).contains(&value) {
        Ok(value as u64)
    } else {
        Err(format!("{name} must be a whole number from 0 to {largest}"))
    }
}

fn exactly<const N: usize>(shape: &str, parameters: &[f64]) -> Result<[f64; N], String> {
    parameters
        .try_into()
        .map_err(|_| format!("{shape} needs {N} numbers, not {}", parameters.len()))
}

/// Cuts a flat list of `D * V` numbers into `V` vertices.
fn vertices<const N: usize, const D: usize, const V: usize>(numbers: &[f64; N]) -> [[f64; D]; V] {
    const { assert!(N == D * V) };
    std::array::from_fn(|i| std::array::from_fn(|j| numbers[i * D + j]))
}
