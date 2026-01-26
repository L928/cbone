
fn main() {
    let root_file_path = std::env::args().nth(1).expect("no root CMakeFile given");
    //let path = std::env::args().nth(2).expect("no path given");

    println!("root_file_path: {:?}", root_file_path)
}
