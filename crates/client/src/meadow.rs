//! Bake the lane, meadow and the shade at the feet of walls into the
//! ground once per place. The small stuff shares a mesh, so a blade of
//! grass costs a triangle and no entities.

use crate::seen::ground;
use bevy::asset::RenderAssetUsages;
use bevy::mesh::Indices;
use bevy::prelude::*;
use bevy::render::render_resource::PrimitiveTopology;
use tme_content::Scenery;
use tme_sim::geom::Shape;
use tme_sim::rng::Rng;

struct Stroke {
    start: Vec2,
    along: Vec2,
    length: f32,
    radius: f32,
}

impl Stroke {
    fn new(a: Vec2, b: Vec2, radius: f32) -> Self {
        Self {
            start: a,
            along: (b - a).normalize_or_zero(),
            length: a.distance(b),
            radius,
        }
    }

    fn distance(&self, p: Vec2) -> f32 {
        let v = p - self.start;
        (v - self.along * v.dot(self.along).clamp(0., self.length)).length() - self.radius
    }
}

fn linear(rgb: [f32; 3]) -> Vec3 {
    Vec3::from_array(rgb.map(Srgba::gamma_function))
}

fn at(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}

/// Distance from the nearest footprint. Let the shade bleed out from
/// under the model, with the darkest part right against the wall.
fn clearance(p: Vec2, solids: &[Shape]) -> f32 {
    solids
        .iter()
        .map(|shape| match shape {
            Shape::Circle { centre, radius } => {
                p.distance(ground(*centre).xz()) - *radius as f32 * 0.001
            }
            Shape::Box(rect) => {
                let a = ground(rect.min).xz();
                let b = ground(rect.max).xz();
                p.distance(p.clamp(a.min(b), a.max(b)))
            }
        })
        .fold(5., f32::min)
}

