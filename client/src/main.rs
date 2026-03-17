use std::{io::Write, net::TcpStream};

use shared::network::packet::{
    ClientPacketType, Packet, PacketError, PacketHeader, ServerPacketType,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut stream = TcpStream::connect("127.0.0.1:1337")?;

    let packet = Packet {
        header: PacketHeader {
            version: 1,
            len: 0,
            kind: ClientPacketType::Connect,
        },
        payload: vec![],
    };

    for _ in 0..100 {
        stream.write_all(&packet.to_bytes())?;
    }
    println!("Sent 100 packets: {:?}", packet);

    let res: Result<Packet<ServerPacketType>, PacketError> = Packet::from_reader(&mut stream);
    println!("Received response: {:?}", res);

    Ok(())
}
