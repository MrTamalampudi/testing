use proc_macro2::TokenStream;
use quote::quote;
use std::collections::HashMap;
use std::fs::File;
use std::io::Write;

fn main() {
    let mut a = HashMap::new();
    a.insert(1, "he");
    a.insert(2, "v");
    let generated_code: TokenStream = quote! {
        fn main() {
            println!("Hello from generated file!");
        }
    };
    let code_string = generated_code.to_string();
    let mut file = File::create("generated_file.rs").expect("Could not create file");
    file.write_all(code_string.as_bytes())
        .expect("Could not write to file");
}
