fn main(){if let Ok(path)=std::env::var("EMBER_LIBS"){println!("cargo:rustc-link-search=native={path}");}}
 
