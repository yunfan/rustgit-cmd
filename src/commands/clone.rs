pub fn execute(url: &String, path: &Option<String>) {
    let target = path.as_deref().unwrap_or("default_dir");
    println!("Cloning {} into {}", url, target);
}
