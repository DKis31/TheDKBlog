use std::net::{TcpStream, Shutdown};
use std::io::prelude::*;

use crate::Affiliate;
use crate::url_mod;

pub fn route(mut stream:&TcpStream, message:String, affiliates:Vec<Affiliate>, _debug:bool) -> Result<bool, bool>
{
  if affiliates.len() == 0 {return Err(false);};
  let tmp = message.clone();
  let collected:Vec<&str> = tmp.split("\r\n").collect();
  let shortened = url_mod::shorten(collected[0].to_owned());
  let shortened = &shortened[..(shortened.len()-" HTTP/1.1".len()) as usize];
  let mut data:[u8;8192] = [0;8192];
  if _debug {println!("Routing {}",shortened)};
  for aff in affiliates
  {
    if shortened.starts_with(aff.url_path.as_str().trim_matches('\0'))
    {
      let mut connection:TcpStream = match TcpStream::connect(aff.address.as_str())
      {
        Ok(_ok) => _ok,
        Err(_err) => {if _debug {println!("Failed at connecting to {} with {} path during routing!",aff.address.clone(),aff.url_path.clone())}; return Err(false)},
      };
      let _ = connection.write(message.as_bytes());
      let _ = connection.read(&mut data);
      if _debug {println!("{}",String::from_utf8_lossy(&data))};
      let _ = connection.shutdown(Shutdown::Both);
      let _ = stream.write(&data);
      let _ = stream.flush();
      let _ = stream.shutdown(Shutdown::Both);
      if _debug {println!("Finished routing")};
      break;
     };
    if _debug {println!("Out of for loop")};
  };
  Ok(false)
}
