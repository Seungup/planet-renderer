// Sinusoidal Projection
// Equal-area pseudocylindrical
// x = (lambda - lambda0) * cos(phi)
// y = phi

fn get_sinusoidal(pt: RotatedPoint) -> vec3<f32> {
    let x = pt.lambda * cos(pt.phi);
    let y = pt.phi;

    return vec3<f32>(x, y, 0.0);
}
