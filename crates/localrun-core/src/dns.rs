use std::io;
use std::time::Duration;

use tokio::net::{lookup_host, UdpSocket};
use tokio::time::{sleep, timeout};

/// The server that knows the names of quick tunnels first. Asking the one of the user too early would make it remember that the
/// name does not exist.
pub const QUICK_TUNNELS: &str = "kevin.ns.cloudflare.com";
const PORT: u16 = 53;
const ANSWER_TIMEOUT: Duration = Duration::from_secs(1);
const RETRY_EVERY: Duration = Duration::from_millis(500);
const QUERY_ID: [u8; 2] = [0x4c, 0x52];

/// Waits until the name exists, or until `limit` when it cannot be known.
pub async fn wait_until_known(host: &str, name_server: &str, limit: Duration) {
    let known = async {
        while !matches!(
            timeout(ANSWER_TIMEOUT, exists(host, name_server)).await,
            Ok(Ok(true))
        ) {
            sleep(RETRY_EVERY).await;
        }
    };
    let _ = timeout(limit, known).await;
}

async fn exists(host: &str, name_server: &str) -> io::Result<bool> {
    let server = lookup_host((name_server, PORT))
        .await?
        .find(|address| address.is_ipv4())
        .ok_or(io::ErrorKind::NotFound)?;
    let socket = UdpSocket::bind("0.0.0.0:0").await?;
    socket.connect(server).await?;
    socket.send(&query(host)).await?;
    let mut answer = [0; 512];
    let length = socket.recv(&mut answer).await?;
    Ok(has_address(&answer[..length]))
}

/// Asks for the IPv4 address of a host.
fn query(host: &str) -> Vec<u8> {
    let mut message = QUERY_ID.to_vec();
    message.extend([0, 0, 0, 1, 0, 0, 0, 0, 0, 0]);
    for label in host.split('.') {
        message.push(label.len() as u8);
        message.extend(label.as_bytes());
    }
    message.extend([0, 0, 1, 0, 1]);
    message
}

/// The code of the answer is zero and it holds at least one record.
fn has_address(answer: &[u8]) -> bool {
    answer.len() >= 12
        && answer[..2] == QUERY_ID
        && answer[3] & 0x0f == 0
        && u16::from_be_bytes([answer[6], answer[7]]) > 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_each_part_of_the_name_with_its_length() {
        let message = query("shop.example.com");
        assert_eq!(
            &message[12..],
            b"\x04shop\x07example\x03com\x00\x00\x01\x00\x01"
        );
    }

    #[test]
    fn needs_an_address_in_the_answer() {
        let answer = |code, records| [0x4c, 0x52, 0x84, code, 0, 1, 0, records, 0, 0, 0, 0];
        assert!(has_address(&answer(0, 2)));
        assert!(!has_address(&answer(0, 0)));
        assert!(!has_address(&answer(3, 0)));
        assert!(!has_address(&[0x4c, 0x52]));
    }
}
