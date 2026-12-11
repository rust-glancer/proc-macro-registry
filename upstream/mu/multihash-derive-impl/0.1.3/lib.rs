use multihash_derive::MultihashDigest;

const SHA_256: u64 = 0x12;

#[derive(Clone, Copy, Debug, Eq, PartialEq, MultihashDigest)]
#[mh(alloc_size = 64)]
pub enum Code {
    #[mh(code = SHA_256, hasher = multihash_codetable::Sha2_256)]
    Sha256,
}

pub fn digest(data: &[u8]) -> Multihash {
    Code::Sha256.digest(data)
}

#[allow(deprecated)]
mod legacy {
    #[derive(Clone, Copy, Debug, Eq, PartialEq, multihash_derive::Multihash)]
    #[mh(alloc_size = 32)]
    pub enum Code {
        #[mh(code = 0x12, hasher = multihash_codetable::Sha2_256)]
        Sha256,
    }
}
