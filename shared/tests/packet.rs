#[test]
fn create_packet() {
    let payload = String::from("Hello there");

    Packet {
        header: PacketHeader {
            version: 0,
            len: payload.len() as u8,
            kind: ClientPacketType::Connect,
        },
        payload: payload.into_bytes(),
    };
}
