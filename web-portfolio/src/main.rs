use std::io::{self, BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};

const PAGE: &str = include_str!("../static/index.html");
const PORTRAIT: &[u8] = include_bytes!("../assets/Gemini_Generated_Image_eae361b6a8280551.jpeg");
const ABOUT_PORTRAIT: &[u8] =
    include_bytes!("../assets/WhatsApp Image 2026-12-25 at 18.11.04.jpeg");
const TODO_PREVIEW: &[u8] = include_bytes!("../assets/todo-list-preview.svg");
const CRM_PREVIEW: &[u8] = include_bytes!("../assets/crm-dashboard-preview.svg");

fn main() -> io::Result<()> {
    let host = match std::env::var("HOST") {
        Ok(host) => host,
        Err(std::env::VarError::NotPresent) => "127.0.0.1".to_string(),
        Err(error) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("Failed to read HOST: {error}"),
            ));
        }
    };
    let port = match std::env::var("PORT") {
        Ok(port) => port.parse::<u16>().map_err(|error| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("Invalid PORT value '{port}': {error}"),
            )
        })?,
        Err(std::env::VarError::NotPresent) => 8000,
        Err(error) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("Failed to read PORT: {error}"),
            ));
        }
    };
    let listener = TcpListener::bind((host.as_str(), port))?;
    println!("Portfolio running at http://{host}:{port}");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                if let Err(error) = handle_connection(stream) {
                    eprintln!("Failed to handle connection: {error}");
                }
            }
            Err(error) => eprintln!("Incoming connection failed: {error}"),
        }
    }

    Ok(())
}

fn handle_connection(mut stream: TcpStream) -> io::Result<()> {
    let mut request_line = String::new();
    BufReader::new(&stream).read_line(&mut request_line)?;

    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("/");

    let (status, content_type, body): (&str, &str, &[u8]) = match (method, path) {
        ("GET" | "HEAD", "/" | "/index.html") => {
            ("200 OK", "text/html; charset=utf-8", PAGE.as_bytes())
        }
        ("GET" | "HEAD", "/assets/Gemini_Generated_Image_eae361b6a8280551.jpeg") => {
            ("200 OK", "image/jpeg", PORTRAIT)
        }
        ("GET" | "HEAD", "/assets/WhatsApp%20Image%202026-12-25%20at%2018.11.04.jpeg") => {
            ("200 OK", "image/jpeg", ABOUT_PORTRAIT)
        }
        ("GET" | "HEAD", "/assets/todo-list-preview.svg") => {
            ("200 OK", "image/svg+xml; charset=utf-8", TODO_PREVIEW)
        }
        ("GET" | "HEAD", "/assets/crm-dashboard-preview.svg") => {
            ("200 OK", "image/svg+xml; charset=utf-8", CRM_PREVIEW)
        }
        _ => (
            "404 Not Found",
            "text/html; charset=utf-8",
            "<h1>404 — page not found</h1>".as_bytes(),
        ),
    };

    let body_length = body.len();
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {body_length}\r\nConnection: close\r\nX-Content-Type-Options: nosniff\r\n\r\n"
    )?;

    if method != "HEAD" {
        stream.write_all(body)?;
    }

    Ok(())
}
