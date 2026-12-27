//! Writes small STEP files. The same solid can be written in many ways, and
//! the seed picks one.

use std::fmt::Write;

pub type Point = [f64; 3];

const X: Point = [1.0, 0.0, 0.0];
const Y: Point = [0.0, 1.0, 0.0];
const Z: Point = [0.0, 0.0, 1.0];

pub fn cross(a: Point, b: Point) -> Point {
    [0, 1, 2].map(|i| a[(i + 1) % 3] * b[(i + 2) % 3] - a[(i + 2) % 3] * b[(i + 1) % 3])
}

fn minus(a: Point) -> Point {
    a.map(|v| -v)
}

/// An axis and a direction at a right angle to it.
#[derive(Clone, Copy)]
pub struct Axes {
    pub origin: Point,
    pub z: Point,
    pub x: Point,
}

pub fn axes(origin: Point, z: Point, x: Point) -> Axes {
    Axes { origin, z, x }
}

#[derive(Clone, Copy)]
pub enum Curve {
    Line,
    Circle(Axes, f64),
    /// The same circle, as a rational B-spline that goes all around.
    SplineCircle(Axes, f64),
    Ellipse(Axes, [f64; 2]),
}

#[derive(Clone, Copy)]
pub enum Surface {
    /// With the normal out of the solid.
    Plane(Point, Point),
    Cylinder(Axes, f64),
    /// The angle is in radians.
    Cone(Axes, f64, f64),
    Sphere(Axes, f64),
    Torus(Axes, f64, f64),
}

/// The entity, and if it is written in the other direction.
#[derive(Clone, Copy)]
pub struct Edge(usize, bool);

pub enum Loop {
    Edges(Vec<(Edge, bool)>),
    Corner(Point),
}

pub struct Writer {
    text: String,
    count: usize,
    seed: u64,
    /// The size of the unit of angles, in radians.
    pub angle: f64,
    /// How the points are placed: a turn, a size and a move.
    pub pose: Pose,
    solids: Vec<usize>,
}

#[derive(Clone, Copy)]
pub struct Pose {
    pub rows: [Point; 3],
    pub shift: Point,
}

impl Pose {
    pub const NONE: Self = Self {
        rows: [X, Y, Z],
        shift: [0.0; 3],
    };

    /// A turn around a slanted axis. Its numbers are whole numbers / 15.
    pub fn slanted() -> Self {
        let rows = [[-10.0, 2.0, 11.0], [10.0, -5.0, 10.0], [5.0, 14.0, 2.0]];
        Self {
            rows: rows.map(|row| row.map(|v| v / 15.0)),
            shift: [3.0, -7.0, 0.5],
        }
    }

    pub fn turn(&self, p: Point) -> Point {
        self.rows.map(|row| (0..3).map(|i| row[i] * p[i]).sum())
    }

    pub fn place(&self, p: Point) -> Point {
        let p = self.turn(p);
        [0, 1, 2].map(|i| p[i] + self.shift[i])
    }

    pub fn undo(&self, p: Point) -> Point {
        let p = [0, 1, 2].map(|i| p[i] - self.shift[i]);
        [0, 1, 2].map(|i| (0..3).map(|j| self.rows[j][i] * p[j]).sum())
    }
}

impl Writer {
    pub fn new(seed: u64) -> Self {
        Self {
            text: String::new(),
            count: 100,
            seed,
            angle: 1.0,
            pose: Pose::NONE,
            solids: Vec::new(),
        }
    }

    /// Picks yes or no. It is always no with the seed 0.
    fn flip(&mut self) -> bool {
        if self.seed == 0 {
            return false;
        }
        self.seed = self
            .seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.seed >> 63 == 1
    }

    pub fn add(&mut self, entity: &str) -> usize {
        self.count += 1;
        writeln!(self.text, "#{}={entity};", self.count).unwrap();
        self.count
    }

    fn list(ids: &[usize]) -> String {
        let ids: Vec<_> = ids.iter().map(|id| format!("#{id}")).collect();
        format!("({})", ids.join(","))
    }

    fn point(&mut self, p: Point) -> usize {
        let [x, y, z] = self.pose.place(p);
        self.add(&format!("CARTESIAN_POINT('',({x:?},{y:?},{z:?}))"))
    }

    fn direction(&mut self, p: Point) -> usize {
        let [x, y, z] = self.pose.turn(p);
        self.add(&format!("DIRECTION('',({x:?},{y:?},{z:?}))"))
    }

