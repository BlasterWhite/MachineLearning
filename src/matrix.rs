use std::usize;
use std::fmt;

pub struct Matrix {
    data: Vec<f64>, // Plus opti d'avoir en 1D
    cols: usize,
    rows: usize,
}

impl Matrix {
    pub fn new(rows: usize, cols: usize) -> Matrix {
        Matrix {
            rows,
            cols,
            data: vec![0.0; rows * cols]
        }
    }

    pub fn add_column(&mut self) -> &mut Matrix {
        self.cols += 1;
        return self;
    }

    pub fn add_row(&mut self) -> &mut Matrix {
        self.rows += 1;
        return self;
    }

    fn get_index(&self, row: usize, col: usize) -> Result<usize, String>{
        if self.rows < row {
            return Err(String::from("Not enought rows"));
        } else if self.cols < col {
            return Err(String::from("Not enought columns"));
        }
        Ok(row*self.cols+col)        
    }

    pub fn get(&self, row: usize, col: usize) -> Result<f64, String> {
        Ok(self.data[self.get_index(row, col)?])
    }

    pub fn set(&mut self, row: usize, col: usize, value: f64) -> Result<&mut Self, String> {
        let idx = self.get_index(row, col)?;
        self.data[idx] = value;
        Ok(self)
    }

    pub fn size(&self) -> usize {
        return self.rows * self.cols;
    }

    pub fn fill(&mut self, value: f64) -> &mut Matrix {
        self.data = vec![value; self.size()];
        return self;
    }

    pub fn zeros(&mut self) -> &mut Matrix {
        return self.fill(0.0);
    }

    pub fn ones(&mut self) -> &mut Matrix {
        return self.fill(1.0);
    }

    // identity()

    // transpose()

    // matmul()

    // add()

    // reshape()

    // normalize

}

impl fmt::Display for Matrix {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for x in 0..self.rows {
            for y in 0..self.cols {
                if y > 0 {
                    write!(f, " ")?;
                }
                fmt::Display::fmt(&self.get(x, y).unwrap(), f)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}