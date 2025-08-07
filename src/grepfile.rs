use std::{fs::File, io::{BufRead, BufReader}};
 pub struct UserParam{
    pub content:String,
    pub file_name:String
}
impl UserParam {

    pub fn read_cli_arg(argval:&[String])->UserParam{
        let text_content = argval[1].clone();
        let file_name = argval[2].clone();
        UserParam{content:text_content,file_name: file_name}
    }
    pub fn file_read_data(argval:&[String]){
        let file_name: Option<&String> = argval.get(0);
        let file_open = match file_name{
            Some(f)=>f,
            None=>return,
        };

        let file_data = File::open(file_open);

        let file_check = match file_data{
            Ok(f)=>f,
            Err(e)=>{
                eprintln!("File not found exiting code gracefully {}",e);
                return
            }
        };
        let read_file= BufReader::new(file_check);

        for content in read_file.lines(){
            let handle =  match content{
                Ok(f)=>f,
                Err(e)=>{
                    eprintln!("Error while reading the file{}",e);
                    return
                }
            };
            println!("{}",handle)
        }
        
        //file_name
        
    }

    
}