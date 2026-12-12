fn main() {
    let password = std::env::args().nth(1).expect("password");
    println!("{}", auth_core::hash_password(&password).unwrap());
}
