
function update()
{
  let elmnt = document.getElementById("chat");
  elmnt.src="https://google.com";
  elmnt.src="./Chatnew";
}

setInterval(update, 6000);

async function send()
{
  let text = document.getElementById("message").value;
  let name = document.getElementById("ename").value;
  await fetch(document.location, 
	  {
  	    method: "POST",
	    body: JSON.stringify({ename : name, emessage: text})
	  });
}
