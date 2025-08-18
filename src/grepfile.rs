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
    pub fn file_read_data(argval:&[String],content_entry:&str)->Vec<String>{
        let file_name: Option<&String> = argval.get(0);
        let file_open = match file_name{
            Some(f)=>f,
            None=>return vec![],
        };
        let mut result_push=Vec::new();
        let file_data = File::open(file_open);

        let file_check = match file_data{
            Ok(f)=>f,
            Err(e)=>{
                eprintln!("File not found exiting code gracefully {}",e);
                return vec![]
            }
        };
        let read_file= BufReader::new(file_check);

        for content in read_file.lines(){
            let handle =  match content{
                Ok(f)=>f,
                Err(e)=>{
                    eprintln!("Error while reading the file{}",e);
                    return vec![]
                }
            };
            if handle.contains(content_entry){
                result_push.push(handle);
            }
        }
        
        result_push
        //file_name
        
    }

    
}
/* 
pub fn searchval(query:&'static str ,content:&'static str)->Vec<&'static str>{
    let mut resultVal = Vec::new();
    for lineval in content.lines(){
        if lineval.contains(query){
            resultVal.push(lineval);
        }
    }
    println!("{:?}************************************************************************",resultVal);
    resultVal
}
#[cfg(test)]

mod tests{
    use super::*;
    #[test]
    fn check_search(){
        let word="hello";
        let document ="This is the new world hello ho are you and santahellobanta";
        assert_eq!(vec!["Seach,tombhelloworld,test,hello"],searchval(word,document))
    }
}
    */