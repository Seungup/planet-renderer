fn get_kavrayskiy_vii(pt: RotatedPoint) -> vec3<f32> {
    // Kavrayskiy VII Projection
    // x = 1.5 * lambda * sqrt(1/3 - (phi/pi)^2)
    // y = phi
    
    let pi = 3.14159265;
    let phi_pi = pt.phi / pi;
    let factor = sqrt(max(0.0, 1.0/3.0 - phi_pi * phi_pi));
    
    let x = 1.5 * pt.lambda * factor;
    let y = pt.phi;
    
    return vec3<f32>(x, y, 0.0);
}
