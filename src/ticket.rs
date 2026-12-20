use std::fmt;
use std::net::{Ipv4Addr, SocketAddrV4};
use std::str::FromStr;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};

const KEY_SIZE: usize = 32;
const TICKET_SIZE: usize = 4 + 2 + KEY_SIZE; // ip (4 bytes) + port (2 bytes) + public key (32 bytes)

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ticket {
    pub addr: SocketAddrV4,
    pub public_key: [u8; KEY_SIZE],
}

impl fmt::Display for Ticket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut bytes = Vec::with_capacity(TICKET_SIZE);
        bytes.extend_from_slice(&self.addr.ip().octets());
        bytes.extend_from_slice(&self.addr.port().to_be_bytes());
        bytes.extend_from_slice(&self.public_key);
        f.write_str(&URL_SAFE_NO_PAD.encode(bytes))
    }
}

impl FromStr for Ticket {
    type Err = TicketError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let bytes = URL_SAFE_NO_PAD.decode(s.trim()).map_err(|_| TicketError::NotBase64)?;
        if bytes.len() != TICKET_SIZE {
            return Err(TicketError::WrongLength(bytes.len()));
        }
        let ip = Ipv4Addr::new(bytes[1], bytes[2], bytes[3], bytes[4]);
        let port = u16::from_be_bytes([bytes[5], bytes[6]]);
        let public_key = bytes[7..].try_into().expect("length checked above");
        Ok(Ticket { addr: SocketAddrV4::new(ip, port), public_key })
    }
}

#[derive(Debug)]
pub enum TicketError {
    NotBase64,
    WrongLength(usize),
}

impl fmt::Display for TicketError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TicketError::NotBase64 => write!(f, "ticket contains invalid characters"),
            TicketError::WrongLength(n) => write!(f, "ticket is the wrong length ({n} bytes, expected {TICKET_SIZE})"),
        }
    }
}