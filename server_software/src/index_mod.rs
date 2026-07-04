
fn matchit(file:&str) -> Result<String, &'static str>
{
  match std::fs::read_to_string(file)
  {
    Ok(_ok) => Ok(_ok),
    Err(_) => {println!("Failed at opeing {}!",file);Err("Failed at opening a file")},
  }
}

pub fn get_indexed_pages() -> Vec<Result<String, &'static str>>
{
  let mut indexed_pages:Vec<Result<String, &'static str>> = Vec::new();
  indexed_pages.push(matchit("index.html")); 
  indexed_pages.push(matchit("error_invalid.html")); 
  indexed_pages.push(matchit("error_err.html")); 
  indexed_pages.push(matchit("error_missing.html")); 
  indexed_pages
}
pub fn get_aff_parts() -> Result<Vec<String>, &'static str>//todo! clean this
{
  let mut aff_parts:Vec<String> = Vec::new();
  match std::fs::read_to_string("aff_part1.html")
  {
    Ok(_ok) => aff_parts.push(_ok),
    Err(_err) => return Err("Failed at opening part1_aff.html"),
  };
  match std::fs::read_to_string("aff_part2.html")
  {
    Ok(_ok) => aff_parts.push(_ok),
    Err(_err) => return Err("Failed at opening part2_aff.html"),
  };
  match std::fs::read_to_string("aff_part3.html")
  {
    Ok(_ok) => aff_parts.push(_ok),
    Err(_err) => return Err("Failed at opening part3_aff.html"),
  };
  match std::fs::read_to_string("aff_part4.html")
  {
    Ok(_ok) => aff_parts.push(_ok),
    Err(_err) => return Err("Failed at opening part4_aff.html"),
  };
  Ok(aff_parts)
}
