//! Orthographic sunlight depth, baked once from the finished keep geometry.
//! Store the highest world Y along each ray. The shaders compare this against
//! the receiver height, so towers can shade both the ground and moving actors.
use super::*;

const SIZE: usize = 2048;
fn project(p: Vec3) -> Vec2 {
    ((p.xz() + vec2(1.18, 0.84) * p.y) / 64. + Vec2::splat(0.5)) * SIZE as f32
}
fn raster(depth: &mut [u8], triangle: [Vec3; 3]) {
    let [a, b, c] = triangle.map(project);
    let det = (b - a).perp_dot(c - a);
    if det.abs() < 0.0001 {
        return;
    }
    let lo = a.min(b).min(c).max(Vec2::ZERO).floor();
    let hi = a.max(b).max(c).min(Vec2::splat(SIZE as f32)).ceil();
    for y in lo.y as usize..hi.y as usize {
        for x in lo.x as usize..hi.x as usize {
            let v = vec2(x as f32 + 0.5, y as f32 + 0.5) - a;
            let u = v.perp_dot(c - a) / det;
            let w = (b - a).perp_dot(v) / det;
            if u < 0. || w < 0. || u + w > 1. {
                continue;
            }
            let height = triangle[0].y * (1. - u - w) + triangle[1].y * u + triangle[2].y * w;
            let texel = &mut depth[y * SIZE + x];
            *texel = (*texel).max((height * 20.).round() as u8);
        }
    }
}
pub(super) fn bake(world: &[StaticBatch]) -> Texture2D {
    let mut depth = vec![0; SIZE * SIZE];
    for batch in world {
        for face in batch.mesh.indices.chunks_exact(3) {
            raster(
                &mut depth,
                std::array::from_fn(|i| batch.mesh.vertices[face[i] as usize].position),
            );
        }
    }
    let rgba: Vec<_> = depth.into_iter().flat_map(|z| [z, z, z, 255]).collect();
    let map = Texture2D::from_rgba8(SIZE as u16, SIZE as u16, &rgba);
    map.set_filter(FilterMode::Nearest);
    map
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tallest_surface_occludes_independent_of_draw_order() {
        let mut depth = vec![0; SIZE * SIZE];
        for h in [2., 6., 1.] {
            let p = vec3(-1.18 * h, h, -0.84 * h);
            raster(
                &mut depth,
                [
                    p - Vec3::X - Vec3::Z,
                    p + Vec3::Z * 2.,
                    p + Vec3::X - Vec3::Z,
                ],
            );
        }
        assert_eq!(depth[SIZE / 2 * SIZE + SIZE / 2], 120);
        assert_eq!(depth[0], 0);
    }
}
