mod grepfile;

use std::env;
use crate::grepfile::UserParam;
fn main() {
    let arg_val:Vec<String>= env::args().collect();
    println!("*****************************************************argument len is {}",arg_val.len());
    if arg_val.len()<=2{
        println!("No of argument are less :Usage <testContent> <fileName>");
        return
    }
    let config = UserParam::read_cli_arg(&arg_val);
   UserParam::file_read_data(&[config.file_name]);
    //grepfile::UserParam::read_file()
    /*let file_open =File::open(file_name);
    let file_content = match file_open{
        Ok(file)=>file,
        Err(_)=>{
            println!("File error");
            return;
        }
    };
    //let mut file_data = String::new();
    //filecontent.read_to_string(&mut file_data).expect("Error whil erading the file");
    let file_data = File::open(file_name);
    let err_check = match file_data{
        Ok(f)=>f,
        Err(_)=>return,
    };
    let reader_file = BufReader::new(err_check);

    for content in reader_file.lines(){
        let pp = content.expect("Invalid data");
        println!("********{}",pp);
    }
    let env = std::env::var("HELLO");
    match env{
        Ok(_)=>println!("Voilaaaa"),
        Err(_)=>eprintln!("Invalid value ")
    }
    //println!("File content {}",file_data)*/
}
