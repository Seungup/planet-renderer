// Mollweide Projection
// Equal-area pseudocylindrical
// Requires solving 2*theta + sin(2*theta) = pi * sin(lat) using Newton-Raphson

fn get_mollweide(pt: RotatedPoint) -> vec3<f32> {
    // 2*theta + sin(2*theta) = pi * sin(lat)
    let pi_sin_lat = PI * sin(pt.phi);
    
    // Initial guess
    var theta = pt.phi;
    
    // Newton-Raphson iteration (usually converges in 2-3 steps)
    // Handle pole singularity analytically
    if (abs(pt.phi) > 1.57) { // > 89.95 degrees
        theta = pt.phi / abs(pt.phi) * 1.570796; // +/- PI/2
    } else {
        for (var i = 0; i < 5; i++) {
            let f = 2.0 * theta + sin(2.0 * theta) - pi_sin_lat;
            let f_prime = 2.0 + 2.0 * cos(2.0 * theta);
            
            // Avoid division by zero
            if (abs(f_prime) < 1e-6) {
                break;
            }
            
            let delta = f / f_prime;
            theta = theta - delta;
            
            if (abs(delta) < 1e-6) {
                break;
            }
        }
    }
    
    let sqrt2: f32 = 1.41421356;
    
    let x = (2.0 * sqrt2 / PI) * pt.lambda * cos(theta);
    let y = sqrt2 * sin(theta);

    return vec3<f32>(x, y, 0.0);
}
