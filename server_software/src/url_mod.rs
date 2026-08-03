

pub enum URLS
{
  Index,
  Deep,
  Affiliates,
  Route,
  Storage,
}

pub fn shorten(message:String) -> String
{
  let message = 
    if message.starts_with("GET") 
    {
      message[4..].to_string()
    } 
    else if message.starts_with("POST")
    {
      message[5..].to_string()
    }
    else if message.starts_with("CONNECT")
    {
      message[8..].to_string()
    }
    else if message.starts_with("DELETE")
    {
      message[7..].to_string()
    }
    else //todo! Add the rest of the methods
    {
      String::from("Catastrophic Failure1")
    };
  message
}


pub fn check_url(message:String) -> URLS
{
  let message = shorten(message);
  if message.starts_with("/ HTT")
  {
    return URLS::Index;
  }
  if message.starts_with("/affiliates")
  {
    return URLS::Affiliates
  }
  if message.starts_with("/affiliate")
  {
    return URLS::Route
  }
  if message.starts_with("/storage")
  {
    return URLS::Storage
  }
  return URLS::Deep;
}
