use eframe::egui::{self, Id, RichText};

use crate::{components::selectable_text, db::AsyncState, libs::Pool, model::{SchItem, Schedule, Song}};

pub struct SongsSection {
    state: AsyncState<Result<Vec<Song>, sqlx::Error>>,
}

impl SongsSection {
    pub fn new(pool: &Pool) -> Self {
        let (tx, rx) = tokio::sync::oneshot::channel();

        let pool = pool.clone();

        let state = AsyncState::Loading(rx);
        pool.rt.spawn(async move {
            let result = Song::get_all(pool.db.clone()).await;
            let _ = tx.send(result);
        });
        Self { state }
    }
    pub fn ui(&mut self, ui: &mut egui::Ui, schedule: &mut Schedule) {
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
                    for (i,song) in songs.into_iter().enumerate() {
                        if selectable_text(ui, Id::unique(format!("selectable_song_{}",i)), |ui|{
                            ui.label(song.title());
                        }).double_clicked(){
                            schedule.items_mut().push(SchItem::Song { title: song.title().to_owned(), lyrics: song.lyrics.iter().map(|(t,s)|(*t,s.clone())).collect::<Vec<_>>() });
                            // println!("clicked {}",song.title());
                        }
                        // ui.label(song.title());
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