    pub fn axes(&mut self, a: Axes) -> usize {
        let ids = [
            self.point(a.origin),
            self.direction(a.z),
            self.direction(a.x),
        ];
        let [origin, z, x] = ids;
        self.add(&format!("AXIS2_PLACEMENT_3D('',#{origin},#{z},#{x})"))
    }

    fn curve(&mut self, curve: Curve, ends: [Point; 2]) -> usize {
        match curve {
            Curve::Line => {
                let way = [0, 1, 2].map(|i| ends[1][i] - ends[0][i]);
                let (point, way) = (self.point(ends[0]), self.direction(way));
                let vector = self.add(&format!("VECTOR('',#{way},1.0)"));
                self.add(&format!("LINE('',#{point},#{vector})"))
            }
            Curve::Circle(a, radius) => {
                let a = self.axes(a);
                self.add(&format!("CIRCLE('',#{a},{radius:?})"))
            }
            Curve::Ellipse(a, [long, short]) => {
                let a = self.axes(a);
                self.add(&format!("ELLIPSE('',#{a},{long:?},{short:?})"))
            }
            Curve::SplineCircle(a, radius) => {
                let y = cross(a.z, a.x);
                let ways = [[1, 0], [1, 1], [0, 1], [-1, 1], [-1, 0], [-1, -1], [0, -1]];
                let ways = ways.into_iter().chain([[1, -1], [1, 0]]);
                let points: Vec<_> = ways
                    .map(|way| {
                        let [u, v] = way.map(|w| f64::from(w) * radius);
                        self.point([0, 1, 2].map(|i| a.origin[i] + u * a.x[i] + v * y[i]))
                    })
                    .collect();
                let w = 0.5f64.sqrt();
                self.add(&format!(
                    "(BOUNDED_CURVE()B_SPLINE_CURVE(2,{},.UNSPECIFIED.,.T.,.F.)\
                     B_SPLINE_CURVE_WITH_KNOTS((3,2,2,2,3),(0.0,0.25,0.5,0.75,1.0),.UNSPECIFIED.)\
                     CURVE()GEOMETRIC_REPRESENTATION_ITEM()\
                     RATIONAL_B_SPLINE_CURVE((1.0,{w:?},1.0,{w:?},1.0,{w:?},1.0,{w:?},1.0))\
                     REPRESENTATION_ITEM(''))",
                    Self::list(&points)
                ))
            }
        }
    }

    /// An edge from one point to another one, in the direction of its curve.
    pub fn edge(&mut self, a: Point, b: Point, curve: Curve) -> Edge {
        let start = self.point(a);
        let start = self.add(&format!("VERTEX_POINT('',#{start})"));
        let end = if a == b {
            start
        } else {
            let end = self.point(b);
            self.add(&format!("VERTEX_POINT('',#{end})"))
        };
        // The curve can go the other way, and the edge too.
        let is_back = self.flip();
        let turned = |a: Axes| axes(a.origin, minus(a.z), a.x);
        let curve = match (curve, is_back) {
            (Curve::Line, true) => self.curve(curve, [b, a]),
            (Curve::Circle(a, radius), true) => {
                self.curve(Curve::Circle(turned(a), radius), [a.x; 2])
            }
            (Curve::Ellipse(a, sizes), true) => {
                self.curve(Curve::Ellipse(turned(a), sizes), [a.x; 2])
            }
            (Curve::SplineCircle(a, radius), true) => {
                self.curve(Curve::SplineCircle(turned(a), radius), [a.x; 2])
            }
            _ => self.curve(curve, [a, b]),
        };
        let is_reversed = self.flip();
        let ends = if is_reversed {
            [end, start]
        } else {
            [start, end]
        };
        let sense = flag(is_back == is_reversed);
        let [a, b] = ends;
        let id = self.add(&format!("EDGE_CURVE('',#{a},#{b},#{curve},{sense})"));
        Edge(id, is_reversed)
    }