pub fn surface(scene: &Scenery, solids: &[Shape], turf: [f32; 3], lately: bool) -> (Mesh, Mesh) {
    let a = ground(scene.bounds.min).xz();
    let b = ground(scene.bounds.max).xz();
    let size = (b - a).abs();
    // Bound the vertex count even for very large maps.
    let cells = (size / 0.20)
        .ceil()
        .clamp(Vec2::ONE, Vec2::splat(480.))
        .as_uvec2();
    let step = size / cells.as_vec2();
    let mut random = Rng::new(1928);
    let mut trails = Vec::new();
    for path in &scene.paths {
        let radius = path.width as f32 / 2000.;
        let mut points = path.points.iter().map(|p| ground(*p).xz());
        if let Some(first) = points.next() {
            let mut last = first;
            if path.points.len() == 1 {
                trails.push(Stroke::new(first, first, radius));
            }
            for end in points {
                trails.push(Stroke::new(last, end, radius));
                last = end;
            }
        }
    }
    let floors: Vec<_> = scene
        .floors
        .iter()
        .map(|[a, b]| Rect::from_corners(ground(*a).xz(), ground(*b).xz()))
        .collect();
    let turf = linear(turf);
    let earth = linear(if lately {
        [0.66, 0.51, 0.68]
    } else {
        [0.61, 0.51, 0.43]
    });
    let mut positions = Vec::new();
    let mut colours = Vec::new();
    let mut indices = Vec::new();
    let mut detail = Detail::default();
    for floor in &floors {
        detail.pave(*floor, lately);
    }
    for stroke in &trails {
        if stroke.length == 0. && stroke.radius > 1. && stroke.radius < 12. {
            detail.curb(stroke.start, stroke.radius * 0.85, earth);
        }
    }
    for z in 0..=cells.y {
        for x in 0..=cells.x {
            let mut p = a.min(b) + Vec2::new(x as f32, z as f32) * step;
            if x > 0 && z > 0 && x < cells.x && z < cells.y {
                p += Vec2::new(random.spread(30) as f32, random.spread(30) as f32) * 0.01 * step;
            }
            let d = trails.iter().map(|s| s.distance(p)).fold(5., f32::min);
            let mottling =
                (p.x * 1.3 + (p.y * 1.8).cos()).sin() * (p.y * 1.1 + (p.x * 0.8).cos()).cos();
            let fleck = random.spread(100) as f32 * 0.01;
            let worn = (0.5 - (d + 0.18 * fleck + 0.22 * mottling) * 2.1).clamp(0., 1.);
            let shade = clearance(p, solids);
            let occlusion = 1. - 0.75 * (-2.4 * shade.max(0.)).exp();
            let grass = turf
                * Vec3::new(
                    1.0 + 0.38 * mottling,
                    1.0 + 0.2 * mottling,
                    1.0 - 0.18 * mottling,
                );
            let paved = floors.iter().any(|r| r.contains(p));
            let paint = if paved {
                earth * 0.25
            } else {
                grass.lerp(earth, worn) * (1. + 0.085 * fleck + 0.07 * mottling)
            } * occlusion;
            positions.push(at(p, 0.).to_array());
            colours.push(paint.extend(1.).to_array());
            if x == 0 || z == 0 {
                continue;
            }
            let i = (positions.len() - 1) as u32;
            let j = i - cells.x - 1;
            indices.extend([j - 1, i - 1, j, j, i - 1, i]);
            if paved || x + 2 >= cells.x || z + 2 >= cells.y || x < 2 || z < 2 || shade <= 0.01 {
                continue;
            }
            if d > 0.05 {
                if random.below(9) == 0 && mottling > -0.5 {
                    detail.tuft(p, grass, &mut random, lately);
                }
                if random.below(75) == 0 && (shade < 1. || mottling < -0.64) {
                    detail.shrub(p, turf, &mut random);
                }
            } else if x % 3 == 0 && z % 2 == 0 && random.below(10) < 4 {
                let stone = earth.lerp(Vec3::splat(0.35), 0.45) * (1. + fleck * 0.35) * occlusion;
                detail.stone(p, Vec2::new(0.25, 0.16) * (0.8 + fleck * 0.2), 0.026, stone);
            } else if random.below(12) == 0 {
                detail.stone(p, Vec2::new(0.055, 0.04), 0.012, paint * 0.62);
            }
        }
    }
    let normals = vec![Vec3::Y.to_array(); positions.len()];
    let mesh = mesh(positions, colours)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_indices(Indices::U32(indices));
    (mesh, detail.finish())
}

fn mesh(positions: Vec<[f32; 3]>, colours: Vec<[f32; 4]>) -> Mesh {
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
}

#[derive(Default)]
struct Detail {
    positions: Vec<[f32; 3]>,
    colours: Vec<[f32; 4]>,
}

impl Detail {
    fn finish(self) -> Mesh {
        mesh(self.positions, self.colours).with_computed_flat_normals()
    }

    fn triangle(&mut self, a: Vec3, b: Vec3, c: Vec3, colour: Vec3) {
        self.positions.extend([a, b, c].map(|v| v.to_array()));
        self.colours.extend([colour.extend(1.).to_array(); 3]);
    }

    /// Staggered courses of slate. In the burned hall the joints are
    /// wider, and a few flags have been taken up.
    fn pave(&mut self, floor: Rect, lately: bool) {
        let tiles = (floor.size() / Vec2::new(1.0, 0.75))
            .round()
            .clamp(Vec2::ONE, Vec2::splat(128.));
        let size = floor.size() / tiles;
        let gap = if lately { 0.01 } else { 0.025 };
        let mut rng = Rng::new(11);
        for row in 0..tiles.y as u32 {
            for col in 0..=tiles.x as u32 {
                let x = col as f32 - 0.5 * (row % 2) as f32;
                let start = floor.min + Vec2::new(x, row as f32) * size;
                let a = start.max(floor.min) + gap;
                let b = (start + size).min(floor.max) - gap;
                if a.x >= b.x || a.y >= b.y || (!lately && rng.below(7) == 0) {
                    continue;
                }
                let colour = if lately {
                    Vec3::new(0.34, 0.28, 0.48)
                } else {
                    Vec3::new(0.16, 0.145, 0.16)
                };
                let tint = colour * (0.78 + rng.below(40) as f32 * 0.01);
                let corner = |x, z| Vec3::new(x, 0.018, z);
                let [nw, sw, se, ne] = [
                    corner(a.x, a.y),
                    corner(a.x, b.y),
                    corner(b.x, b.y),
                    corner(b.x, a.y),
                ];
                self.triangle(nw, sw, se, tint);
                self.triangle(nw, se, ne, tint);
            }
        }
    }

