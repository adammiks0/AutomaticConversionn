use std::fs::{dir,OpenOptions};
use std::io::{stdin,stdout,Write};
struct Folder{
    dir:String,
    data_first:String,
    data_end:String,
    //exluced videos that u dont rly want to selcet 
    exluced:Some(Vec<String>),
    //mov mp4 etc
    //also we would chceck for audio 
    ends_with:Some(Vec<String>),
    //we need to know what u want to do or we could acc do that if none then just ffmpeg it or
    //someshit but we will take it  later
    SendingTo:Vec<Options_apps>, 
}
//apps that i want to use 
//we could do that we render things in ffmpeg -> gyroflow -> server(while deleting on our own) ->
//davinci and importing it 
enum Options_apps{ 
    Gyroflow
    Server
    DavinciResolve
}
#[tokio::main]
async fn main() {
    // get the videos  as probly Vec or Hashmap (Vec) 
    let mut videos:Vec<String>  = Vec::new();
    // grab all the videos with probly 
    // date,whats after . and maybe folder
    let mut UsrInput=String::new();
    println!("Please select your type (1,2) ");
    println!("1: Folder (selecting all files in folder that contain (mp4,mov,...) files format)");
    println!("2: Selective (u will specify what range of (data,folder_dir,type...) u want to select)");
    // maybe option of folder or selected ?
    let _ = stdout().flush();
    stdin().read_line(&mut UsrInput).expect("Did not write correct type");
    if let Some('\n')=UsrInput.chars().next_back() {
        UsrInput.pop()
    }
    if let Some('\r')=UsrInput.chars().next_back() {
        UsrInput.pop()
    }
    match UsrInput {
        "1".to_string=>{
        //function for folder
        let meta = FoldDir();
        }
        "2".to_string=>{
        //now we ask about folder dir etc
        let meta = FoldDir();
        }
    };
}
// making dir function for folders
fn FoldDir() -> fs::metadata{
    let mut Dir=String::new();
    println!("Please type in dir u want to select ");
    let _ = stdout().flush();
    stdin().read_line(&mut UsrInput).expect("Did not write correct type");
    if let Some('\n')=UsrInput.chars().next_back() {
        UsrInput.pop()
    }
    if let Some('\r')=UsrInput.chars().next_back() {
        UsrInput.pop()
    }
    let folder = Dir::Open(Dir)?;
    let metadata = dir.self_metadata()?;
    if metadata.is_empty() {
        println!("This dir is empty pls select normal dir bro");
        // huja wiem co tu dac bez autokomplicji
        return Error;
    }; 
    return metadata; 
}
// sending function 
// making it copi then delete it (while sending to server) 
// deleting and sending so we dont need acc content tbh 
async fn DeleteSend(filename:String,Server){
        //api jakies do wysylania ogl wiec np 
    let send = fs::File::open(filename).unwrap();
    let url  = format!("{}/upload/davinci",Server);
    let client = Client::new();
    let response = client 
        .post(&url)
	.header(reqwest::header::CONTENT_TYPE, "application/json")
	.header("developerKey", developerkey)
	.header("token", token)
	.body(file)
	.send()
	.await?;
    //yea
    let text = response.text().unwrap(); // or whatever format you need
    //we will make it async and all shit i just dont have time rn 
    //removing file rn 
    fs::remove_file("a.txt")?;
    Ok(())
}
// cool cli that will do options
// chcecking (dubles,compatibility,etc)
// i dont have time for this i been coding for 40min
