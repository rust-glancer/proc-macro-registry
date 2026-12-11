use cmz::*;
use curve25519_dalek::ristretto::RistrettoPoint;
use group::Group;
use rand::{CryptoRng, Rng};

type G = RistrettoPoint;

CMZ! { Credential: key }

muCMZProtocol! { issue,
    ,
    New: Credential { key: J },
}
