// What does STUN need to do?
// We need to be able to check if it's up
// Once it's valid, we need to be able to get back specific port information
// Further, find what type of NAT we are using
use std::net::UdpSocket;
use std::time::Duration;
use rand::{Rng, seq::IteratorRandom};
use bytecodec::{DecodeExt, EncodeExt};
use stun_codec::rfc5389::attributes::{XorMappedAddress};
use stun_codec::rfc5389::methods::BINDING;
use stun_codec::rfc5389::Attribute;
use stun_codec::{Message, MessageClass, MessageDecoder, MessageEncoder, TransactionId};

const VALID_HOSTS: &str = include_str!("valid_hosts.txt");

#[derive(Debug)]
pub struct StunReport {
    mapped_addr: String,
    nat_behavior: String,
    result: bool,
    result_description: String,
}

impl StunReport {
    fn failure(error_desc: &str) -> Self {
        Self {
            mapped_addr: "Failure".into(),
            nat_behavior: "Failure".into(),
            result: false,
            result_description: error_desc.into(),
        }
    }

    fn success(mapped_addr: &str, nat_behavior: &str) -> Self {
        Self {
            mapped_addr: mapped_addr.into(),
            nat_behavior: nat_behavior.into(),
            result: true,
            result_description: "Success".into(),
        }
    }
}

pub fn send_stun(stun_server: &str) -> StunReport {
    let socket = match UdpSocket::bind("0.0.0.0:0") {
        Ok(s) => s,
        Err(e) => return StunReport::failure(&format!("Unabled to bind to local port: {e:?}")),
    };

    match socket.connect(stun_server) {
        Ok(_) => (),
        Err(e) => return StunReport::failure(&format!("Unable to connect to STUN server: {e:?}")),
    }

    match socket.set_read_timeout(Some(Duration::from_secs(3))) {
        Ok(_) => (),
        Err(e) => return StunReport::failure(&format!("Unable to set read timeout on socket: {e:?}")),
    }

    let transaction_id = TransactionId::new(rand::random());
    let request = Message::<Attribute>::new(MessageClass::Request, BINDING, transaction_id);

    let bytes = match MessageEncoder::<Attribute>::new()
        .encode_into_bytes(request) {
            Ok(s) => s,
            Err(e) => return StunReport::failure(&format!("Unable to encode message: {e:?}")),
        };
    match socket.send(&bytes) {
        Ok(_) => (),
        Err(e) => return StunReport::failure(&format!("Unable to send bytes on socket: {e:?}")),
    }

    let mut buf = [0u8; 1024];
    let len = match socket.recv(&mut buf) {
        Ok(s) => s,
        Err(e) => return StunReport::failure(&format!("Unable to receive messages: {e:?}")),
    };
    let response = match MessageDecoder::<Attribute>::new()
        .decode_from_bytes(&buf[..len]) {
            Ok(Ok(s)) => s,
            Ok(Err(e)) => return StunReport::failure(&format!("Invalid STUN message {e:?}")),
            Err(e) => return StunReport::failure(&format!("Unable to decode bytes: {e:?}")),
        };

    if response.transaction_id() != transaction_id {
        return StunReport::failure("Transaction IDs do not match between message and response.");
    }

    let mapped_addr_str: String = match response.get_attribute::<XorMappedAddress>() {
        Some(s) => s.address().to_string(),
        None => return StunReport::failure("Server response does not have the XorMappedAddress attribute."),
    };

    return StunReport::success(&mapped_addr_str, "No NAT Type");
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_send_stun() {
        let stun_result: StunReport = send_stun("stun.voipcheap.com:3478");
        println!("Mapped Address: {}\nNAT Behavior: {}\nResult: {}\nResult Description: {}", stun_result.mapped_addr, stun_result.nat_behavior, stun_result.result, stun_result.result_description);
    }

    #[test]
    fn test_get_stun_server() {
        println!("{}", get_stun_server());
    }
}
