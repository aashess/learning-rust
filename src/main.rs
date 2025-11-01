// -------- ownership to cloning------
// fn main() {
//     let name =String::from ("harkirat");
//     println!("{}", name);

//     call_name();

// }

// fn call_name() {
//     let name = String::from("Aashish ");
//     // name.push_str("Jha");
    // let name2 = name.clone();    -----cloning-------
//     println!("{}", name);
//     println!("{}", name2);
    
// }

use std::usize;


fn main() {
    let s1 = String::from("Aashish");
    println!("Name: {}", s1);
    let (len, s1) = get_len(s1);
    println!("{}", len);
    println!("Name2: {}", s1);
    let s2 = s1.clone();
}

fn get_len(s2: String) -> (usize, String) {
    println!("s: {}",s2);
    return (s2.len(), s2);
}