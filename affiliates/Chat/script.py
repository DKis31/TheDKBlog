import socket
import json
import ast

#todo! Add threads and a lot of stuff actually!
def handle_post(response, stream,messages):
    try:
        body = json.loads(response.split("\r\n\r\n")[1].rstrip('\0'))
        (name, emessage) = (body['ename'],body['emessage'])
        if name=="":
            name="No name"
        print("Stopped with post")
        stream.sendall("HTTP/1.1 200 OK\r\n".encode())
        stream.close()
        return messages+f"{name} says: {emessage}<br>"
    except Exception as e:
        stream.sendall("HTTP/1.1 400 Bad Request\r\n".encode())
        stream.close()
        return

def handle_new(stream,messages):
    print("new")
    jsobject = f"<font style=\"color: #20C20E \">{messages}<font>"
    stream.sendall(f"HTTP/1.1 200 OK\r\nContent-Length: {len(jsobject)}\r\nContent-Type: text/html\r\n\r\n{jsobject};charset=utf-8".encode())
    stream.close()

html=open("html.html").read()
js = open("script.js").read()

messages = ''

client = socket.socket()
client.connect(('127.0.0.1',80))
client.send("CONNECT 127.0.0.1:9031 HTTP/1.1\r\nUrl-Path: /affiliate/Chat/\r\nTest-Header: \"BS text\"".encode())
response = client.recv(512).decode() 
if not response.startswith("HTTP/1.1 200 OK"):
    (print("FUCK"),print(response),quit()) #man i don't know

server = socket.socket()
server.bind(("127.0.0.1", 9031))
server.listen()

while True:
    (stream, addr) = server.accept()
    response = stream.recv(8192).decode()
    print(response)
    if response.startswith("GET /affiliate/Chat/Chatnew"):
        handle_new(stream, messages)
    elif response.startswith("GET /affiliate/Chat/script.js"):
        stream.sendall(f"HTTP/1.1 200 OK\r\nContent-Length: {len(js)}\r\nContent-Type: text/javascript\r\n\r\n{js}".encode())
        print("Send JS")
    elif response.startswith("POST"):
        print("post")
        messages = handle_post(response, stream,messages)
    elif response.startswith("GET /affiliate/Chat"):
        stream.sendall(f"HTTP/1.1 200 OK\r\nContent-Length: {len(html)}\r\nContent-Type: text/html;charset=utf-8\r\n\r\n{html}".encode())
    else:
        stream.close()
        continue
    try:
        stream.close()
    except Exception as e:
        print(e)

