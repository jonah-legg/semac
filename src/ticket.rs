use std::fmt;
use std::net::{Ipv4Addr, SocketAddrV4};
use std::str::FromStr;
use crate::crypto::{Fingerprint, FINGERPRINT_SIZE};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};

const TICKET_SIZE: usize = 4 + 2 + FINGERPRINT_SIZE; // ip (4 bytes) + port (2 bytes) + fingerprint (10 bytes)

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ticket {
    pub addr: SocketAddrV4,
    pub fingerprint: Fingerprint,
}

impl fmt::Display for Ticket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut bytes = Vec::with_capacity(TICKET_SIZE);
        bytes.extend_from_slice(&self.addr.ip().octets());
        bytes.extend_from_slice(&self.addr.port().to_be_bytes());
        bytes.extend_from_slice(&self.fingerprint);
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
        let ip = Ipv4Addr::new(bytes[0], bytes[1], bytes[2], bytes[3]);
        let port = u16::from_be_bytes([bytes[4], bytes[5]]);
        let fingerprint = bytes[6..].try_into().expect("length checked above");
        Ok(Ticket { addr: SocketAddrV4::new(ip, port), fingerprint })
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

impl std::error::Error for TicketError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let t = Ticket { addr: "203.0.113.7:51234".parse().unwrap(), fingerprint: [7; FINGERPRINT_SIZE] };
        let s = t.to_string();
        assert_eq!(s.len(), 22);
        assert_eq!(s.parse::<Ticket>().unwrap(), t);
    }

    #[test]
    fn rejects_bad_input() {
        assert!(matches!("not base64!".parse::<Ticket>(), Err(TicketError::NotBase64)));
        assert!(matches!("abcd".parse::<Ticket>(), Err(TicketError::WrongLength(3))));
    }
}