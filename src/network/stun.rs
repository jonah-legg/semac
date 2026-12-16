// What does STUN need to do?
// We need to be able to check if it's up
// Once it's valid, we need to be able to get back specific port information
// Further, find what type of NAT we are using
mod stun {
    use std::io;
    use std::net::UdpSocket;

    pub fn send_stun() -> io::Result<usize> {
        let socket = UdpSocket::bind("0.0.0.0:0")
            .expect("Unable to bind to local port.");
        
        return socket.send_to(b"PING", "stun.voipcheap.com:3478");
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_send_stun() {
            let result = send_stun().unwrap();
            println!("{result}");
        }
    }
}
