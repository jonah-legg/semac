use snow::{Builder, HandshakeState, Keypair};

pub const NOISE_PARAMS: &str =
    "Noise_KK_25519_ChaChaPoly_BLAKE2s";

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
}

pub fn handshake(local: &Identity, 
    remote_public_key: &[u8], 
    initiator: bool,
) -> Result<HandshakeState, snow::Error> {
    let builder = Builder::new(NOISE_PARAMS.parse()?)
        .local_private_key(&local.keypair.private)?
        .remote_public_key(remote_public_key)?;
    
    if initiator {
        builder.build_initiator()
    } else {
        builder.build_responder()
    }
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