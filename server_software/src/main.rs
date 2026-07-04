use std::net::{TcpListener, TcpStream};
//use std::io::Read;
//use std::io::Write;
use std::io::prelude::*;

mod index_mod;
mod url_mod;
mod route;

enum ConnectionType
{
  Address(String),
  Sockets(Vec<TcpStream>),
  Socket(TcpStream),
}

struct Affiliate
{
  url_path:String,
  conn_type: ConnectionType,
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
    Ok(_ok) => {let _= stream.write(format!("HTTP/1.1 200 OK\r\nContent-Type: text/html;charset=utf-8\r\nContent-Length: {}\r\n\r\n{}",_ok.len(), _ok,).as_bytes());},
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

fn handle_storage(mut stream:&TcpStream, message:String, debug:bool)
{
  let shortened = &url_mod::shorten(message)[1..];
  let collected:Vec<&str> = shortened.split(" HTTP/1.1").collect();
  let path = collected[0];
  let ownd = path.to_owned();
  if debug {print!("Acessing storage with: {}",ownd);};
  match std::fs::read(path)
  {
    Ok(mut _ok) => 
    {
      let mut HEAD = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n",_ok.len()).as_bytes().to_vec();
      HEAD.append(&mut _ok);
      let _= stream.write(&*HEAD);
    },
    Err(_err) => 
    {
      let _= stream.write("HTTP/1.1 404 Not Found\r\n\r\n".as_bytes());
    },
  };
}


// 0-Index 1-Err some 2-Err some 3-Missing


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

