use ed25519_dalek::Signature;
use ed25519_dalek::SigningKey;
use ed25519_dalek::{Signer, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};
use x25519_dalek::{PublicKey, StaticSecret};

#[derive(Debug, Clone, Serialize, Deserialize)]
// each user has:
// 1. an identity keypair (ed25519)
//     - one permanently private
//     - one public
pub struct IdKey {
    pub public: [u8; 32],
    pub private: [u8; 32],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
// 2. short-lived prekeys (x25519)
//     - public parts are on the server, one time use to init a session
pub struct PreKey {
    pub public: [u8; 32],
    pub private: [u8; 32],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
// 3. signed prekey ()
pub struct SignedPreKey {
    pub keypair: PreKey,
    #[serde(with = "serde_arrays")]
    pub signature: [u8; 64],
    pub timestamp: u64,
}

/*
when alice wants to send a message to bob:
1. alice gets from server:
    - bob's public id key
    - bob's public signed prekeys
    - one of bob's one-time prekeys (if there are any left)
2. alice makes an ephemeral x25519 keypair used for only this session
3. alice does x25519 DH t oget shared secret master key:
    - alice's private ephemeral + bob's public identity key
    - alice's private ephemeral + bob's public signed prekey
    - alice's private ephemeral + bob's one-time prekey (if there is one)
    - alice's private identity key + bob's public signed prekey
^ this lets them have the same shared secret, and eavesdroppers can't
*/

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyBundle {
    pub id_key: IdKey,
    pub signed_key: SignedPreKey,
    pub ot_keys: Vec<PreKey>,
}

impl KeyBundle {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let mut rng = rand::rngs::OsRng;

        // id keypair for signing
        let signing_key: SigningKey = SigningKey::generate(&mut rng);
        let identity_key = IdKey {
            public: signing_key.verifying_key().to_bytes(),
            private: signing_key.to_bytes(),
        };

        // signed prekey (X25519 ECDH)
        let prekey_secret = StaticSecret::random_from_rng(&mut rng);
        let prekey_public = PublicKey::from(&prekey_secret);
        let prekey_pair = PreKey {
            public: prekey_public.to_bytes(),
            private: prekey_secret.to_bytes(),
        };

        // sign with id key
        let signature = signing_key.sign(&prekey_public.to_bytes());
        let signed_prekey = SignedPreKey {
            keypair: prekey_pair,
            signature: signature.to_bytes(),
            timestamp: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs(),
        };

        // one time keys
        let mut one_time_prekeys = Vec::new();
        for _ in 0..10 {
            let secret = StaticSecret::random_from_rng(&mut rng);
            let public = PublicKey::from(&secret);
            one_time_prekeys.push(PreKey {
                public: public.to_bytes(),
                private: secret.to_bytes(),
            });
        }

        Ok(KeyBundle {
            id_key: identity_key,
            signed_key: signed_prekey,
            ot_keys: one_time_prekeys,
        })
    }

    pub fn _verify_signed_prekey(&self) -> Result<bool, Box<dyn std::error::Error>> {
        let public_key = VerifyingKey::from_bytes(&self.id_key.public)?;
        let signature = Signature::try_from(&self.signed_key.signature[..]).map_err(|_| "Invalid signature")?;
        Ok(public_key.verify(&self.signed_key.keypair.public, &signature).is_ok())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicKeyBundle {
    pub id_key: [u8; 32],
    pub signed_key: [u8; 32],
    #[serde(with = "serde_arrays")]
    pub signature: [u8; 64],
    pub ot_keys: Vec<[u8; 32]>,
}

impl From<&KeyBundle> for PublicKeyBundle {
    fn from(bundle: &KeyBundle) -> Self {
        PublicKeyBundle {
            id_key: bundle.id_key.public,
            signed_key: bundle.signed_key.keypair.public,
            signature: bundle.signed_key.signature.clone(),
            ot_keys: bundle.ot_keys.iter().map(|k| k.public).collect(),
        }
    }
}
