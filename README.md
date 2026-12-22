# semac

A peer-to-peer, end-to-end encrypted messaging CLI written in Rust. There's no server in the middle. Each peer finds its public address with STUN, the two peers swap a short **ticket**, punch through their NATs, and talk directly over UDP using the [Noise Protocol](https://noiseprotocol.org/).

> **Status: early development.** NAT detection, tickets and the handshake logic work. Hole punching, `room join` and messaging are not built yet.

## Usage

```sh
semac room create
semac room join <ticket>
```

Send your ticket to your peer over a channel you trust.

## How it works

1. **Discover:** run the [RFC 5780](https://www.rfc-editor.org/rfc/rfc5780) NAT mapping tests against a random STUN server.
2. **Check:** stop if the NAT is unsupported (see below).
3. **Identity:** generate a fresh X25519 keypair for this session.
4. **Ticket:** pack the public IPv4 address, port and key fingerprint into 22 characters.
5. **Connect:** punch holes, run the Noise `XX` handshake, check the peer's fingerprint, then chat.

STUN and peer traffic share one UDP socket. The NAT mapping belongs to that socket, so the ticket only stays valid while the socket is open.

### NAT support

| NAT | Supported |
|---|---|
| None | ✅ |
| Full Cone | ✅ |
| Restricted Cone | ✅ |
| Port-restricted Cone | ✅ |
| Symmetric | ❌ |

## Security

**Goals:** confidentiality and integrity for all messages, mutual authentication by ticket, forward secrecy, and no stored identity.

| Piece | Choice |
|---|---|
| Protocol | `Noise_XX_25519_ChaChaPoly_BLAKE2s` (`snow` crate) |
| Identity | New static X25519 keypair each run, never written to disk |
| Fingerprint | `BLAKE2s-256("semac-fingerprint" ‖ public_key)[..10]` |

### Authentication

The ticket carries a **fingerprint** of your static key, not the key itself. The full keys are sent encrypted inside the `XX` handshake:

```
Creator → Joiner:  e
Joiner  → Creator: e, ee, s, es    ← creator checks joiner's fingerprint
Creator → Joiner:  s, se           ← joiner checks creator's fingerprint
```

No application data is sent until both checks pass. Fingerprints are compared in constant time. A handshake that fails the check is **dropped silently, and the session keeps running**, so a third party who knows your address can't shut the session down.

Forward secrecy comes from Noise's ephemeral DH. Per-session static keys also mean a device compromised later holds no key from an earlier session.