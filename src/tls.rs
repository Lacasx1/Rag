use anyhow::Result;
use log::info;
use std::fs;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::Mutex;
use tokio::time::{sleep, timeout, Duration};

const HCR_BACKEND_CONNECT_TIMEOUT: Duration = Duration::from_secs(3);
const HCR_BACKEND_RETRY_DELAY: Duration = Duration::from_millis(500);
const HCR_BACKEND_RETRIES: usize = 20;
const HCR_DEFAULT_BACKEND_PORT: u16 = 8880;
const HCR_PORT_FILE: &str = "/opt/mpro/hcr.port";

/// Handle TLS connections - passthrough to backend.
pub async fn handle_tls(socket: TcpStream) -> Result<()> {
    info!("TLS detectado - passthrough para backend...");
    socket.set_nodelay(true)?;

    // Tentar SSH primeiro (Porta 22).
    match TcpStream::connect("127.0.0.1:22").await {
        Ok(remote) => {
            remote.set_nodelay(true)?;
            info!("TLS -> SSH:22 conectado");
            let (cr, cw) = socket.into_split();
            let (sr, sw) = remote.into_split();
            let cr = Arc::new(Mutex::new(cr));
            let cw = Arc::new(Mutex::new(cw));
            let sr = Arc::new(Mutex::new(sr));
            let sw = Arc::new(Mutex::new(sw));
            tokio::try_join!(transfer_data(cr, sw), transfer_data(sr, cw))?;
            Ok(())
        }
        Err(_) => {
            // Se SSH falhar, tentar VPN (Porta 1194).
            match TcpStream::connect("127.0.0.1:1194").await {
                Ok(remote) => {
                    remote.set_nodelay(true)?;
                    info!("TLS -> VPN:1194 conectado");
                    let (cr, cw) = socket.into_split();
                    let (sr, sw) = remote.into_split();
                    let cr = Arc::new(Mutex::new(cr));
                    let cw = Arc::new(Mutex::new(cw));
                    let sr = Arc::new(Mutex::new(sr));
                    let sw = Arc::new(Mutex::new(sw));
                    tokio::try_join!(transfer_data(cr, sw), transfer_data(sr, cw))?;
                    Ok(())
                }
                Err(e) => {
                    info!("Falha no passthrough TLS: {}", e);
                    Err(e.into())
                }
            }
        }
    }
}

/// Encaminha o fluxo HCR intacto ao servidor oficial HCR em transporte plain.
pub async fn handle_hcr(mut socket: TcpStream) -> Result<()> {
    crate::relay::tune_hcr_stream(&socket);
    let backend_addr = hcr_backend_addr();
    let mut hcr = connect_hcr_backend(&backend_addr).await?;
    crate::relay::tune_hcr_stream(&hcr);
    info!("HCR multiprotocolo -> servidor oficial {backend_addr}");
    crate::relay::copy_bidirectional(&mut socket, &mut hcr).await?;
    Ok(())
}

fn hcr_backend_addr() -> String {
    let port = fs::read_to_string(HCR_PORT_FILE)
        .ok()
        .and_then(|value| value.trim().parse::<u16>().ok())
        .filter(|port| *port > 0)
        .unwrap_or(HCR_DEFAULT_BACKEND_PORT);
    format!("127.0.0.1:{port}")
}

async fn connect_hcr_backend(backend_addr: &str) -> Result<TcpStream> {
    let mut last_error = None;
    for attempt in 0..HCR_BACKEND_RETRIES {
        match timeout(
            HCR_BACKEND_CONNECT_TIMEOUT,
            TcpStream::connect(backend_addr),
        )
        .await
        {
            Ok(Ok(stream)) => return Ok(stream),
            Ok(Err(error)) => last_error = Some(error.to_string()),
            Err(_) => last_error = Some("timeout conectando ao backend HCR".to_string()),
        }
        if attempt + 1 < HCR_BACKEND_RETRIES {
            sleep(HCR_BACKEND_RETRY_DELAY).await;
        }
    }
    Err(anyhow::anyhow!(
        "servidor HCR indisponível em {backend_addr} após {HCR_BACKEND_RETRIES} tentativas: {}",
        last_error.unwrap_or_else(|| "erro desconhecido".to_string())
    ))
}

async fn transfer_data(
    read_stream: Arc<Mutex<tokio::net::tcp::OwnedReadHalf>>,
    write_stream: Arc<Mutex<tokio::net::tcp::OwnedWriteHalf>>,
) -> Result<()> {
    let mut buffer = [0; 32768];
    loop {
        let bytes_read = {
            let mut read_guard = read_stream.lock().await;
            read_guard.read(&mut buffer).await?
        };
        if bytes_read == 0 {
            break;
        }
        let mut write_guard = write_stream.lock().await;
        write_guard.write_all(&buffer[..bytes_read]).await?;
    }
    Ok(())
}