    /// A border of cut stones around a circular court, with narrow
    /// joints between the blocks and the odd stone missing.
    fn curb(&mut self, centre: Vec2, radius: f32, earth: Vec3) {
        let n = (radius * std::f32::consts::TAU / 0.53).round() as u32;
        let step = std::f32::consts::TAU / n as f32;
        for i in 0..n {
            if i % 13 == 3 {
                continue;
            }
            let edge = |angle: f32, r| {
                at(
                    centre + Vec2::from_angle((i as f32 + angle) * step) * r,
                    0.037,
                )
            };
            let a = edge(0., radius);
            let b = edge(0., radius - 0.31);
            let c = edge(0.94, radius - 0.31);
            let d = edge(0.94, radius);
            let colour = earth.lerp(Vec3::splat(0.34), 0.7) * (0.85 + (i * 7 % 5) as f32 * 0.08);
            self.triangle(a, b, c, colour);
            self.triangle(a, c, d, colour);
        }
    }

    fn stone(&mut self, p: Vec2, size: Vec2, h: f32, colour: Vec3) {
        let rim = [
            (-0.74, -1.),
            (-1., 0.46),
            (-0.6, 1.),
            (0.73, 0.9),
            (1., 0.25),
            (0.85, -0.83),
        ];
        let corner = |i: usize| at(p + size * Vec2::from(rim[i % rim.len()]), h);
        for i in 0..rim.len() {
            self.triangle(corner(i), corner(i + 1), at(p, h * 1.18), colour);
        }
    }

    fn shrub(&mut self, p: Vec2, turf: Vec3, rng: &mut Rng) {
        for i in 0..4 {
            let r = 0.16 + rng.below(24) as f32 * 0.01;
            let centre = p + Vec2::from_angle(i as f32 * 2.4) * 0.28;
            let colour = turf * Vec3::new(0.42, 0.74, 0.8) * (0.55 + r * 2.);
            let point = |j| {
                at(
                    centre + Vec2::from_angle(j as f32 * std::f32::consts::TAU / 5.) * r,
                    0.18 * r,
                )
            };
            for j in 0..5 {
                self.triangle(point(j + 1), point(j), at(centre, 1.3 * r), colour);
                self.triangle(point(j), point(j + 1), at(centre, -r), colour * 0.6);
            }
        }
    }

    fn tuft(&mut self, p: Vec2, green: Vec3, rng: &mut Rng, lately: bool) {
        let flowers = rng.below(if lately { 5 } else { 12 }) == 0;
        let petals = if lately {
            if rng.below(3) == 0 {
                Vec3::new(2.8, 0.42, 1.3)
            } else {
                Vec3::new(0.38, 2.1, 1.9)
            }
        } else if rng.below(2) == 0 {
            Vec3::new(1., 0.57, 0.05)
        } else {
            Vec3::new(1., 0.87, 0.62)
        };
        let direction = rng.below(63) as f32 * 0.1;
        for i in 0..5 {
            let out = Vec2::from_angle(direction + i as f32 * 2.4);
            let height = (if flowers { 0.19 } else { 0.06 }) + rng.below(15) as f32 * 0.01;
            let width = out.perp() * 0.035;
            let root = p + out * 0.055;
            let tip = p + out * (0.1 + height * 0.38);
            self.triangle(
                at(root - width, 0.),
                at(root + width, 0.),
                at(tip, height),
                green * (1.15 + height * 3.),
            );
            if flowers && i < 3 {
                self.stone(tip, Vec2::splat(0.05), height, petals);
            }
        }
    }
}
