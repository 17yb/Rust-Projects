use std::io;
use factorial::Factorial;

fn main() {
    println!("Enter 1 for Arithmatic:");
    println!("Enter 2 for Trig:");
    println!("Enter 3 for Quadratic Solver");
    println!("Enter 4 for Stastistics");
    println!("Enter 5 for Polar Coördinates");

    let mut ans = String::new();
    io::stdin().read_line(&mut ans).expect("failed to read line!");
    let ans = ans.trim();
    if ans == "1" {
        arithmatic();
    } else if ans == "2" {
        println!("Enter 1 for sin(x):");
        println!("Enter 2 for cos(x):");
        println!("Enter 3 for tan(x):");
        println!("Enter 4 for arcsin(x)");
        let mut trig_input = String::new();
        io::stdin().read_line(&mut trig_input).expect("failed to read line!");
        let trig_input = trig_input.trim();
        if trig_input == "1" {
            sin();
        } else if trig_input == "2" {
            cos();
        } else if trig_input == "3" {
            tan();
        } else if trig_input == "4" {
            arcsin();
        } else {
            println!("Please Enter a valid number!");
        }
    } else if ans == "3" {
        quadratic_solver();
    } else if ans == "4" {
        phi();
    } else if ans == "5" {
        polar_conversion();
    } else {
        println!("Please Enter a valid number");
    }
}

fn arithmatic() {
    let mut input1 = String::new();
    println!("Input First Number:");
    io::stdin().read_line(&mut input1).expect("failed to read line!");
    let input1: f64 = input1.trim().parse().expect("not a number!");

    let mut input2 = String::new();
    println!("Input Second Number:");
    io::stdin().read_line(&mut input2).expect("failed to read line!");
    let input2: f64 = input2.trim().parse().expect("not a number!");

    println!("Input Arithmatic Function");
    let mut function = String::new();
    io::stdin().read_line(&mut function).expect("failed to read line!");

    if function.trim() == "*" {
        println!("Product: {}", input1 * input2);
    } else if function.trim() == "+" {
        println!("Sum: {}", input1 + input2);
    } else if function.trim() == "-" {
        println!("Subtraction: {}", input1 - input2);
    } else if function.trim() == "/" {
        let divided = ((input1 / input2) * 1000.0 as f64).round() / 1000.0;
        println!("Dividend: {}", divided);
    } else {
        println!("Please enter a valid funcition!");
    }
}

fn sin() {
    //user input for angle
    let mut angle = String::new();
    println!("Input angle in radians: (0≤x≤2π)");
    io::stdin().read_line(&mut angle).expect("failed to read line!");
    let mut angle: f32 = angle.trim().parse().expect("not a number!");
    let mut output: f64 = 0.0;
    let mut sign: i8 = 1;
    let mut exp: f32 = 1.0;

    //check if angle > pi.
    if angle >= 3.141592653589 {
        angle = (angle - 3.14141592653589) * -1.0;
        
    }

    //maclaurin series implementation
    for _i in 0..6 {
        if sign == 1 {
            output = output + f64::from((angle.powf(exp)) / (((exp) as u32).factorial() as f32));
        } else {
            output = output - f64::from((angle.powf(exp)) / (((exp) as u32).factorial() as f32)); 
        }
        sign = sign * -1;
        exp = exp + 2.0;
    }
    println!("sin({}) = {}", angle, (output * 1000.0 as f64).round() / 1000.0)
}

fn cos() {
    //user input for angle
    let mut angle = String::new();
    println!("Input angle in radians: (0≤x≤2π)");
    io::stdin().read_line(&mut angle).expect("failed to read line!");
    let mut angle: f32 = angle.trim().parse().expect("not a number!");
    let mut output: f64 = 0.0;
    let mut sign: i8 = 1;
    let mut exp: f32 = 0.0;

    //check if angle > pi
    if angle >= 3.141592653589 {
        angle = angle - 6.2831853178;
    }

    //maclaurin series implementation
    for _i in 0..6 {
        if sign == 1 {
            output = output + f64::from((angle.powf(exp)) / (((exp) as u32).factorial() as f32));
        } else {
            output = output - f64::from((angle.powf(exp)) / (((exp) as u32).factorial() as f32)); 
        }
        sign = sign * -1;
        exp = exp + 2.0;
    }
    println!("cos({}) = {}", angle, (output * 1000.0 as f64).round() / 1000.0)
}

