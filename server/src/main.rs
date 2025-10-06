use log::{info, trace};
use renet::{ClientId, ConnectionConfig, RenetServer, ServerEvent};
use renet_netcode::{NetcodeClientTransport, NetcodeServerTransport, ServerAuthentication, ServerConfig, NETCODE_USER_DATA_BYTES};
use std::collections::HashMap;
use std::net::{SocketAddr, UdpSocket};
use std::time::{Duration, Instant, SystemTime};
use libs::game_state::GameState;

pub const PROTOCOL_ID: u64 = 1208;

fn name_from_user_data(user_data: &[u8; NETCODE_USER_DATA_BYTES]) -> String {
    let mut buffer = [0u8; 8];
    buffer.copy_from_slice(&user_data[0..8]);
    let mut len = u64::from_le_bytes(buffer) as usize;
    len = len.min(NETCODE_USER_DATA_BYTES - 8);
    let data = user_data[8..len + 8].to_vec();
    String::from_utf8(data).unwrap()
}

fn main() {
    env_logger::init();
    let server_addr: SocketAddr = "127.0.0.1:5000".parse().unwrap();
    server(server_addr);
}

fn server(public_addr: SocketAddr)
{
    let mut server: RenetServer = RenetServer::new(
        ConnectionConfig::default()
    );

    let current_time = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap();
    let server_config = ServerConfig {
        current_time,
        max_clients: 2,
        protocol_id: PROTOCOL_ID,
        public_addresses: vec![public_addr],
        authentication: ServerAuthentication::Unsecure
    };
    let socket: UdpSocket = UdpSocket::bind(public_addr).unwrap();
    let mut transport = NetcodeServerTransport::new(server_config, socket).unwrap();
    let mut usernames: HashMap<ClientId, String> = HashMap::new();

    let mut game_state = GameState::default();
    let mut last_updated = Instant::now();
    loop {
        let now = Instant::now();
        server.update(now - last_updated);
        last_updated = now;
        while let Some(event) = server.get_event() {
            match event {
                ServerEvent::ClientConnected { client_id } => {
                    info!("Client connected");
                },
                ServerEvent::ClientDisconnected { client_id, reason } => {
                    info!("Client disconnected");
                },
            }
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}
