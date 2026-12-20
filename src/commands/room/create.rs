use std::io;
use std::io::Error;
use std::net::UdpSocket;
use std::net::SocketAddr;
use semac::network::stun;
use semac::network::stun::NatMapping;
use semac::ticket::Ticket;
use semac::crypto;


pub fn run() -> io::Result<()>{
    let server = stun::get_stun_server();
    let socket = UdpSocket::bind("0.0.0.0:0")
        .map_err(|e| Error::new(e.kind(), format!("Unable to bind to local port: {e}")))?;
    
    // Get STUN server response and check NAT behavior
    let stun_report = stun::get_stun_report(&socket, &server);

    if !stun_report.result {
        return Err(Error::new(
                io::ErrorKind::ConnectionRefused,
                format!("Could not acquire result of STUN server: {}", stun_report.result_description),
            ))
    } else {
        println!("{}", stun_report);
    }

    let nat_behavior = stun_report.nat_behavior
        .ok_or_else(|| Error::other("Could not acquire NAT behavior from STUN server"))?;

    if matches!(nat_behavior, NatMapping::AddressAndPortDependent | NatMapping::AddressDependent) {
        return Err(Error::new(
            io::ErrorKind::Unsupported,
            "This application has detected your network uses Symmetric NAT, \
            which is not supported in this application. Please change this \
            through your router settings."
        ))
    }

    // Generate public/private key pair dynamically
    let local_identity = crypto::Identity::generate()
        .map_err(|e| Error::other(format!("Failed to generate local identity: {e}")))?;

    // base 64 the ip, port, public key into a "ticket"
    let mapped_socket = stun_report.mapped_socket
        .ok_or_else(|| Error::other("Could not acquire mapped socket from STUN server"))?;
    let SocketAddr::V4(addr) = mapped_socket else {
        return Err(Error::new(
            io::ErrorKind::Unsupported,
            "IPv6 mapped addresses are not supported yet."
        ))
    };
    let public_key = local_identity.public_key();

    let ticket = Ticket {
        addr: addr,
        public_key: public_key,
    };

    println!("Your ticket: {}", ticket);

    // wait for other side to generate their ticket, make sure we're still hole-punching

    // once we have ticket, put in ticket

    // with communication, just yap like hello_world

    Ok(())
}
