use std::io;
use std::io::Error;
use std::net::UdpSocket;
use semac::network::stun;
use semac::network::stun::NatMapping;

pub fn run() -> io::Result<()>{
    let server = stun::get_stun_server();
    let socket = match UdpSocket::bind("0.0.0.0:0") {
        Ok(s) => s,
        Err(e) => {
            return Err(Error::new(
                e.kind(),
                format!("Unable to bind to local port: {e}"),
            ))
        }
    };
    
    let stun_report = stun::get_stun_report(&socket, &server);

    match stun_report.result {
        true => println!("{stun_report}"),
        false => {
            return Err(Error::new(
                io::ErrorKind::ConnectionRefused,
                format!("Could not acquire result of STUN server: {}", stun_report.result_description),
            ))
        }
    }

    let nat_behavior = match stun_report.nat_behavior {
        Some(s) => s,
        None => {
            return Err(Error::new(
                io::ErrorKind::ConnectionRefused,
                "Could not acquire NAT behavior from STUN server"
            ))
        }
    };

    if nat_behavior == NatMapping::AddressAndPortDependent || nat_behavior == NatMapping::AddressDependent {
        return Err(Error::new(
            io::ErrorKind::Unsupported,
            "This application has detected your network uses Symmetric NAT, \
            which is not supported in this application. Please change this \
            through your router settings."
        ))
    }

    // Generate public/private key pair dynamically

    // base 64 the ip, port, public key into a "ticket"

    // wait for other side to generate their ticket, make sure we're still hole-punching

    // once we have ticket, put in ticket

    // with communication, just yap like hello_world

    return Ok(());
}