fn tan() {
    let mut angle = String::new();
    println!("Input angle in radians: (0≤x≤2π)");
    io::stdin().read_line(&mut angle).expect("failed to read line!");
    let angle: f32 = angle.trim().parse().expect("not a number!");

    //find cos(x), the denominator
    let mut cos: f64 = 0.0;
    let mut sign: i8 = 1;
    let mut exp: f32 = 0.0;
    let mut cos_angle: f32 = 0.0;
    let mut sin_angle: f32 = 0.0;
    //check if angle > pi
    if angle >= 3.141592653589 {
        cos_angle = angle - 6.2831853178;
        sin_angle = (angle - 3.14141592653589) * -1.0;
    } else {
        cos_angle = angle;
        sin_angle = angle;
    }
    //maclaurin series implementation
    for _i in 0..6 {
        if sign == 1 {
            cos = cos + f64::from((cos_angle.powf(exp)) / (((exp) as u32).factorial() as f32));
        } else {
            cos = cos - f64::from((cos_angle.powf(exp)) / (((exp) as u32).factorial() as f32)); 
        }
        sign = sign * -1;
        exp = exp + 2.0;
    }
    let mut sin: f64 = 0.0;
    let mut sign: i8 = 1;
    let mut exp: f32 = 1.0;

    //maclaurin series implementation
    for _i in 0..6 {
        if sign == 1 {
            sin = sin + f64::from((sin_angle.powf(exp)) / (((exp) as u32).factorial() as f32));
        } else {
            sin = sin - f64::from((sin_angle.powf(exp)) / (((exp) as u32).factorial() as f32)); 
        }
        sign = sign * -1;
        exp = exp + 2.0;
    }
    println!("tan({}) = {}", angle, ((sin/cos) * 1000.0 as f64).round() / 1000.0)
}

fn quadratic_solver() {
    let mut a = String::new();
    let mut b = String::new();
    let mut c = String::new();

    println!("Input value for ax^2:");
    io::stdin().read_line(&mut a).expect("failed to read line!");
    let a: f32 = a.trim().parse().expect("not a number!");

    println!("Input value for bx^1:");
    io::stdin().read_line(&mut b).expect("failed to read line!");
    let b: f32 = b.trim().parse().expect("not a number!");

    println!("Input value for cx^0:");
    io::stdin().read_line(&mut c).expect("failed to read line!");
    let c: f32 = c.trim().parse().expect("not a number!");

    //discrimanent check
    if (b*b) - 4.0 * a * c < 0.0 {
        println!("x = {} + {}i/{}", (b * -1.0)/(2.0 * a), (((b * b) - (4.0 * a * c)) * -1.0).sqrt(), 2.0 * a);
        println!("x = {} - {}i/{}", (b * -1.0)/(2.0 * a), (((b * b) - (4.0 * a * c)) * -1.0).sqrt(), 2.0 * a);
    } else {
        println!("x = {}", ((b*-1.0) + ((b*b) - (4.0 * a * c)).sqrt())/ (2.0 * a));
        println!("x = {}", ((b*-1.0) - ((b*b) - (4.0 * a * c)).sqrt())/ (2.0 * a));
    }
}

fn phi() {
    println!("Enter z value:");
    let mut z = String::new();
    io::stdin().read_line(&mut z).expect("failed to read line!");
    let z: f64 = z.trim().parse().expect("not a number!");
    let e = std::f64::consts::E;
    let pi = std::f64::consts::PI;
    let left_fraction: f64 = 1.0/((2.0*pi).sqrt());

    let phi_z = left_fraction * (e.powf(((z*z)/2.0) * -1.0));

    println!("e = {}", e);
    println!("phi({}) = {}",z, phi_z );

}

fn polar_conversion() {
    println!("Convert Cartesian Coördinates to polar form: (r(cosT + isinT))");
    println!("Input Cartesian Coördinates:");
    let mut x = String::new();
    let mut y = String::new();

    println!("Enter x value (Re(z)):");
    io::stdin().read_line(&mut x).expect("failed to read!");

    println!("Enter y value (Im(z))");
    io::stdin().read_line(&mut y).expect("faield to read");

    let x: f32 = x.trim().parse().expect("not a number!");
    let y: f32 = y.trim().parse().expect("not a number!");
    let x2: f32 = x*x;
    let y2: f32 = y*y;

    let r = (x2 + y2).sqrt();
    let cos_theta = x / r;
    let sin_theta = y /r;
    println!("({}, {}) = {}({} + i{})", x, y, r, cos_theta, sin_theta);
}

fn arcsin() {
    let mut sin = String::new();
    println!("Input value for sin(x):");
    io::stdin().read_line(&mut sin).expect("failed to read line!");
    let x: f64 = sin.trim().parse().expect("not a number!");
    let mut output: f64 = 0.0;
    let mut n: u32 = 0;

    for i in 0..4 {
        let top_left = (2*n).factorial() as f64;
        let bottom_left = ((2_u32.pow(2*n))*((n.factorial()).pow(2))) as f64;
        let top_right = x.powf((2*n + 1) as f64);
        let bottom_right = (2*n + 1) as f64;

        output = output + ((top_left / bottom_left) * (top_right / bottom_right));
        n = n + 2;
    }
    println!("arcsin(x) = {}", output);
}
