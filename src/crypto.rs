use snow::{Builder, HandshakeState, Keypair};
use blake2::{Blake2s256, Digest};

pub const NOISE_PARAMS: &str =
    "Noise_XX_25519_ChaChaPoly_BLAKE2s";

pub const FINGERPRINT_SIZE: usize = 10;
pub type Fingerprint = [u8; FINGERPRINT_SIZE];

const FINGERPRINT_CONTEXT: &[u8] = b"semac-fingerprint";

pub fn fingerprint(public_key: &[u8]) -> Fingerprint {
    let digest = Blake2s256::new()
        .chain_update(FINGERPRINT_CONTEXT)
        .chain_update(public_key)
        .finalize();
    digest[..FINGERPRINT_SIZE].try_into().expect("digest is 32 bytes")
}

pub struct Identity {
    keypair: Keypair,
}

impl Identity {
    pub fn generate() -> Result<Self, snow::Error> {
        let keypair = Builder::new(params()).generate_keypair()?;
        Ok(Self { keypair })
    }

    pub fn public_key(&self) -> [u8; 32] {
        self.keypair.public
            .clone()
            .try_into()
            .expect("public key is 32 bytes")
    }

    pub fn fingerprint(&self) -> Fingerprint {
        fingerprint(&self.public_key())
    }
}

pub fn handshake(local: &Identity,
    initiator: bool,
) -> Result<HandshakeState, snow::Error> {
    let builder = Builder::new(params())
        .local_private_key(&local.keypair.private)?;
    
    if initiator {
        builder.build_initiator()
    } else {
        builder.build_responder()
    }
}

pub fn peer_matches(handshake: &HandshakeState, expected: &Fingerprint) -> bool {
    handshake
        .get_remote_static()
        .is_some_and(|key| fingerprint(key) == *expected)

}

fn params() -> snow::params::NoiseParams {
    NOISE_PARAMS.parse().expect("NOISE_PARAMS is a valid Noise pattern")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn params_parse() { params(); }
}