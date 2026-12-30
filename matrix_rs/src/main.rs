use matrix_rs::matrix::Matrix;

/// Just prints some examples. See `src/matrix.rs` for details
fn main() {
    let data = [[1, 2, 3], [1, 2, 3], [1, 2, 3]];
    let m: Matrix<3, 3> = Matrix::new(data);
    println!("Original:\n{}", &m);

    // example functionality
    println!("Transposed:\n{}", &m.transpose());
    println!("Tri:\n{}", &m.tri().unwrap());
    println!("Diag:\n{}", &m.diag().unwrap());
}
