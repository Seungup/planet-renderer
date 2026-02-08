fn get_eckert_iv(pt: RotatedPoint) -> vec3<f32> {
    // Eckert IV Projection
    // Pseudocylindrical Equal-Area
    // x = (2 / sqrt(pi*(4+pi))) * lambda * (1 + cos(theta))
    // y = 2 * sqrt(pi/(4+pi)) * sin(theta)
    // where theta + sin(theta)*cos(theta) + 2*sin(theta) = (2 + pi/2) * sin(phi)
    
    // Constants
    let sqrt_pi_4_pi = 0.422206109; // sqrt(PI / (4.0 + PI))
    let k = 3.570796327; // 2.0 + PI / 2.0
    
    // Solve for theta using Newton-Raphson
    // Equation: f(theta) = theta + sin(theta)*cos(theta) + 2*sin(theta) - k*sin(lat) = 0
    // Simplified: theta + 0.5*sin(2*theta) + 2*sin(theta) - C = 0
    
    let C = k * sin(pt.phi);
    let epsilon = 1e-6;
    let max_iter = 10;
    
    // Initial guess: theta ~ lat
    var theta = pt.phi;
    
    for (var i = 0; i < max_iter; i++) {
        let sin_theta = sin(theta);
        let cos_theta = cos(theta);
        let sin_2theta = sin(2.0 * theta);
        let cos_2theta = cos(2.0 * theta);
        
        let f = theta + 0.5 * sin_2theta + 2.0 * sin_theta - C;
        let df = 1.0 + cos_2theta + 2.0 * cos_theta;
        
        let delta = f / df;
        theta -= delta;
        
        if (abs(delta) < epsilon) {
            break;
        }
    }
    
    // Correct constants:
    let Cx = 0.422206109;
    let Cy = 1.3265004;
    
    let x = Cx * pt.lambda * (1.0 + cos(theta));
    let y = Cy * sin(theta);
    
    return vec3<f32>(x, y, 0.0);
}
