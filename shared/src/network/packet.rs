use std::io::{Error, Read};

#[derive(Debug)]
pub enum PacketError {
    InvalidHeader(Error),
    InvalidPayload(Error),
    InvalidType,
}

#[derive(Debug, Clone, Copy)]
pub enum ClientPacketType {
    Connect,
}

#[derive(Debug, Clone, Copy)]
pub enum ServerPacketType {
    Accepted,
    Rejected,
}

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
    pub version: u16,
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

    pub fn from_reader(reader: &mut impl Read) -> Result<Self, PacketError> {
        let mut buf = vec![0; 4];
        reader
            .read_exact(&mut buf)
            .map_err(PacketError::InvalidHeader)?;

        let payload_length = buf[2];
        let mut payload = vec![0u8; payload_length as usize];

        reader
            .read_exact(&mut payload)
            .map_err(PacketError::InvalidPayload)?;

        let kind = buf[3].try_into()?;

        Ok(Packet {
            header: {
                PacketHeader {
                    version: u16::from_be_bytes([buf[0], buf[1]]),
                    len: buf[2],
                    kind: kind,
                }
            },
            payload,
        })
    }
}
