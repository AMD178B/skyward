//! Filesystems used by the installed Android runtime APEX.
use std::io::{self, Read};

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ApexFs {
    Erofs,
    Ext4,
}

impl ApexFs {
    pub(crate) fn detect(mut payload: impl Read) -> io::Result<Self> {
        // EROFS magic and the ext4 s_magic field, both little-endian.
        let mut header = [0; 1082];
        payload.read_exact(&mut header)?;
        match (&header[1024..1028], &header[1080..1082]) {
            ([0xe2, 0xe1, 0xf5, 0xe0], _) => Ok(Self::Erofs),
            (_, [0x53, 0xef]) => Ok(Self::Ext4),
            _ => Err(io::Error::new(io::ErrorKind::InvalidData, "unknown APEX payload filesystem")),
        }
    }

    pub(crate) fn mount_args(&self) -> (&'static str, &'static [&'static str]) {
        match self {
            Self::Erofs => ("erofs", &["ro"]),
            Self::Ext4 => ("ext4", &["ro", "noload"]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn erofs_runtime_apex_mounts_read_only() {
        let mut header = [0; 1082];
        header[1024..1028].copy_from_slice(&[0xe2, 0xe1, 0xf5, 0xe0]);
        assert_eq!(ApexFs::detect(&header[..]).unwrap().mount_args(), ("erofs", &["ro"][..]));
    }

    #[test]
    fn ext4_runtime_apex_never_replays_the_journal() {
        let mut header = [0; 1082];
        header[1080..1082].copy_from_slice(&[0x53, 0xef]);
        assert_eq!(ApexFs::detect(&header[..]).unwrap().mount_args(), ("ext4", &["ro", "noload"][..]));
    }

    #[test]
    fn invalid_runtime_apex_is_rejected_before_loop_attachment() {
        assert_eq!(ApexFs::detect(&[0; 1082][..]).unwrap_err().kind(), io::ErrorKind::InvalidData);
        assert_eq!(ApexFs::detect(&[0; 1081][..]).unwrap_err().kind(), io::ErrorKind::UnexpectedEof);
    }
}
