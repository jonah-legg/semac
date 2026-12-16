use semac::network::stun;

pub fn run() {
    println!("{}", stun::get_stun_server());
}