  let mut affiliates:Vec<Affiliate> = Vec::new();
  //todo! Make old non-working connections get removed form the vector
  //a lot of stuff actually
  for request in listener.incoming()
  {
    let mut request = match request
      {
        Ok(_ok) => _ok,
        Err(_err) => {println!("Got a faulty message! Skipping it");continue},
      };
    let mut u8_array:[u8; 2048] = [0 as u8; 2048];
    let _ = request.read(&mut u8_array);
    let message = format!("{}",String::from_utf8_lossy(&u8_array));
    if debug {println!("{}",message)}
    let tmp_ap = aff_parts.clone();
    if message.starts_with("CONNECT")
    {
      if debug {println!("Connection attempt!")};
      let shortened = url_mod::shorten(message.clone());
      let collected:Vec<&str> = shortened.split("\r\n").collect();
      let address:String = collected[0][..(collected[0].len()-9) as usize].to_owned();
      if debug {println!("Attempted connection with {}!",address)};
      let mut url_path:String = String::new();
      let mut has_path:bool = false;
      for header in &collected[0..] //todo! move this upwards
      {
        if header.starts_with("Url-Path")
        {
          let skip:usize = "Url-Path: ".len() as usize;
          url_path = header[skip..].to_owned();
          has_path = true;
        }
      };
      if !has_path //something something, Johan Seong why you trying not to laugh bruh?
      {
        println!("Got a request with no path!");//todo! add the debug check 
        let _ = request.write("HTTP/1.1 400 Bad Request".as_bytes());
        std::thread::spawn(move || {let _=request.read(&mut [0 as u8;1024]);});//the fuck is this
        continue                                                               //here for?
      }; //check if fammiliar url_path exists in affiliates vector
      for aff in &affiliates
      {
        if url_path.starts_with(aff.url_path.as_str())
        {
          if address.starts_with("s")
          {
            let _ = request.write("HTTP/1.1 200 OK".as_bytes());
            match aff.conn_type
            {
              ConnectionType::Sockets(_s) => _s.push(request),
              _ => continue,
            };
           
            continue
          };
          let _ = request.write("HTTP/1.1 400 Bad Request".as_bytes());
          continue 
        } 
      };
      let _ = request.write("HTTP/1.1 200 OK".as_bytes());
      if address.starts_with("s")
      {
        affiliates.push(Affiliate {url_path:url_path, conn_type:ConnectionType::Sockets(Vec::new())});
      }
      else
      {
         affiliates.push(Affiliate {url_path:url_path, conn_type:ConnectionType::Address(address)});
      }
      continue
    };
    if message.starts_with("DELETE")
    {
      if debug {println!("Deletion attempt!")};
      let shortened = url_mod::shorten(message.clone()); //why yes this is just the CONNECT code
      let collected:Vec<&str> = shortened.split("\r\n").collect();  //copy pasted
      let url:String = collected[0][..(collected[0].len()-9) as usize].to_owned();
      if debug {println!("Attempted deletion with {}!",url)};
      
      let is_in:bool = false;
      let mut i = 0;
      let aff_length = affiliates.len();
      while i<aff_length
      {
        if affiliates[i].url_path == url
        {
          affiliates.remove(i);
          if debug
          {
            println!("Found url {}, attempted removal. Amount of affiliates left {}", url,aff_length-1);
            let _ = request.write("HTTP/1.1 200 OK".as_bytes());
          }
          else
          {
              std::thread::spawn(move ||  {let _ = request.write("HTTP/1.1 200 OK".as_bytes());});
          }
          break
        }
      };
      continue
    }
    //Where the website handling starts //what does "website handling" mean??
    let tmp = message.clone();
    let missing_tmp3 = indexed_pages[3].clone();
    match url_mod::check_url(tmp)
    {
      url_mod::URLS::Index => 
      {
        let tmp0 = indexed_pages[0].clone();
        if debug
        {
          match tmp0 
          {
            Ok(_ok) => {let _= request.write(format!("HTTP/1.1 200 OK\r\nContent-Type: text/html;charset=UTF-8\r\nContent-Length: {}\r\n\r\n{}",_ok.len(), _ok,).as_bytes());},
            Err(_err) => handle_missing(&request, missing_tmp3.clone()),
          };
        }
        else
        {
                    
          std::thread::spawn(move || 
          {
            match tmp0
            {
              Ok(_ok) => {let _= request.write(format!("HTTP/1.1 200 OK\r\nContent-Type: text/html;charset=UTF-8\r\nContent-Length: {}\r\n\r\n{}",_ok.len(), _ok,).as_bytes());},
              Err(_err) => handle_missing(&request, missing_tmp3),
            };
          });
        };
      },
      url_mod::URLS::Deep => 
      {
        if debug
        {
          handle_deep(&request, message.clone(), missing_tmp3.clone(), debug)
        }
        else
        {
          std::thread::spawn(move || handle_deep(&request, message.clone(), missing_tmp3, debug));
        }//handle_deep(&stream, message.clone(), indexed_pages[3].clone(), _debug),
      },
      url_mod::URLS::Affiliates => 
      {
        match tmp_ap
        {
          Ok(parts) =>
          {
            let mut affs:Vec<String> = Vec::new();
            for aff in &affiliates
            {
              affs.push(aff.url_path.clone());
            }
            if debug
            {
              println!("Going to affiliates with these: {:?}",&affs);
              route::handle_affiliates(&request, affs,parts)
            }
            else
            {
              std::thread::spawn(move ||  route::handle_affiliates(&request, affs, parts));
            }
          },
          Err(_err) =>
          {
            if debug
            {
              handle_missing(&request, missing_tmp3);
            }
            else
            {
              std::thread::spawn(move || handle_missing(&request, missing_tmp3));
            }
          }
        };
      },
      url_mod::URLS::Route =>
      {
        let shortened = url_mod::shorten(message.clone());
        let collected:Vec<&str> = shortened.split("\r\n").collect();
        let url:String = collected[0][..(collected[0].len()-9) as usize].to_owned();
        if debug {println!("Routing with {}",url)};
        let mut exists:bool = false;
        let mut connection_type:ConnectionType; //connection type will be either the address string
                                                //or socket scoket
        //in this for loop you need to single out the connectiontype and pass it to the route func.
        for aff in &affiliates
        {
          if debug {println!("{}",aff.url_path.clone())};
          if url.starts_with(aff.url_path.as_str().trim_matches('\0'))
          {
            exists = true;
            connection_type = match &aff.conn_type
            {
              &ConnectionType::Address(_addr) => ConnectionType::Address(_addr.clone()),
              &ConnectionType::Sockets(mut _sockets) => match _sockets.pop()
              {
                Some(_some) => ConnectionType::Socket(_some),
                None => {exists=false; break}, //please work
              },
              &ConnectionType::Socket(_socket) => unreachable!(),
            }; 
          }
        }
        if !exists {println!("Routing request wasn't found");continue};
        if debug
        {
          match route::route(&request, &u8_array, connection_type, debug)
          {
            Ok(_ok) => (),
            Err(_err) => handle_missing(&request, missing_tmp3.clone()),
          };
        }
        else
        {
          std::thread::spawn(move || 
          {
            match route::route(&request, &u8_array, connection_type, debug)
            {
              Ok(_ok) => (),
              Err(_err) => handle_missing(&request, missing_tmp3.clone()),
            };
          });
        }
      },
      url_mod::URLS::Storage => 
      {
        if debug
        {
          handle_storage(&request, message.clone(), debug)
        }
        else
        {
          std::thread::spawn(move || handle_storage(&request, message.clone(), debug));
        }
      },
    };
  };   
}
