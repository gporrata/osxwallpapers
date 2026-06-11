use anyhow::{Context, Result};
use reqwest::Client;
use std::path::PathBuf;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::mpsc;
use tokio::time::sleep;

use crate::{config, menubar, providers, wallpaper};

pub async fn run() -> Result<()> {
    let client = Client::new();
    let (tx, mut rx) = mpsc::unbounded_channel::<menubar::Event>();
    let _menu = menubar::spawn(tx.clone());
    let listener = control_listener()?;
    let mut current_wallpaper: Option<PathBuf> = None;

    loop {
        let cfg = config::load()?;

        if !cfg.terms.is_empty() && wallpaper::pool_is_empty() {
            println!("Wallpaper pool empty; downloading from providers...");
            providers::download_all(&client, &cfg).await?;
        }

        match wallpaper::set_random_across_desktops() {
            Err(e) => eprintln!("{e}"),
            Ok(assigned) => {
                if let Some(last) = assigned.last() {
                    println!("Wallpaper set: {}", last.display());
                    current_wallpaper = Some(last.clone());
                }

                if !cfg.terms.is_empty() {
                    let client2 = client.clone();
                    let cfg2 = cfg.clone();
                    tokio::spawn(async move {
                        if let Err(e) = providers::download_all(&client2, &cfg2).await {
                            eprintln!("Background download error: {e}");
                        }
                    });
                }
            }
        }

        loop {
            let cfg = config::load()?;
            tokio::select! {
                _ = sleep(Duration::from_secs(cfg.frequency_secs)) => break,
                Ok((mut stream, _)) = listener.accept() => {
                    if let Some(event) = read_event(&mut stream).await {
                        let response = handle_event(event, &mut current_wallpaper).await;
                        let _ = stream.write_all(response.as_bytes()).await;
                        if matches!(event, menubar::Event::Next | menubar::Event::DeleteNext) {
                            break;
                        }
                    }
                }
                Some(event) = rx.recv() => {
                    let _ = handle_event(event, &mut current_wallpaper).await;
                    if matches!(event, menubar::Event::Next | menubar::Event::DeleteNext) {
                        break;
                    }
                }
            }
        }
    }
}

pub async fn send_event(event: menubar::Event) -> Result<()> {
    let path = config::socket_path()?;
    let mut stream = UnixStream::connect(&path)
        .await
        .with_context(|| format!("daemon is not running at {}", path.display()))?;
    stream.write_all(event.as_wire().as_bytes()).await?;
    stream.shutdown().await?;

    let mut response = String::new();
    stream.read_to_string(&mut response).await?;
    if !response.trim().is_empty() {
        println!("{}", response.trim());
    }

    Ok(())
}

async fn handle_event(event: menubar::Event, current_wallpaper: &mut Option<PathBuf>) -> String {
    match event {
        menubar::Event::Next => "Rotating wallpaper.\n".into(),
        menubar::Event::DeleteNext => match wallpaper::delete_active_or_last_wallpaper() {
            Ok(Some(path)) => {
                *current_wallpaper = None;
                format!("Deleted wallpaper: {}\n", path.display())
            }
            Ok(None) => "No current wallpaper to delete.\n".into(),
            Err(e) => format!("Failed to delete wallpaper: {e}\n"),
        },
        menubar::Event::Info => match wallpaper::show_current_info_dialog() {
            Ok(()) => "Info displayed.\n".into(),
            Err(e) => format!("Failed to show wallpaper info: {e}\n"),
        },
        menubar::Event::Quit => {
            println!("Quit requested.");
            std::process::exit(0);
        }
    }
}

fn control_listener() -> Result<UnixListener> {
    let path = config::socket_path()?;
    if path.exists() {
        std::fs::remove_file(&path)?;
    }
    UnixListener::bind(&path).with_context(|| format!("failed to bind {}", path.display()))
}

async fn read_event(stream: &mut UnixStream) -> Option<menubar::Event> {
    let mut buf = String::new();
    if stream.read_to_string(&mut buf).await.is_ok() {
        menubar::Event::from_wire(&buf)
    } else {
        None
    }
}
