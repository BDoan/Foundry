//! Plain mesh data built from primitives: positions, normals, UVs and triangles, with no engine
//! types. The editor turns it into a Bevy mesh; exporters (glTF, Kiln, Black Fold) read it too.
//!
//! Triangles wind counter-clockwise seen from outside (Bevy's and glTF's front face). UVs are in
//! metres along the surface, so a 1 m grid texture tiles at true size on every shape.

use glam::{Vec2, Vec3};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshData {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub indices: Vec<u32>,
}

impl MeshData {
    pub fn vertex_count(&self) -> usize {
        self.positions.len()
    }

    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }

    /// Smallest and largest corner, or `None` when empty.
    pub fn bounds(&self) -> Option<(Vec3, Vec3)> {
        let mut it = self.positions.iter().map(|p| Vec3::from(*p));
        let first = it.next()?;
        Some(it.fold((first, first), |(lo, hi), p| (lo.min(p), hi.max(p))))
    }

    fn push(&mut self, p: Vec3, n: Vec3, uv: Vec2) -> u32 {
        self.positions.push(p.into());
        self.normals.push(n.into());
        self.uvs.push(uv.into());
        (self.positions.len() - 1) as u32
    }

    /// One triangle, wound so it faces the way its vertices' normals point.
    fn tri(&mut self, a: u32, b: u32, c: u32) {
        let p = |i: u32| Vec3::from(self.positions[i as usize]);
        let n = |i: u32| Vec3::from(self.normals[i as usize]);
        let face = (p(b) - p(a)).cross(p(c) - p(a));
        if face.dot(n(a) + n(b) + n(c)) >= 0.0 {
            self.indices.extend([a, b, c]);
        } else {
            self.indices.extend([a, c, b]);
        }
    }

    /// Flat-face UVs: the face's two in-plane axes, in metres.
    fn planar_uv(p: Vec3, normal: Vec3) -> Vec2 {
        let a = normal.abs();
        if a.y >= a.x && a.y >= a.z {
            Vec2::new(p.x, -p.z)
        } else if a.x >= a.z {
            Vec2::new(-p.z * normal.x.signum(), -p.y)
        } else {
            Vec2::new(p.x * normal.z.signum(), -p.y)
        }
    }

    /// A flat four-cornered face; corners go round the face in either direction.
    pub fn add_quad(&mut self, corners: [Vec3; 4], normal: Vec3) {
        let n = normal.normalize();
        let i: Vec<u32> = corners.iter().map(|&p| self.push(p, n, Self::planar_uv(p, n))).collect();
        self.tri(i[0], i[1], i[2]);
        self.tri(i[0], i[2], i[3]);
    }

    /// A flat triangle.
    pub fn add_triangle(&mut self, corners: [Vec3; 3], normal: Vec3) {
        let n = normal.normalize();
        let i: Vec<u32> = corners.iter().map(|&p| self.push(p, n, Self::planar_uv(p, n))).collect();
        self.tri(i[0], i[1], i[2]);
    }

    /// An axis-aligned box from `min` to `max`, 6 flat faces.
    pub fn add_box(&mut self, min: Vec3, max: Vec3) {
        let (a, b) = (min, max);
        let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        self.add_quad([v(b.x, a.y, a.z), v(b.x, a.y, b.z), v(b.x, b.y, b.z), v(b.x, b.y, a.z)], Vec3::X);
        self.add_quad([v(a.x, a.y, a.z), v(a.x, a.y, b.z), v(a.x, b.y, b.z), v(a.x, b.y, a.z)], Vec3::NEG_X);
        self.add_quad([v(a.x, b.y, a.z), v(b.x, b.y, a.z), v(b.x, b.y, b.z), v(a.x, b.y, b.z)], Vec3::Y);
        self.add_quad([v(a.x, a.y, a.z), v(b.x, a.y, a.z), v(b.x, a.y, b.z), v(a.x, a.y, b.z)], Vec3::NEG_Y);
        self.add_quad([v(a.x, a.y, b.z), v(b.x, a.y, b.z), v(b.x, b.y, b.z), v(a.x, b.y, b.z)], Vec3::Z);
        self.add_quad([v(a.x, a.y, a.z), v(b.x, a.y, a.z), v(b.x, b.y, a.z), v(a.x, b.y, a.z)], Vec3::NEG_Z);
    }

    /// A wedge on y = 0, `width` along X, climbing `height` over `depth` toward -Z.
    pub fn add_wedge(&mut self, width: f32, height: f32, depth: f32) {
        let (x, f, b) = (width / 2.0, depth / 2.0, -depth / 2.0);
        let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        self.add_quad([v(-x, 0.0, f), v(x, 0.0, f), v(x, 0.0, b), v(-x, 0.0, b)], Vec3::NEG_Y);
        self.add_quad([v(-x, 0.0, b), v(x, 0.0, b), v(x, height, b), v(-x, height, b)], Vec3::NEG_Z);
        self.add_quad([v(-x, 0.0, f), v(x, 0.0, f), v(x, height, b), v(-x, height, b)], Vec3::new(0.0, depth, height));
        self.add_triangle([v(x, 0.0, f), v(x, 0.0, b), v(x, height, b)], Vec3::X);
        self.add_triangle([v(-x, 0.0, f), v(-x, 0.0, b), v(-x, height, b)], Vec3::NEG_X);
    }

    /// An upright cylinder standing on y = 0, smooth sides, flat caps.
    pub fn add_cylinder(&mut self, radius: f32, height: f32, segments: u32) {
        let s = segments.max(3);
        let around = std::f32::consts::TAU * radius;
        let mut ring = Vec::with_capacity(s as usize + 1);
        for i in 0..=s {
            let t = i as f32 / s as f32;
            let (sin, cos) = (t * std::f32::consts::TAU).sin_cos();
            let n = Vec3::new(cos, 0.0, sin);
            let lo = self.push(n * radius, n, Vec2::new(t * around, 0.0));
            let hi = self.push(n * radius + Vec3::Y * height, n, Vec2::new(t * around, -height));
            ring.push((lo, hi));
        }
        for w in ring.windows(2) {
            let ((a, b), (c, d)) = (w[0], w[1]);
            self.tri(a, c, d);
            self.tri(a, d, b);
        }
        for (y, n) in [(height, Vec3::Y), (0.0, Vec3::NEG_Y)] {
            let center = self.push(Vec3::Y * y, n, Vec2::ZERO);
            let edge: Vec<u32> = (0..s)
                .map(|i| {
                    let (sin, cos) = (i as f32 / s as f32 * std::f32::consts::TAU).sin_cos();
                    let p = Vec3::new(cos * radius, y, sin * radius);
                    self.push(p, n, Self::planar_uv(p, n))
                })
                .collect();
            for i in 0..s as usize {
                self.tri(center, edge[i], edge[(i + 1) % s as usize]);
            }
        }
    }

    /// A UV sphere resting on y = 0 (its centre at y = radius), smooth normals.
    pub fn add_sphere(&mut self, radius: f32, segments: u32, rings: u32) {
        let (s, r) = (segments.max(3), rings.max(2));
        let center = Vec3::Y * radius;
        let around = std::f32::consts::TAU * radius;
        let first = self.positions.len() as u32;
        for j in 0..=r {
            let phi = j as f32 / r as f32 * std::f32::consts::PI;
            for i in 0..=s {
                let theta = i as f32 / s as f32 * std::f32::consts::TAU;
                let n = Vec3::new(phi.sin() * theta.cos(), phi.cos(), phi.sin() * theta.sin());
                self.push(center + n * radius, n, Vec2::new(i as f32 / s as f32 * around, phi * radius));
            }
        }
        let at = |j: u32, i: u32| first + j * (s + 1) + i;
        for j in 0..r {
            for i in 0..s {
                let (a, b, c, d) = (at(j, i), at(j, i + 1), at(j + 1, i), at(j + 1, i + 1));
                if j > 0 {
                    self.tri(a, b, d);
                }
                if j + 1 < r {
                    self.tri(a, d, c);
                }
            }
        }
    }

    /// Self-check used by tests and before export: matching lengths, indices in range, unit
    /// normals, no zero-area triangles, every triangle facing the way its normals point.
    pub fn check(&self) -> Result<(), String> {
        let n = self.positions.len();
        if self.normals.len() != n || self.uvs.len() != n {
            return Err("positions, normals and uvs differ in length".into());
        }
        if n == 0 || self.indices.is_empty() || self.indices.len() % 3 != 0 {
            return Err("no triangles".into());
        }
        if let Some(bad) = self.indices.iter().find(|&&i| i as usize >= n) {
            return Err(format!("index {bad} out of range ({n} vertices)"));
        }
        for (k, nm) in self.normals.iter().enumerate() {
            let l = Vec3::from(*nm).length();
            if (l - 1.0).abs() > 1e-3 {
                return Err(format!("normal {k} has length {l}"));
            }
        }
        for (k, t) in self.indices.chunks(3).enumerate() {
            let p = |i: u32| Vec3::from(self.positions[i as usize]);
            let face = (p(t[1]) - p(t[0])).cross(p(t[2]) - p(t[0]));
            if face.length_squared() < 1e-14 {
                return Err(format!("triangle {k} has no area"));
            }
            let normals: Vec3 = t.iter().map(|&i| Vec3::from(self.normals[i as usize])).sum();
            if face.dot(normals) <= 0.0 {
                return Err(format!("triangle {k} faces inward"));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn box_faces_point_out_and_tile_in_metres() {
        let mut m = MeshData::default();
        m.add_box(Vec3::splat(-1.0), Vec3::splat(1.0));
        m.check().unwrap();
        assert_eq!(m.vertex_count(), 24);
        assert_eq!(m.triangle_count(), 12);
        // Each face's normal points away from the centre.
        for (p, n) in m.positions.iter().zip(&m.normals) {
            assert!(Vec3::from(*p).dot(Vec3::from(*n)) > 0.0);
        }
        // A 2 m face spans 2 units of UV.
        let span = m.uvs.iter().map(|uv| uv[0]).fold(f32::MIN, f32::max) - m.uvs.iter().map(|uv| uv[0]).fold(f32::MAX, f32::min);
        assert!((span - 2.0).abs() < 1e-5);
    }

    #[test]
    fn curved_shapes_pass_the_check() {
        let mut m = MeshData::default();
        m.add_cylinder(0.5, 2.0, 16);
        m.check().unwrap();
        let mut m = MeshData::default();
        m.add_sphere(1.0, 12, 6);
        m.check().unwrap();
        let mut m = MeshData::default();
        m.add_wedge(1.0, 1.0, 2.0);
        m.check().unwrap();
    }

    #[test]
    fn check_catches_inward_triangles() {
        let mut m = MeshData::default();
        m.add_box(Vec3::ZERO, Vec3::ONE);
        m.indices.swap(0, 1);
        assert!(m.check().unwrap_err().contains("inward"));
    }
}
