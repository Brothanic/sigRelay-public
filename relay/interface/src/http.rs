//! Bounded HTTP/1.1 binding for complete SRBE requests and streamed response pages.
//! No URL parameters, cookies, authentication headers, redirects or logging.
use crate::Error;
use sigrelay_wire::codec::MAX_CONTAINER;
use std::io::{Read, Write};
pub fn line(io: &mut impl Read) -> Result<String, Error> {
    let mut line = Vec::new();
    for _ in 0..1024 {
        let mut byte = [0];
        io.read_exact(&mut byte).map_err(|_| Error::Disconnected)?;
        line.push(byte[0]);
        if line.ends_with(b"\r\n") {
            return String::from_utf8(line).map_err(|_| Error::Rejected);
        }
    }
    Err(Error::Rejected)
}
pub fn headers(io: &mut impl Read, expected: &str) -> Result<usize, Error> {
    if line(io)? != expected {
        return Err(Error::Rejected);
    }
    let mut size = None;
    let mut total = 0usize;
    loop {
        let l = line(io)?;
        total = total.checked_add(l.len()).ok_or(Error::Rejected)?;
        if total > 2048 {
            return Err(Error::Rejected);
        }
        if l == "\r\n" {
            break;
        }
        if let Some(value) = l.strip_prefix("Content-Length: ") {
            if size.is_some() {
                return Err(Error::Rejected);
            }
            // RFC 9110 8.6: 1*DIGIT between optional SP/HTAB before the line's CRLF; `parse`
            // alone would also take a leading '+', and `trim` a bare LF.
            let digits = value
                .strip_suffix("\r\n")
                .ok_or(Error::Rejected)?
                .trim_matches([' ', '\t']);
            if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
                return Err(Error::Rejected);
            }
            size = Some(digits.parse::<usize>().map_err(|_| Error::Rejected)?);
        } else if !l.starts_with("Content-Type: application/srbe")
            && !l.starts_with("Host: localhost")
        {
            return Err(Error::Rejected);
        }
    }
    size.filter(|n| *n <= MAX_CONTAINER).ok_or(Error::Rejected)
}
pub fn read_body(io: &mut impl Read, size: usize) -> Result<Vec<u8>, Error> {
    if size > MAX_CONTAINER {
        return Err(Error::Rejected);
    }
    let mut b = vec![0; size];
    io.read_exact(&mut b).map_err(|_| Error::Disconnected)?;
    Ok(b)
}
pub fn write_message(io: &mut impl Write, start: &str, bytes: &[u8]) -> Result<(), Error> {
    if bytes.len() > MAX_CONTAINER {
        return Err(Error::Rejected);
    }
    write!(io,"{start}\r\nHost: localhost\r\nContent-Type: application/srbe\r\nContent-Length: {}\r\n\r\n",bytes.len()).map_err(|_|Error::Disconnected)?;
    io.write_all(bytes)
        .and_then(|_| io.flush())
        .map_err(|_| Error::Disconnected)
}
