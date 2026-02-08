// Orthographic Projection
// Result: [x, y, z], where z > 1.0 means SHOULD BE CULLED

fn get_orthographic(pt: RotatedPoint) -> vec3<f32> {
    return pt.p;
}
