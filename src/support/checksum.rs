use md5::Md5;
use sha2::{Digest, Sha256, Sha512};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChecksumAlgorithm {
    Sha256,
    Sha512,
    Md5,
}

impl ChecksumAlgorithm {
    pub fn parse(label: &str) -> Option<Self> {
        match label {
            "sha256" => Some(Self::Sha256),
            "sha512" => Some(Self::Sha512),
            "md5" => Some(Self::Md5),
            _ => None,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Sha256 => "sha256",
            Self::Sha512 => "sha512",
            Self::Md5 => "md5",
        }
    }

    pub const fn hex_len(self) -> usize {
        match self {
            Self::Sha256 => 64,
            Self::Sha512 => 128,
            Self::Md5 => 32,
        }
    }
}

/// Validates a checksum and returns its normalized `algorithm:hex` form.
pub fn normalize(raw: &str) -> Option<String> {
    let (algorithm, hex) = parse(raw)?;
    Some(format!("{}:{hex}", algorithm.label()))
}

/// Parses a checksum into its algorithm and normalized lowercase hexadecimal digest.
pub fn parse(raw: &str) -> Option<(ChecksumAlgorithm, String)> {
    let trimmed = raw.trim().to_ascii_lowercase();
    let (label, digest) = trimmed.split_once(':')?;
    let algorithm = ChecksumAlgorithm::parse(label)?;
    if digest.len() != algorithm.hex_len() || !digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    Some((algorithm, digest.to_owned()))
}

pub enum ChecksumHasher {
    Sha256(Sha256),
    Sha512(Sha512),
    Md5(Md5),
}

impl ChecksumHasher {
    pub fn new(algorithm: ChecksumAlgorithm) -> Self {
        match algorithm {
            ChecksumAlgorithm::Sha256 => Self::Sha256(Sha256::new()),
            ChecksumAlgorithm::Sha512 => Self::Sha512(Sha512::new()),
            ChecksumAlgorithm::Md5 => Self::Md5(Md5::new()),
        }
    }

    pub fn update(&mut self, data: &[u8]) {
        match self {
            Self::Sha256(hasher) => hasher.update(data),
            Self::Sha512(hasher) => hasher.update(data),
            Self::Md5(hasher) => hasher.update(data),
        }
    }

    pub fn finalize(self) -> String {
        match self {
            Self::Sha256(hasher) => hex::encode(hasher.finalize()),
            Self::Sha512(hasher) => hex::encode(hasher.finalize()),
            Self::Md5(hasher) => hex::encode(hasher.finalize()),
        }
    }
}
