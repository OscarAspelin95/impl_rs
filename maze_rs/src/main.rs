use maze_rs::generate::GenerateMethod;
use maze_rs::maze::Maze;

fn main() {
    let mut maze: Maze<6, 6> = Maze::empty();
    maze.generate(GenerateMethod::Spiral);

    println!("{}", maze);
}
