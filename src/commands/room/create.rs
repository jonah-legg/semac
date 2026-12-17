use std::io;
use std::io::Error;
use semac::network::stun;

pub fn run() -> io::Result<()>{
    let server = stun::get_stun_server();
    let stun_report = stun::get_stun_report(&server);

    match stun_report.result {
        true => println!("{stun_report}"),
        false => {
            return Err(Error::new(
                io::ErrorKind::ConnectionRefused,
                "Could not acquire result of STUN server"
            ))
        }
    }

    return Ok(());
}
