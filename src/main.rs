use std::net::UdpSocket;

#[derive(Debug, Default)]
pub struct DnsHeader {
    pub id: u16,
    pub flags: u16,
    pub num_questions: u16,
    pub num_answers: u16,
    pub num_authorities: u16,
    pub num_additionals: u16,
}

impl DnsHeader {
    pub fn parse(buffer: &[u8]) -> Self {
        Self {
            id: u16::from_be_bytes([buffer[0], buffer[1]]),
            flags: u16::from_be_bytes([buffer[2], buffer[3]]),
            num_questions: u16::from_be_bytes([buffer[4], buffer[5]]),
            num_answers: u16::from_be_bytes([buffer[6], buffer[7]]),
            num_authorities: u16::from_be_bytes([buffer[8], buffer[9]]),
            num_additionals: u16::from_be_bytes([buffer[10], buffer[11]]),
        }
    }

    pub fn to_bytes(&self) -> [u8; 12] {
        let mut bytes = [0u8; 12];
        bytes[0..2].copy_from_slice(&self.id.to_be_bytes());
        bytes[2..4].copy_from_slice(&self.flags.to_be_bytes());
        bytes[4..6].copy_from_slice(&self.num_questions.to_be_bytes());
        bytes[6..8].copy_from_slice(&self.num_answers.to_be_bytes());
        bytes[8..10].copy_from_slice(&self.num_authorities.to_be_bytes());
        bytes[10..12].copy_from_slice(&self.num_additionals.to_be_bytes());
        bytes
    }
}
fn main() -> std::io::Result<()> {
    let socket = UdpSocket::bind("127.0.0.1:2053")?;
    println!("\x1b[32m[NERV-DNS]\x1b[0m Server active on 127.0.0.1:2053");

    let mut buf = [0u8; 512]; // Standard DNS UDP packet limit

    loop {
        let (len, src) = match socket.recv_from(&mut buf) {
            Ok(res) => res,
            Err(e) => {
                eprintln!("Failed to receive packet: {}", e);
                continue;
            }
        };

        let request_data = &buf[..len];
        if request_data.len() < 12 {
            continue; // Malformed packet
        }

        let header = DnsHeader::parse(request_data);
        println!(
            "\x1b[35m[QUERY]\x1b[0m ID: {:#06x} | Questions: {}",
            header.id, header.num_questions
        );

        // Forward packet to upstream (1.1.1.1:53)
        let upstream = UdpSocket::bind("0.0.0.0:0")?;
        upstream.send_to(request_data, "1.1.1.1:53")?;

        let mut upstream_buf = [0u8; 512];
        let (u_len, _) = upstream.recv_from(&mut upstream_buf)?;

        // Send back upstream answer to original client
        socket.send_to(&upstream_buf[..u_len], src)?;
        println!(
            "\x1b[36m[RESOLVED]\x1b[0m Proxy response dispatched to {}",
            src
        );
    }
}
