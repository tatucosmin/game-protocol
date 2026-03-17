use std::{io::Write, net::TcpListener};

use shared::network::packet::{
    ClientPacketType, Packet, PacketError, PacketHeader, ServerPacketType,
};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:1337").unwrap();

    for stream in listener.incoming() {
        handle_client(&mut stream?);
    }

    Ok(())
}

fn handle_client(stream: &mut std::net::TcpStream) {
    let packet: Result<Packet<ClientPacketType>, PacketError> = Packet::from_reader(stream);

    match packet {
        Ok(p) => {
            let response = Packet {
                header: PacketHeader {
                    version: 0,
                    len: 0,
                    kind: ServerPacketType::Accepted,
                },
                payload: vec![],
            };

            stream.write_all(&response.to_bytes())).await?;

            println!("{:?}\nsending: {:?}", p, response.to_bytes())
        }
        Err(e) => eprintln!("{:?}", e),
    }
}
