use bevy::prelude::*;
use bevy::render::mesh::{Indices, VertexAttributeValues};
use bevy::render::mesh::{Mesh, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use bevy_picking_examples::*;

// Test for make_wireframe_from_mesh with U16 indices
#[test]
fn test_make_wireframe_from_mesh_with_indices_u16() {
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);

    // Cube vertices
    let positions: Vec<[f32; 3]> = vec![
        [-0.5, -0.5, -0.5], // 0
        [0.5, -0.5, -0.5],  // 1
        [0.5, 0.5, -0.5],   // 2
        [-0.5, 0.5, -0.5],  // 3
        [-0.5, -0.5, 0.5],  // 4
        [0.5, -0.5, 0.5],   // 5
        [0.5, 0.5, 0.5],    // 6
        [-0.5, 0.5, 0.5],   // 7
    ];
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);

    // Cube indices (U16) (use u16 (vs u8) for more specific test coverage/memory alignment/etc)
    let indices: Vec<u16> = vec![
        0, 1, 2, 2, 3, 0, // front
        1, 5, 6, 6, 2, 1, // right
        5, 4, 7, 7, 6, 5, // back
        4, 0, 3, 3, 7, 4, // left
        3, 2, 6, 6, 7, 3, // top
        4, 5, 1, 1, 0, 4, // bottom
    ];
    mesh.insert_indices(Indices::U16(indices));

    let wireframe = make_wireframe_from_mesh(&mesh).unwrap();

    // Verify the wireframe has the correct topology
    assert_eq!(wireframe.primitive_topology(), PrimitiveTopology::LineList);

    // Verify positions are preserved
    if let Some(VertexAttributeValues::Float32x3(pos)) = wireframe.attribute(Mesh::ATTRIBUTE_POSITION) {
        assert_eq!(pos.len(), 8); // 8 vertices
    } else {
        panic!("Positions attribute not found or wrong type");
    }

    // Verify indices exist and are correct
    if let Some(Indices::U32(line_indices)) = wireframe.indices() {
        // Should have an even number of indices (pairs for line list)
        assert_eq!(line_indices.len() % 2, 0);
        assert!(line_indices.len() > 0); // Should have some lines

        // Verify all indices are within bounds
        for &idx in line_indices {
            assert!(idx < 8);
        }
    } else {
        panic!("Indices not found or wrong type");
    }
}

// Test for make_wireframe_from_mesh with no indices (triangle list)
#[test]
fn test_make_wireframe_from_mesh_no_indices_triangle_list() {
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);

    // Two triangles as a list
    let positions: Vec<[f32; 3]> = vec![
        [-1.0, -1.0, 0.0], // Triangle 1
        [1.0, -1.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, -1.0, 1.0], // Triangle 2
        [1.0, 1.0, 1.0],
        [-1.0, 1.0, 1.0],
    ];
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    // No indices - should treat as triangle list

    let wireframe = make_wireframe_from_mesh(&mesh).unwrap();

    // Verify the wireframe has the correct topology
    assert_eq!(wireframe.primitive_topology(), PrimitiveTopology::LineList);

    // Verify positions are preserved
    if let Some(VertexAttributeValues::Float32x3(pos)) = wireframe.attribute(Mesh::ATTRIBUTE_POSITION) {
        assert_eq!(pos.len(), 6); // 6 vertices
    } else {
        panic!("Positions attribute not found or wrong type");
    }

    // Verify indices exist and are correct
    if let Some(Indices::U32(line_indices)) = wireframe.indices() {
        // Should have an even number of indices (pairs for line list)
        assert_eq!(line_indices.len() % 2, 0);
        assert!(line_indices.len() > 0); // Should have some lines

        // Verify all indices are within bounds
        for &idx in line_indices {
            assert!(idx < 6);
        }
    } else {
        panic!("Indices not found or wrong type");
    }
}

// Test for make_wireframe_from_mesh with indices not multiple of 3
#[test]
fn test_make_wireframe_from_mesh_indices_not_multiple_of_3() {
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);

    // Cube vertices
    let positions: Vec<[f32; 3]> = vec![
        [-0.5, -0.5, -0.5], // 0
        [0.5, -0.5, -0.5],  // 1
        [0.5, 0.5, -0.5],   // 2
        [-0.5, 0.5, -0.5],  // 3
    ];
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);

    // Indices with length not multiple of 3 (should skip the last incomplete triangle)
    let indices: Vec<u32> = vec![
        0, 1, 2, // Complete triangle
        1, 2     // Incomplete triangle (only 2 indices)
    ];
    mesh.insert_indices(Indices::U32(indices));

    let wireframe = make_wireframe_from_mesh(&mesh).unwrap();

    // Verify the wireframe has the correct topology
    assert_eq!(wireframe.primitive_topology(), PrimitiveTopology::LineList);

    // Should only process the complete triangle (3 edges)
    if let Some(Indices::U32(line_indices)) = wireframe.indices() {
        // Should have 6 indices (3 edges * 2 indices per edge)
        assert_eq!(line_indices.len(), 6);
        assert_eq!(line_indices.len() % 2, 0);

        // Verify all indices are within bounds
        for &idx in line_indices {
            assert!(idx < 4);
        }
    } else {
        panic!("Indices not found or wrong type");
    }
}
