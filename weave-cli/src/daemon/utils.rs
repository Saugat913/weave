/// Disclaimer: Dont touch this shit at all
/// Trait bound is needed for serialization
/// So god know how it is workable so dont touch it
use rkyv::api::high::{HighSerializer, HighValidator};
use rkyv::bytecheck::CheckBytes;
use rkyv::rancor::Error;
use rkyv::ser::allocator::ArenaHandle;
use rkyv::util::AlignedVec;
use rkyv::{Archive, Deserialize, Serialize};
use std::io;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

pub async fn send<T>(writer: &mut (impl AsyncWrite + Unpin), value: &T) -> io::Result<()>
where
    T: for<'a> Serialize<HighSerializer<AlignedVec, ArenaHandle<'a>, Error>>,
{
    let bytes = rkyv::to_bytes::<Error>(value)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;

    writer.write_u32_le(bytes.len() as u32).await?;
    writer.write_all(&bytes).await?;

    Ok(())
}
pub async fn recv<T>(reader: &mut (impl AsyncRead + Unpin)) -> io::Result<T>
where
    T: Archive,
    T::Archived: for<'a> CheckBytes<HighValidator<'a, Error>>
        + Deserialize<T, rkyv::api::high::HighDeserializer<Error>>,
{
    let len = reader.read_u32_le().await? as usize;
    if len > 10_000 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "too large"));
    }
    let mut buf: AlignedVec<16> = AlignedVec::with_capacity(len);
    unsafe {
        buf.set_len(len);
    }
    reader.read_exact(&mut buf).await?;

    let value = rkyv::from_bytes::<T, Error>(&buf)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;

    Ok(value)
}
