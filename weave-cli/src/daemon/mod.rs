mod protocol;
mod utils;

use interprocess::local_socket::tokio::prelude::*;
use interprocess::local_socket::{GenericNamespaced, ListenerOptions};
use protocol::{Request, Response};
use std::io;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio::sync::broadcast::{self, Sender};
use tokio::time::timeout;

use crate::daemon::utils::{recv, send};
pub struct Daemon {
    sender: Sender<bool>,
    name: String,
}

impl Daemon {
    pub fn new(name: &str) -> Self {
        let (tx, _) = broadcast::channel::<bool>(1);
        Self {
            sender: tx,
            name: name.to_string(),
        }
    }

    async fn handle_conn(tx: Sender<bool>, conn: LocalSocketStream) -> io::Result<()> {
        let (mut reader, mut writer) = conn.split();
        let req = timeout(Duration::from_secs(5), recv(&mut reader)).await??;

        let resp = match req {
            Request::Shutdown => {
                let _ = tx.send(true);
                Response::Ok
            }
            Request::Status => Response::Status { running: true },
            Request::Ping => Response::Pong,
        };

        send(&mut writer, &resp).await?;

        Ok(())
    }

    async fn ipc_service(&mut self) -> io::Result<()> {
        let socket_name = format!("{}", &self.name);
        let name = socket_name.clone().to_ns_name::<GenericNamespaced>()?;

        let listener = match ListenerOptions::new().name(name).create_tokio() {
            Err(e) if e.kind() == io::ErrorKind::AddrInUse => {
                eprintln!(
                    "Error: could not start server because the socket file is \
                     occupied. Please check if {} is in use by another \
                     process and try again.",
                    &socket_name
                );
                return Err(e.into());
            }
            x => x?,
        };

        eprintln!("IPC server started at {}", socket_name);
        let mut cancellation = self.sender.subscribe();
        let cancellation_hanlder = self.sender.clone();

        let sem = Arc::new(Semaphore::new(100));
        loop {
            tokio::select! {
                _ = cancellation.recv() => {
                    eprintln!("Shutdown signal received. Closing connections...");
                    break;
                }
                conn = listener.accept() => {
                    let permit = sem.clone().acquire_owned().await.unwrap();
                    match conn {
                        Ok(conn) => {
                            let cancellation_hanlder= cancellation_hanlder.clone();
                            tokio::spawn(async move {
                                let _permit = permit;
                                if let Err(e) = Self::handle_conn(cancellation_hanlder,conn).await {
                                    eprintln!("Error while handling connection: {}", e);
                                }
                            });
                        }
                        Err(e) => {
                            eprintln!("Accept error: {}", e);
                        }
                    }
                }
            }
        }
        drop(listener);
        eprintln!("IPC server stopped");
        Ok(())
    }

    pub async fn start(&mut self) -> io::Result<()> {
        self.ipc_service().await?;
        Ok(())
    }

    pub async fn stop(&self) -> io::Result<()> {
        let mut conn =
            LocalSocketStream::connect(self.name.clone().to_ns_name::<GenericNamespaced>()?)
                .await?;
        send(&mut conn, &Request::Shutdown).await?;
        let resp: Response = recv(&mut conn).await?;
        match resp {
            Response::Error(msg) => {
                println!("[Error]: {}", msg);
            }
            Response::Ok => {
                println!("Successfully stopped");
            }
            _ => {}
        }
        Ok(())
    }

    pub async fn status(&self) -> io::Result<()> {
        let name = self.name.clone().to_ns_name::<GenericNamespaced>()?;
        let mut is_running = false;

        if let Ok(mut conn) = LocalSocketStream::connect(name).await {
            send(&mut conn, &Request::Status).await?;
            if let Ok(Response::Status { running }) = recv::<Response>(&mut conn).await {
                is_running = running;
            }
        }

        if is_running {
            println!("Daemon is running");
        } else {
            println!("Daemon is not running");
        }
        Ok(())
    }
}
