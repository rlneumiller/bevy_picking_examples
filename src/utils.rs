use bevy::prelude::*;
use bevy::render::mesh::{Indices, VertexAttributeValues};
use bevy::render::mesh::{Mesh, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use std::collections::HashSet;

/// Performs ray-triangle intersection using the Moller-Trumbore algorithm.
/// Returns the distance `t` along the ray and the hit point if intersection occurs.
pub fn ray_triangle_intersect(
    ray_origin: Vec3,
    ray_dir: Vec3,
    v0: Vec3,
    v1: Vec3,
    v2: Vec3,
) -> Option<(f32, Vec3, Vec3)> {
    let edge1 = v1 - v0;
    let edge2 = v2 - v0;
    let h = ray_dir.cross(edge2);
    let det = edge1.dot(h);

    if det.abs() < 1e-8 {
        return None; // Ray is parallel to triangle
    }

    let inv_det = 1.0 / det;
    let s = ray_origin - v0;
    let u = s.dot(h) * inv_det;

    if u < 0.0 || u > 1.0 {
        return None;
    }

    let q = s.cross(edge1);
    let v = ray_dir.dot(q) * inv_det;

    if v < 0.0 || u + v > 1.0 {
        return None;
    }

    let t = edge2.dot(q) * inv_det;

    if t <= 1e-6 {
        return None; // Intersection is behind ray origin
    }

    let hit_point = ray_origin + ray_dir * t;
    let normal = edge1.cross(edge2).normalize();
    Some((t, hit_point, normal))
}

/// Processes triangles from indices and performs ray intersection.
/// Returns the closest hit information if any triangle is hit.
pub fn process_triangles_from_indices(
    indices: &[u32],
    positions: &[Vec3],
    transform: &GlobalTransform,
    ray_origin: Vec3,
    ray_dir: Vec3,
    mesh_handle: &Handle<Mesh>,
) -> Option<(Vec3, f32, Vec3, String)> {
    let mut closest_hit: Option<(Vec3, f32, Vec3, String)> = None;

    for tri in indices.chunks(3) {
        let ia = tri[0] as usize;
        let ib = tri[1] as usize;
        let ic = tri[2] as usize;
        if ia >= positions.len() || ib >= positions.len() || ic >= positions.len() {
            continue;
        }

        let a_local = positions[ia];
        let b_local = positions[ib];
        let c_local = positions[ic];
        let a = transform.transform_point(a_local);
        let b = transform.transform_point(b_local);
        let c = transform.transform_point(c_local);

        if let Some((t, hit_point, tri_normal)) = ray_triangle_intersect(ray_origin, ray_dir, a, b, c) {
            let world_normal = transform.rotation() * tri_normal;

            if closest_hit.is_none() || t < closest_hit.as_ref().unwrap().1 {
                let tri_info = format!(
                    "mesh={:?} indices=({},{},{}) a_local={:?} b_local={:?} c_local={:?} a_world={:?} b_world={:?} c_world={:?}",
                    mesh_handle, ia, ib, ic,
                    a_local, b_local, c_local,
                    a, b, c,
                );
                closest_hit = Some((hit_point, t, world_normal, tri_info));
            }
        }
    }

    closest_hit
}

/// Processes triangles when no indices are present (assumes positions are triangle list).
pub fn process_triangles_no_indices(
    positions: &[Vec3],
    transform: &GlobalTransform,
    ray_origin: Vec3,
    ray_dir: Vec3,
    mesh_handle: &Handle<Mesh>,
) -> Option<(Vec3, f32, Vec3, String)> {
    let mut closest_hit: Option<(Vec3, f32, Vec3, String)> = None;

    for i in (0..positions.len()).step_by(3) {
        if i + 2 >= positions.len() {
            break;
        }

        let a_local = positions[i];
        let b_local = positions[i + 1];
        let c_local = positions[i + 2];
        let a = transform.transform_point(a_local);
        let b = transform.transform_point(b_local);
        let c = transform.transform_point(c_local);

        if let Some((t, hit_point, tri_normal)) = ray_triangle_intersect(ray_origin, ray_dir, a, b, c) {
            let world_normal = transform.rotation() * tri_normal;

            if closest_hit.is_none() || t < closest_hit.as_ref().unwrap().1 {
                let tri_index = i / 3;
                let tri_info = format!(
                    "mesh={:?} tri_index={} a_local={:?} b_local={:?} c_local={:?} a_world={:?} b_world={:?} c_world={:?}",
                    mesh_handle, tri_index,
                    a_local, b_local, c_local,
                    a, b, c,
                );
                closest_hit = Some((hit_point, t, world_normal, tri_info));
            }
        }
    }

    closest_hit
}

/// Creates a wireframe mesh from a source mesh by extracting unique edges from triangles.
/// The resulting mesh uses LineList topology to render the edges as lines. Maybe not the best way to do this.
pub fn make_wireframe_from_mesh(src: &Mesh) -> Option<Mesh> {
    // Read positions
    let positions = match src.attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(VertexAttributeValues::Float32x3(p)) => p.clone(),
        _ => return None,
    };

    // Build a triangle index list (u32)
    let tri_indices: Vec<u32> = match src.indices() {
        Some(Indices::U32(v)) => v.clone(),
        Some(Indices::U16(v)) => v.iter().map(|&i| i as u32).collect(),
        None => {
            // assume positions are a triangle list: 0,1,2, 3,4,5, ...
            (0u32..positions.len() as u32).collect()
        }
    };

    // Convert triangles -> unique edges (undirected)
    let mut seen = HashSet::new();
    let mut line_indices: Vec<u32> = Vec::new();
    for tri in tri_indices.chunks(3) {

        if tri.len() < 3 {
            continue;
        }
        let a = tri[0];
        let b = tri[1];
        let c = tri[2];
        let edges = [(a, b), (b, c), (c, a)];
        for (u, v) in edges {
            let key = if u < v { (u, v) } else { (v, u) };
            if seen.insert(key) {
                // push as a line (pair)
                line_indices.push(key.0);
                line_indices.push(key.1);
            }
        }
    }

    // Create wireframe mesh with line-list topology
    let mut wire = Mesh::new(
        // This tells wgpu that the positions are list of lines
        // where every pair is a start and end point
        PrimitiveTopology::LineList,
        RenderAssetUsages::RENDER_WORLD,
    );
    
    wire.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    wire.insert_indices(Indices::U32(line_indices));
    Some(wire)
}