    /// The loops go around the face with the face on the left, seen from
    /// outside of the solid. `is_out` tells if the normal of the surface
    /// points out of the solid. A plane does not use it.
    pub fn face(&mut self, surface: Surface, is_out: bool, loops: &[Loop]) -> usize {
        let mut sense = is_out;
        let surface = match surface {
            Surface::Plane(p, out) => {
                sense = !self.flip();
                let z = if sense { out } else { minus(out) };
                let helper = if z[0].abs() > 0.9 { Y } else { X };
                let x = cross(z, helper);
                let a = self.axes(axes(p, z, x));
                self.add(&format!("PLANE('',#{a})"))
            }
            Surface::Cylinder(a, radius) => {
                let a = self.axes(a);
                self.add(&format!("CYLINDRICAL_SURFACE('',#{a},{radius:?})"))
            }
            Surface::Cone(a, radius, angle) => {
                let (a, angle) = (self.axes(a), angle / self.angle);
                self.add(&format!("CONICAL_SURFACE('',#{a},{radius:?},{angle:?})"))
            }
            Surface::Sphere(a, radius) => {
                let a = self.axes(a);
                self.add(&format!("SPHERICAL_SURFACE('',#{a},{radius:?})"))
            }
            Surface::Torus(a, major, minor) => {
                let a = self.axes(a);
                self.add(&format!("TOROIDAL_SURFACE('',#{a},{major:?},{minor:?})"))
            }
        };
        let mut bounds = Vec::new();
        for one in loops {
            let (id, is_forward) = match one {
                Loop::Corner(p) => {
                    let point = self.point(*p);
                    let vertex = self.add(&format!("VERTEX_POINT('',#{point})"));
                    (self.add(&format!("VERTEX_LOOP('',#{vertex})")), true)
                }
                Loop::Edges(edges) => {
                    let mut edges = edges.clone();
                    let is_back = self.flip();
                    if is_back {
                        edges.reverse();
                    }
                    if self.flip() {
                        edges.rotate_left(1);
                    }
                    let ids: Vec<_> = edges
                        .iter()
                        .map(|(Edge(id, is_reversed), way)| {
                            let way = flag((way != is_reversed) != is_back);
                            self.add(&format!("ORIENTED_EDGE('',*,*,#{id},{way})"))
                        })
                        .collect();
                    let ids = Self::list(&ids);
                    (self.add(&format!("EDGE_LOOP('',{ids})")), !is_back)
                }
            };
            let way = flag(is_forward);
            bounds.push(self.add(&format!("FACE_BOUND('',#{id},{way})")));
        }
        if self.flip() {
            bounds.reverse();
        }
        let (bounds, sense) = (Self::list(&bounds), flag(sense));
        self.add(&format!("ADVANCED_FACE('',{bounds},#{surface},{sense})"))
    }

    /// Each cavity is a list of faces.
    pub fn solid(&mut self, name: &str, faces: &[usize], cavities: &[Vec<usize>]) -> usize {
        let faces = Self::list(faces);
        let outer = self.add(&format!("CLOSED_SHELL('',{faces})"));
        let mut voids = Vec::new();
        for faces in cavities {
            let faces = Self::list(faces);
            let shell = self.add(&format!("CLOSED_SHELL('',{faces})"));
            // Programs do not agree on this direction.
            let way = flag(self.flip());
            voids.push(self.add(&format!("ORIENTED_CLOSED_SHELL('',*,#{shell},{way})")));
        }
        let solid = if voids.is_empty() {
            self.add(&format!("MANIFOLD_SOLID_BREP('{name}',#{outer})"))
        } else {
            let voids = Self::list(&voids);
            self.add(&format!("BREP_WITH_VOIDS('{name}',#{outer},{voids})"))
        };
        self.solids.push(solid);
        solid
    }

    /// A shape with some solids, and the part that it belongs to.
    pub fn part(&mut self, items: &[usize]) -> Part {
        let items = Self::list(items);
        let shape = self.add(&format!(
            "ADVANCED_BREP_SHAPE_REPRESENTATION('',{items},#20)"
        ));
        let product = self.add("PRODUCT('part','part',$,(#3))");
        let formation = self.add(&format!("PRODUCT_DEFINITION_FORMATION('',$,#{product})"));
        let definition = self.add(&format!("PRODUCT_DEFINITION('',$,#{formation},#4)"));
        let of = self.add(&format!("PRODUCT_DEFINITION_SHAPE('','',#{definition})"));
        self.add(&format!("SHAPE_DEFINITION_REPRESENTATION(#{of},#{shape})"));
        Part { shape, definition }
    }

