#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct TriangleVertex {
    pub position: [f32; 2],
    pub p2: [f32; 2],
    pub p3: [f32; 2],
}

pub fn generate_triangle_sphere_mesh(resolution: u32) -> Vec<TriangleVertex> {
    let mut vertices = Vec::new();

    let lat_steps = resolution;
    let lon_steps = resolution * 2;

    // Helper to get position at grid index
    let get_pos = |i: u32, j: u32| -> [f32; 2] {
        let lat_frac = i as f32 / lat_steps as f32;
        let lat_deg = 90.0 - 180.0 * lat_frac;
        let lon_frac = j as f32 / lon_steps as f32;
        let lon_deg = -180.0 + 360.0 * lon_frac;
        [lon_deg, lat_deg]
    };

    for i in 0..lat_steps {
        for j in 0..lon_steps {
            // Quad vertices
            // p0 -- p1
            // |      |
            // p2 -- p3
            let p0 = get_pos(i, j);
            let p1 = get_pos(i, j + 1);
            let p2 = get_pos(i + 1, j);
            let p3 = get_pos(i + 1, j + 1);

            // Triangle 1: p0, p3, p1 (CCW)
            vertices.push(TriangleVertex {
                position: p0,
                p2: p3,
                p3: p1,
            });
            vertices.push(TriangleVertex {
                position: p3,
                p2: p1,
                p3: p0,
            });
            vertices.push(TriangleVertex {
                position: p1,
                p2: p0,
                p3: p3,
            });

            // Triangle 2: p0, p2, p3 (CCW)
            vertices.push(TriangleVertex {
                position: p0,
                p2: p2,
                p3: p3,
            });
            vertices.push(TriangleVertex {
                position: p2,
                p2: p3,
                p3: p0,
            });
            vertices.push(TriangleVertex {
                position: p3,
                p2: p0,
                p3: p2,
            });
        }
    }

    vertices
}
