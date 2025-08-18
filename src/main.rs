mod grepfile;

use std::env;
use crate::grepfile::UserParam;
fn main() {
    let arg_val:Vec<String>= env::args().collect();
    let mut result_vector:Vec<String> = Vec::new();
    if arg_val.len()<=2{
        println!("No of argument are less :Usage <testContent> <fileName>");
        return;
    }
    let config = UserParam::read_cli_arg(&arg_val);
    let contentval =config.content.as_str();
    result_vector= UserParam::file_read_data(&[config.file_name],contentval);
    println!("{:?}",result_vector);
    
}
