use std::fs;

pub fn read_dir() {
    let paths = fs::read_dir("./")
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_file());

    for entry in paths {
        println!("{}", entry.path().display());
    }
}
