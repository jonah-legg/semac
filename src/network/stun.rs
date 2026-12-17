use std::io::{self, Error};
use std::net::{SocketAddr, ToSocketAddrs, UdpSocket};
use std::time::{Duration, Instant};
use rand::{Rng, seq::IteratorRandom};
use bytecodec::{DecodeExt, EncodeExt};
use stun_codec::define_attribute_enums;
use stun_codec::rfc5389::attributes::XorMappedAddress;
use stun_codec::rfc5780::attributes::OtherAddress;
use stun_codec::rfc5389::methods::BINDING;
use stun_codec::{Message, MessageClass, MessageDecoder, MessageEncoder, TransactionId};

const VALID_HOSTS: &str = include_str!("valid_hosts.txt");

define_attribute_enums!(
    NatAttribute,
    NatAttributeDecoder,
    NatAttributeEncoder,
    [XorMappedAddress, OtherAddress]
);

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct BindingResponse {
    mapped: SocketAddr,
    other: Option<SocketAddr>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StunReport {
    mapped_addr: String,
    nat_behavior: Option<NatMapping>,
    result: bool,
    result_description: String,
}

impl StunReport {
    fn failure(error_desc: &str) -> Self {
        Self {
            mapped_addr: "Failure".into(),
            nat_behavior: None,
            result: false,
            result_description: error_desc.into(),
        }
    }

    fn success(mapped_addr: &str, nat_behavior: Option<NatMapping>) -> Self {
        Self {
            mapped_addr: mapped_addr.into(),
            nat_behavior,
            result: true,
            result_description: "Success".into(),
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

pub fn send_stun(stun_server: &str) -> StunReport {
    let socket = match UdpSocket::bind("0.0.0.0:0") {
        Ok(s) => s,
        Err(e) => return StunReport::failure(&format!("Unabled to bind to local port: {e:?}")),
    };

    let server = match resolve_ipv4(stun_server) {
        Ok(s) => s,
        Err(e) => return StunReport::failure(&e.to_string()),
    };

    match binding_request(&socket, server) {
        Ok(s) => StunReport::success(&s.mapped.to_string(), None),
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

fn binding_request(socket: &UdpSocket, dest: SocketAddr) -> io::Result<BindingResponse> {
    let transaction_id = TransactionId::new(rand::random());
    let request = Message::<NatAttribute>::new(MessageClass::Request, BINDING, transaction_id);

    let bytes = match MessageEncoder::<NatAttribute>::new()
        .encode_into_bytes(request) {
            Ok(s) => s,
            Err(e) => {
                return Err(Error::new(
                    io::ErrorKind::InvalidData,
                    format!("Unable to encode message: {e:?}"),
                ))
            }
        };

    match socket.send_to(&bytes, dest) {
        Ok(_) => (),
        Err(e) => {
            return Err(Error::new(
                e.kind(),
                format!("Unable to send bytes on socket: {e:?}"),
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
                    format!("Unable to set read timeout on socket: {e:?}"),
                ))
            }
        }

        let (len, _from) = match socket.recv_from(&mut buf) {
            Ok(s) => s,
            Err(e) => {
                return Err(Error::new(
                    e.kind(),
                    format!("No response from {dest}: {e:?}"),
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

        let mapped = match response.get_attribute::<XorMappedAddress>() {
            Some(s) => s.address(),
            None => {
                return Err(Error::new(
                    io::ErrorKind::NotFound,
                    format!("Server response does not have the XorMappedAddress attribute."),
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
    fn test_send_stun() {
        let stun_result: StunReport = send_stun(&get_stun_server());
        println!("Mapped Address: {}\nNAT Behavior: {:?}\nResult: {}\nResult Description: {}", stun_result.mapped_addr, stun_result.nat_behavior, stun_result.result, stun_result.result_description);
    }

    #[test]
    fn test_binding_request() {
        let server = get_stun_server();
        let socket = UdpSocket::bind("0.0.0.0:0").unwrap();
        let r = binding_request(&socket, resolve_ipv4(&server).unwrap()).unwrap();
        println!("Server: {server}\nMapped: {}\nOther address: {:?}", r.mapped, r.other);
    }

    #[test]
    fn test_get_stun_server() {
        println!("{}", get_stun_server());
    }
}