    /// Puts a part in another one. Its axes `from` go to the axes `to`.
    pub fn put(&mut self, part: &Part, inside: &Part, from: Axes, to: Axes) {
        let (from, to) = (self.axes(from), self.axes(to));
        let turn = self.add(&format!("ITEM_DEFINED_TRANSFORMATION('','',#{from},#{to})"));
        let (outer, inner) = (inside.definition, part.definition);
        let usage = self.add(&format!(
            "NEXT_ASSEMBLY_USAGE_OCCURRENCE('','','',#{outer},#{inner},$)"
        ));
        let of = self.add(&format!("PRODUCT_DEFINITION_SHAPE('','',#{usage})"));
        let (a, b) = (part.shape, inside.shape);
        let link = self.add(&format!(
            "(REPRESENTATION_RELATIONSHIP('','',#{a},#{b})\
             REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION(#{turn})\
             SHAPE_REPRESENTATION_RELATIONSHIP())"
        ));
        self.add(&format!(
            "CONTEXT_DEPENDENT_SHAPE_REPRESENTATION(#{link},#{of})"
        ));
    }

    /// Another way to place a part: a copy with the axes `from` at `to`. The
    /// result is a new item for a part or for a drawing.
    pub fn copy(&mut self, part: &Part, from: Axes, to: Axes) -> usize {
        let (from, to) = (self.axes(from), self.axes(to));
        let shape = part.shape;
        let map = self.add(&format!("REPRESENTATION_MAP(#{from},#{shape})"));
        self.add(&format!("MAPPED_ITEM('',#{map},#{to})"))
    }

    /// A drawing that shows some items. It can have a second type.
    pub fn drawing(&mut self, items: &[usize], is_mixed: bool) {
        let items = Self::list(items);
        self.add(&if is_mixed {
            format!(
                "(DRAUGHTING_MODEL()REPRESENTATION('',{items},#20)\
                 SHAPE_REPRESENTATION()TESSELLATED_SHAPE_REPRESENTATION())"
            )
        } else {
            format!("DRAUGHTING_MODEL('',{items},#20)")
        });
    }

    /// The whole file. Without parts, all the solids are in one part.
    pub fn finish(mut self) -> String {
        if !self.text.contains("SHAPE_DEFINITION_REPRESENTATION") {
            let solids = self.solids.clone();
            self.part(&solids);
        }
        // CAD programs write the size of a degree with a few digits only.
        let angle = if self.angle == 1.0 {
            "#11=(NAMED_UNIT(*)PLANE_ANGLE_UNIT()SI_UNIT($,.RADIAN.));".into()
        } else {
            format!(
                "#13=(NAMED_UNIT(*)PLANE_ANGLE_UNIT()SI_UNIT($,.RADIAN.));\n\
                 #14=DIMENSIONAL_EXPONENTS(0.0,0.0,0.0,0.0,0.0,0.0,0.0);\n\
                 #15=PLANE_ANGLE_MEASURE_WITH_UNIT(PLANE_ANGLE_MEASURE({:.10}),#13);\n\
                 #11=(CONVERSION_BASED_UNIT('DEGREE',#15)NAMED_UNIT(#14)PLANE_ANGLE_UNIT());",
                self.angle
            )
        };
        format!(
            "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\n\
             FILE_NAME('','2026-12-27T12:00:00',(''),(''),'','','');\n\
             FILE_SCHEMA(('CONFIG_CONTROL_DESIGN'));\nENDSEC;\nDATA;\n\
             #1=APPLICATION_CONTEXT('mechanical design');\n\
             #3=PRODUCT_CONTEXT('',#1,'mechanical');\n\
             #4=PRODUCT_DEFINITION_CONTEXT('part definition',#1,'design');\n\
             #10=(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT(.MILLI.,.METRE.));\n{angle}\n\
             #12=(NAMED_UNIT(*)SI_UNIT($,.STERADIAN.)SOLID_ANGLE_UNIT());\n\
             #20=(GEOMETRIC_REPRESENTATION_CONTEXT(3)\
             GLOBAL_UNIT_ASSIGNED_CONTEXT((#10,#11,#12))REPRESENTATION_CONTEXT('',''));\n\
             {}ENDSEC;\nEND-ISO-10303-21;\n",
            self.text
        )
    }
}

pub struct Part {
    shape: usize,
    definition: usize,
}

fn flag(is_true: bool) -> &'static str {
    if is_true {
        ".T."
    } else {
        ".F."
    }
}
