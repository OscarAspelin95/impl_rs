mod matrix;

use matrix::Matrix;

fn main() {
    let m_default: Matrix<2, 2> = Matrix::default();

    let data = [[1, 2, 3], [1, 2, 3]];
    let m: Matrix<2, 3> = Matrix::new(data);
}
