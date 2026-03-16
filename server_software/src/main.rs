use std::net::{TcpListener, TcpStream};
//use std::io::Read;
//use std::io::Write;
use std::io::prelude::*;

mod index_mod;
mod url_mod;
mod route;

struct Affiliate
{
  address:String,
  url_path:String,
  connection:Option<TcpStream>,
}

impl Clone for Affiliate
{
  fn clone(&self) -> Affiliate
  {
    Affiliate {address: self.address.clone(), url_path: self.url_path.clone(), connection:None}
  }
}


fn handle_missing(mut stream:&TcpStream, html:Result<String,&str>)
{
  match html
  {                                               //todo! Missing shouldn't be responding with a
                                                  //200 OK
    Ok(_ok) => {let _= stream.write(format!("HTTP/1.1 200 OK\r\nContent-Type: text/html;charset=utf-8\r\nContent-Length: {}\r\n\r\n{}",_ok.len(), _ok,).as_bytes());},
    Err(_err) => panic!("The program should close"),
  };
}

fn handle_deep(mut stream:&TcpStream, message:String, missing_indexed:Result<String,&str>, debug:bool)
{
  let shortened = &url_mod::shorten(message)[1..];
  let collected:Vec<&str> = shortened.split(" HTTP/1.1").collect();
  let path = collected[0];
  let ownd = path.to_owned();
  if debug {print!("Going deep with: {}",ownd);};
  match std::fs::read_to_string(path)
  {
    Ok(_ok) => {let _= stream.write(format!("HTTP/1.1 200 OK\r\nContent-Type: text/html;charset=utf-8\r\nContent-Length: {}\r\n\r\n{}",_ok.len(), _ok,).as_bytes());print!("{}",_ok)},
    Err(_err) => 
    {
      match std::fs::read_to_string(ownd+"/index.html")
      {
        Ok(_ok) => {let _= stream.write(format!("HTTP/1.1 200 OK\r\nContent-Type: text/html;charset=utf-8\r\nContent-Length: {}\r\n\r\n{}",_ok.len(), _ok,).as_bytes());},
        Err(_er) => handle_missing(&stream, missing_indexed),
      };
    },
  };
}

// 0-Index 1-Err some 2-Err some 3-Missing
fn handle(mut stream:TcpStream, message:String, indexed_pages:Vec<Result<String, &str>>, aff_parts:Result<Vec<String>, &str>, affiliates:Vec<Affiliate>, _debug:bool)
{
  let tmp = message.clone();
  match url_mod::check_url(tmp)
  {
    url_mod::URLS::Index => match &indexed_pages[0]
    {
      Ok(_ok) => {let _= stream.write(format!("HTTP/1.1 200 OK\r\nContent-Type: text/html;charset=UTF-8\r\nContent-Length: {}\r\n\r\n{}",_ok.len(), _ok,).as_bytes());},
      Err(_err) => handle_missing(&stream, indexed_pages[3].clone()),
    },
    url_mod::URLS::Deep => handle_deep(&stream, message.clone(), indexed_pages[3].clone(), _debug),
    url_mod::URLS::Affiliates => todo!(),
    url_mod::URLS::Route => 
    {
      match route::route(&stream, message.clone(), affiliates, _debug)
      {
        Ok(_ok) => (),
        Err(_err) => handle_missing(&stream, indexed_pages[3].clone()),
      };
    },
  };
}

fn main() 
{
  let args:Vec<String> = std::env::args().collect();
  let listener = TcpListener::bind(&args[1]).expect("Failed at opening this port!\n Check if you have the correct priviliges and if you passed the correct address in arguments!");
  let debug:bool = if !(&args[2].is_empty()) {println!("Started in debug mode! Multithreading won't be used this session.");true} else {false};
  let indexed_pages:Vec<Result<String, &str>> = index_mod::get_indexed_pages();
  //we do not talk about this
  let aff_parts:Result<Vec<String>, &str> = index_mod::get_aff_parts();
  match aff_parts
  {
    Ok(_) => (),
    Err(_err) => println!("Failed at getting the affiliation parts! The affiliation feature won't be in use this session."),
  }

  let mut affiliates:Vec<Option<Affiliate>> = Vec::new();
  //todo! Make old non-wprking connections get removed form the vector
  //a lot of stuff actually
  for message in listener.incoming()
  {
    let mut message = match message
      {
        Ok(_ok) => _ok,
        Err(_err) => {println!("Got a faulty message! Skipping it");continue},
      };
    let mut u8_array:[u8; 2048] = [0 as u8; 2048];
    let _ = message.read(&mut u8_array);
    let _message = format!("{}",String::from_utf8_lossy(&u8_array));
    if debug {println!("{}",_message)}
    let tmp_ip = indexed_pages.clone();
    let tmp_ap = aff_parts.clone();
    if _message.starts_with("CONNECT")
    {
      let shortened = url_mod::shorten(_message.clone());
      let collected:Vec<&str> = shortened.split("\r\n").collect();
      let address:String = collected[0][..(collected[0].len()-9) as usize].to_owned();
      let mut url_path:String = String::new();
      let mut has_path:bool = false;
      for header in &collected[0..] //todo! move this upwards
      {
        if header.starts_with("Url")
        {
          let skip:usize = "Url-Path: ".len() as usize;
          url_path = header[skip..].to_owned();
          has_path = true;
        }
      };
      if !has_path
      {
        println!("Got a request with no path!");
        let _ = message.write("HTTP/1.1 400 Bad Request".as_bytes());
        std::thread::spawn(move || {let _=message.read(&mut [0 as u8;1024]);});
        continue
      };
      let _ = message.write("HTTP/1.1 200 OK".as_bytes());
      affiliates.push(Some(Affiliate {address: address, url_path:url_path, connection:Some(message)}));
      continue
    };
    let mut tmp_aff:Vec<Affiliate> = Vec::new();
    for aff in &affiliates
    {
      match aff
      {
        Some(_aff) => &tmp_aff.push(_aff.clone()),
        None => continue,
      };
    };
    if debug
    {
      handle(message, _message, tmp_ip , tmp_ap, tmp_aff, debug)
    }
    else
    {  
      std::thread::spawn(move || handle(message, _message, tmp_ip, tmp_ap, tmp_aff, debug));
    }
  };   
}
