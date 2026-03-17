pub mod errors;
pub mod types;

use tokio::io::AsyncReadExt;

use crate::network::packet::{
    errors::PacketError,
    types::{ClientPacketType, ServerPacketType},
};

type Version = u16;

pub const CURRENT_VERSION: Version = 0;

impl TryFrom<u8> for ClientPacketType {
    type Error = PacketError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(ClientPacketType::Connect),
            _ => Err(PacketError::InvalidType),
        }
    }
}

impl From<ClientPacketType> for u8 {
    fn from(val: ClientPacketType) -> Self {
        val as u8
    }
}

impl From<ServerPacketType> for u8 {
    fn from(val: ServerPacketType) -> Self {
        val as u8
    }
}
impl TryFrom<u8> for ServerPacketType {
    type Error = PacketError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(ServerPacketType::Accepted),
            1 => Ok(ServerPacketType::Rejected),
            _ => Err(PacketError::InvalidType),
        }
    }
}

#[derive(Debug)]
pub struct PacketHeader<T> {
    pub version: Version,
    pub len: u8,
    pub kind: T,
}

#[derive(Debug)]
pub struct Packet<T> {
    pub header: PacketHeader<T>,
    pub payload: Vec<u8>,
}

impl<T> Packet<T>
where
    T: TryFrom<u8, Error = PacketError> + Into<u8> + Copy,
{
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::<u8>::new();

        buf.extend_from_slice(&self.header.version.to_be_bytes());
        buf.push(self.header.len);
        buf.push(self.header.kind.into());

        buf.extend_from_slice(&self.payload);

        buf
    }

    pub async fn from_reader(
        reader: &mut (impl AsyncReadExt + Unpin),
    ) -> Result<Self, PacketError> {
        let mut header = vec![0; 4];
        reader
            .read_exact(&mut header)
            .await
            .map_err(PacketError::InvalidHeader)?;

        let version = u16::from_be_bytes([header[0], header[1]]);

        if version != CURRENT_VERSION {}

        let length = header[2];
        let kind = header[3].try_into()?;
        let mut payload = vec![0u8; length as usize];

        reader
            .read_exact(&mut payload)
            .await
            .map_err(PacketError::InvalidPayload)?;

        Ok(Packet {
            header: {
                PacketHeader {
                    version: version,
                    len: length,
                    kind: kind,
                }
            },
            payload,
        })
    }
}
