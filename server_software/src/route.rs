use std::net::{TcpStream, Shutdown};
use std::io::prelude::*;

use crate::ConnectionType;

pub fn route(mut stream:&TcpStream, message:&[u8], conn_type:ConnectionType, _debug:bool) -> Result<bool, bool>
{
  //if _debug {println!("Routing to {}",address.clone())}; 
  match conn_type
  {
    ConnectionType::Address(address) => 
    {
      let mut connection:TcpStream = match TcpStream::connect(address.as_str())
      {
      Ok(_ok) => _ok,
      Err(_err) => {if _debug {println!("Failed at connecting to {} with during routing!",address.clone())}; return Err(false)},
      };
      let mut data = [0 as u8;4096];
      let _ = connection.write(message);
      let _ = connection.read(&mut data);
      if _debug {println!("{}",String::from_utf8_lossy(&data))};
      let _ = connection.shutdown(Shutdown::Both);
      let _ = stream.write(&data);
      let _ = stream.flush();
      let _ = stream.shutdown(Shutdown::Both);
      if _debug {println!("Finished routing")};
      return Ok(false)
    },
    ConnectionType::Socket(socket) => todo!(),
    _ => unreachable!(),
  };
 }


pub fn handle_affiliates(mut stream:&TcpStream, affiliates:Vec<String>, aff_parts:Vec<String>)
{
  let mut full:String = aff_parts[0].clone();
  
  full+="NOT YET IMPLEMENTED<br>";
  full+=aff_parts[1].as_str();
  full+="NOT YET IMPLEMENTED<br>";
  full+=aff_parts[2].as_str();
  for affiliate in affiliates
  {
    full+=format!("<a href=\"{}\">{}</a>",affiliate, affiliate).as_str();
  };
  full+=aff_parts[3].as_str();
  let _= stream.write(format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nContent-Type: text/html\r\n\r\n{}",full.len(),full).as_bytes());
  let _= stream.flush();
}
