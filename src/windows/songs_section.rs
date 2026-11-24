use eframe::egui::{self, Color32, RichText};
use sqlx::Sqlite;
use tokio::{sync::oneshot::Receiver, task::JoinHandle};

use crate::{db::AsyncState, libs::Pool, model::Song};

pub struct SongsSection {
    // songs_task: JoinHandle<Result<Vec<Song>, sqlx::Error>>,
    state: AsyncState<Result<Vec<Song>, sqlx::Error>>,
    selected: usize,
}

impl SongsSection {
    pub fn new(pool: &Pool) -> Self {
        let (tx, rx) = tokio::sync::oneshot::channel();

        let pool = pool.clone();
        // let ctx = ctx.clone();

        // tokio::spawn(async move {
        //     let result = Song::get_all(&pool).await;

        //     let _ = tx.send(result);

        //     // ctx.request_repaint();
        // });

        let state = AsyncState::Loading(rx);
        pool.rt.spawn(async move {
            let result = Song::get_all(pool.db.clone()).await;
            let _ = tx.send(result);

            // ctx.request_repaint();
        });
        // let songs_task = tokio::spawn({
        //     let db = db.clone();

        //     async move {
        //         Song::get_all(&db).await
        //     }
        // });
        Self { selected: 0, state }
    }
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        match &mut self.state {
            AsyncState::Idle => {
                println!("idle");
            }

            AsyncState::Loading(rx) => {
                println!("loading");
                match rx.try_recv() {
                    Ok(result) => {
                        self.state = AsyncState::Ready(result);
                        println!("received");
                        ui.request_repaint();
                    }

                    Err(tokio::sync::oneshot::error::TryRecvError::Empty) => {
                        println!("receiving");
                        ui.spinner();
                        ui.label("Loading...");
                    }

                    Err(tokio::sync::oneshot::error::TryRecvError::Closed) => {
                        println!("couldn't receive");
                        ui.label("Task failed");
                    }
                }
            }
            AsyncState::Ready(result) => match result {
                Ok(songs) => {
                    for song in songs {
                        ui.label(song.title());
                    }
                }

                Err(error) => {
                    ui.label(format!("Error: {error}"));
                }
            },
        }
        // ui.label(
        //     RichText::new("SONGS SECTION")
        //         .background_color(Color32::RED)
        //         .size(30.0),
        // );
    }
}
