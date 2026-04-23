// Here in this transport layer this act TCP like but with the help of iroh
pub struct IrohTransportLayer {}

impl IrohTransportLayer {
    pub fn new() -> Self {
       Self {  }
    }

    // pub async fn recv(&self) -> Result<Vec<u8>> {
    //     let mut buf = vec![0u8; 1500];
    //     let n = self.device.recv(&mut buf).await?;
    //     buf.truncate(n);
    //     Ok(buf)
    // }

    // pub async fn send(&self, packet: &[u8]) -> Result<()> {
    //     self.device.send(packet).await?;
    //     Ok(())
    // }
}
