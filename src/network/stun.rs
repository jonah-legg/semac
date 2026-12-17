use std::fmt;
use std::io::{self, Error};
use std::net::{IpAddr, SocketAddr, ToSocketAddrs, UdpSocket};
use std::time::{Duration, Instant};
use rand::{Rng, seq::IteratorRandom};
use bytecodec::{DecodeExt, EncodeExt};
use stun_codec::define_attribute_enums;
use stun_codec::rfc5389::attributes::{ErrorCode, XorMappedAddress};
use stun_codec::rfc5780::attributes::OtherAddress;
use stun_codec::rfc5389::methods::BINDING;
use stun_codec::{Message, MessageClass, MessageDecoder, MessageEncoder, TransactionId};

const VALID_HOSTS: &str = include_str!("valid_hosts.txt");

define_attribute_enums!(
    NatAttribute,
    NatAttributeDecoder,
    NatAttributeEncoder,
    [XorMappedAddress, OtherAddress, ErrorCode]
);

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct BindingResponse {
    mapped: SocketAddr,
    other: Option<SocketAddr>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StunReport {
    pub mapped_socket: Option<SocketAddr>,
    pub nat_behavior: Option<NatMapping>,
    pub result: bool,
    pub result_description: String,
}

impl StunReport {
    fn failure(error_desc: &str) -> Self {
        Self {
            mapped_socket: None,
            nat_behavior: None,
            result: false,
            result_description: error_desc.into(),
        }
    }

    fn success(mapped_socket: SocketAddr, nat_behavior: NatMapping) -> Self {
        Self {
            mapped_socket: Some(mapped_socket),
            nat_behavior: Some(nat_behavior),
            result: true,
            result_description: "Success".into(),
        }
    }
}

impl fmt::Display for StunReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.result {
            return write!(f, "STUN Report: Failed ({})", self.result_description);
        }

        write!(f, "STUN Report: {}", self.result_description)?;
        match self.mapped_socket {
            Some(socket) => write!(f, "\nMapped Address: {socket}")?,
            None => write!(f, "\nMapped Address: Unknown")?,
        }
        match self.nat_behavior {
            Some(nat) => write!(f, "\nNAT Behavior: {nat}"),
            None => write!(f, "\nNAT Behavior: Unknown"),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum NatMapping {
    NoNat,
    EndpointIndependent,
    AddressDependent,
    AddressAndPortDependent,
}

impl fmt::Display for NatMapping {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            NatMapping::NoNat => "No NAT (open internet)",
            NatMapping::EndpointIndependent => "Endpoint-independent mapping",
            NatMapping::AddressDependent => "Address-dependent mapping",
            NatMapping::AddressAndPortDependent => "Address-and-port-dependent mapping (symmetric)",
        })
    }
}

pub fn get_stun_report(socket: &UdpSocket, stun_server: &str) -> StunReport {
    match run_mapping_tests(socket, stun_server) {
        Ok((mapped, nat)) => StunReport::success(mapped, nat),
        Err(e) => StunReport::failure(&e.to_string())
    }
}

pub fn get_stun_server() -> String {
    return select_stun_server(&mut rand::rng());
}

fn select_stun_server<R: Rng>(rng: &mut R) -> String {
    return VALID_HOSTS
        .lines()
        .map(str::trim)
        .choose(rng)
        .expect("A STUN server from the server list can not be read.")
        .to_string();
}

fn run_mapping_tests(socket: &UdpSocket, stun_server: &str) -> io::Result<(SocketAddr, NatMapping)> {
    let local_port = match socket.local_addr() {
        Ok(s) => s.port(),
        Err(e) => {
            return Err(Error::new(
                e.kind(),
                format!("Unable to obtain local address from socket: {e}"),
            ))
        }
    };

    let primary = resolve_ipv4(stun_server)?;

    // Test 1: plain binding request to server's primary address
    let t1 = binding_request(socket, primary)?;
    if t1.mapped.ip() == local_ip(primary)? && t1.mapped.port() == local_port {
        return Ok((t1.mapped, NatMapping::NoNat));
    }

    let other = t1.other.ok_or_else(|| {
        Error::new(
            io::ErrorKind::Unsupported,
            format!("{stun_server} does not support RFC 5780"),
        )
    })?;

    if other.ip() == primary.ip() {
        return Err(Error::new(
            io::ErrorKind::InvalidData,
            format!("{stun_server} reported an OTHER-ADDRESS with the same IP as its primary address"),
        ));
    }

    // Test 2: The server's other IP, but primary port.
    let t2 = binding_request(socket, SocketAddr::new(other.ip(), primary.port()))?;
    if t2.mapped == t1.mapped {
        return Ok((t1.mapped, NatMapping::EndpointIndependent));
    }

    // Test 3: The server's other IP and other port.
    let t3 = binding_request(socket, other)?;
    let nat = if t3.mapped == t2.mapped {
        NatMapping::AddressDependent
    } else {
        NatMapping::AddressAndPortDependent
    };
    return Ok((t1.mapped, nat));
}

