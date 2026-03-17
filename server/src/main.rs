use tokio::{io::AsyncWriteExt, net::TcpListener};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:1337").await.unwrap();

    loop {
        match listener.accept().await {
            Ok((mut stream, _)) => {
                tokio::spawn(async move { handle_client(&mut stream).await });
            }
            Err(_) => {
                break;
            }
        }
    }

    Ok(())
}

async fn handle_client(stream: &mut tokio::net::TcpStream) {
    let mut counter = 0;
    loop {
        counter += 1;
        println!("{counter}");
        let packet: Result<Packet<ClientPacketType>, PacketError> =
            Packet::from_reader(stream).await;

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

                let _ = stream.write_all(&response.to_bytes()).await;

                println!("{:?}\nsending: {:?}", p, response.to_bytes())
            }
            Err(e) => {
                eprintln!("{:?}", e);
                break;
            }
        }
    }
}
