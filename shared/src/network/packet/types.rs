#[derive(Debug, Clone, Copy)]
pub enum ClientPacketType {
    Connect,
}

#[derive(Debug, Clone, Copy)]
pub enum ServerPacketType {
    Accepted,
    Rejected,
}
