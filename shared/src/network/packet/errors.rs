use std::io::Error;

#[derive(Debug)]
pub enum PacketError {
    InvalidHeader(Error),
    InvalidPayload(Error),
    InvalidVersion,
    InvalidType,
}
