// Miller Cylindrical Projection
// Modified Mercator with less polar distortion

fn get_miller(pt: RotatedPoint) -> vec3<f32> {
    // Miller Formula
    // y = 1.25 * ln(tan(pi/4 + 0.4 * phi))
    let miller_y = 1.25 * log(tan(PI / 4.0 + 0.4 * pt.phi));
    
    // Return straight coordinates without perspective skew
    return vec3<f32>(pt.lambda, miller_y, 0.0);
}
