use std::net::Ipv4Addr;

use anyhow::Result;
use tun_rs::{AsyncDevice, DeviceBuilder};

pub struct TunNetworkLayer {
    assigned_ip: u32,
    device: AsyncDevice,
}

impl TunNetworkLayer {
    pub fn new(ip: u32) -> Self {
        let dev = DeviceBuilder::new()
            .ipv4(Ipv4Addr::from(ip.to_be_bytes()), 24, None)
            .build_async()
            .unwrap();

        Self {
            assigned_ip: ip,
            device: dev,
        }
    }

    pub async fn recv(&self) -> Result<Vec<u8>> {
        let mut buf = vec![0u8; 1500];
        let n = self.device.recv(&mut buf).await?;
        buf.truncate(n);
        Ok(buf)
    }

    pub async fn send(&self, packet: &[u8]) -> Result<()> {
        self.device.send(packet).await?;
        Ok(())
    }

    pub fn extract_dst_ip(packet: &[u8]) -> Ipv4Addr {
        let bytes = &packet[16..20];
        Ipv4Addr::new(bytes[0], bytes[1], bytes[2], bytes[3])
    }

    pub fn extract_src_ip(packet: &[u8]) -> Ipv4Addr {
        let bytes = &packet[12..16];
        Ipv4Addr::new(bytes[0], bytes[1], bytes[2], bytes[3])
    }
}
