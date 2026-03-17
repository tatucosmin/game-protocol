use shared::network::packet::{
    Packet, PacketHeader,
    errors::PacketError,
    types::{ClientPacketType, ServerPacketType},
};
use tokio::{io::AsyncWriteExt, net::TcpStream};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut stream = TcpStream::connect("127.0.0.1:1337").await?;

    let packet = Packet {
        header: PacketHeader {
            version: 1,
            len: 0,
            kind: ClientPacketType::Connect,
        },
        payload: vec![],
    };

    loop {
        stream.write_all(&packet.to_bytes()).await?;
        let res: Result<Packet<ServerPacketType>, PacketError> =
            Packet::from_reader(&mut stream).await;
        println!("Received response: {:?}", res);
    }
}
