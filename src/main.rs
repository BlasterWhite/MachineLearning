use std::{env, println};

use MachineLearning::Matrix;

fn main() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();
    println!("{:?}", args);

    let mut matrix: Matrix = Matrix::new(4, 4);
    println!("{}", matrix.get(0, 0)?);
    println!("{}", matrix.get(0, 1)?);
    println!("{}", matrix.get(0, 2)?);
    println!("{}", matrix.get(2, 2)?);
    println!("{}", matrix.get(3, 3)?);

    matrix.set(0, 0, 5.0)?;
    matrix.set(0, 3, 7.0)?;

    println!("{}", matrix.to_string());
    
    matrix.fill(8.0);
    
    println!("{}", matrix.to_string());
    
    matrix.fill(0.0);
    
    println!("{}", matrix.to_string());
    Ok(())
}