fn local_ip(dest: SocketAddr) -> io::Result<IpAddr> {
    let socket = match UdpSocket::bind("0.0.0.0:0") {
        Ok(s) => s,
        Err(e) => {
            return Err(Error::new(
                e.kind(),
                format!("Unable to bind to local port: {e}"),
            ))
        }
    };

    match socket.connect(dest) {
        Ok(_) => (),
        Err(e) => {
            return Err(Error::new(
                e.kind(),
                format!("Unable to connect to destination: {e}"),
            ))
        }
    }

    match socket.local_addr() {
        Ok(s) => Ok(s.ip()),
        Err(e) => {
            return Err(Error::new(
                e.kind(),
                format!("Unable to obtain local address from socket: {e}"),
            ))
        }
    }
}

fn binding_request(socket: &UdpSocket, dest: SocketAddr) -> io::Result<BindingResponse> {
    let transaction_id = TransactionId::new(rand::random());
    let request = Message::<NatAttribute>::new(MessageClass::Request, BINDING, transaction_id);

    let bytes = match MessageEncoder::<NatAttribute>::new()
        .encode_into_bytes(request) {
            Ok(s) => s,
            Err(e) => {
                return Err(Error::new(
                    io::ErrorKind::InvalidData,
                    format!("Unable to encode message: {e}"),
                ))
            }
        };

    match socket.send_to(&bytes, dest) {
        Ok(_) => (),
        Err(e) => {
            return Err(Error::new(
                e.kind(),
                format!("Unable to send bytes on socket: {e}"),
            ))
        }
    }

    let deadline = Instant::now() + Duration::from_secs(3);
    let mut buf = [0u8; 1024];
    
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(Error::new(
                io::ErrorKind::TimedOut,
                format!("Timeout reached by {dest}"),
            ))
        }

        match socket.set_read_timeout(Some(remaining)) {
            Ok(_) => (),
            Err(e) => {
                return Err(Error::new(
                    e.kind(),
                    format!("Unable to set read timeout on socket: {e}"),
                ))
            }
        }

        let (len, _from) = match socket.recv_from(&mut buf) {
            Ok(s) => s,
            Err(e) => {
                return Err(Error::new(
                    e.kind(),
                    format!("No response from {dest}: {e}"),
                ))
            }
        };

        let Ok(Ok(response)) = MessageDecoder::<NatAttribute>::new()
            .decode_from_bytes(&buf[..len]) else {
                continue;
            };
        if response.transaction_id() != transaction_id {
            continue;
        }

        match response.class() {
            MessageClass::SuccessResponse => (),
            MessageClass::ErrorResponse => {
                let reason = match response.get_attribute::<ErrorCode>() {
                    Some(e) => format!("{} {}", e.code(), e.reason_phrase()
                        .trim_end_matches('\0')),
                    None => "No error code given".to_string(),
                };
                return Err(Error::new(
                    io::ErrorKind::Other,
                    format!("{dest} rejected the binding request: {reason}"),
                ))
            }
            _ => continue,
        }

        let mapped = match response.get_attribute::<XorMappedAddress>() {
            Some(s) => s.address(),
            None => {
                return Err(Error::new(
                    io::ErrorKind::NotFound,
                    "Server response does not have the XorMappedAddress attribute.",
                ))
            }
        };

        let other = response.get_attribute::<OtherAddress>().map(|a| a.address());
        return Ok(BindingResponse { mapped, other });
    }
}

fn resolve_ipv4(server: &str) -> io::Result<SocketAddr> {
    match server.to_socket_addrs() {
        Ok(mut s) => s.find(|addr| addr.is_ipv4())
                        .ok_or_else(|| io::Error::new(io::ErrorKind::AddrNotAvailable, "No IPv4 address found.")),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires live internet access"]
    fn test_get_stun_report() {
        let socket = UdpSocket::bind("0.0.0.0:0").expect("Unable to bind to local port");
        let stun_result: StunReport = get_stun_report(&socket, &get_stun_server());
        println!("{stun_result}");

        let mapped_socket = stun_result.mapped_socket.expect("STUN server returned no mapped address.");
        assert!(!mapped_socket.ip().is_unspecified());
        assert_ne!(mapped_socket.port(), 0);
    }
}
