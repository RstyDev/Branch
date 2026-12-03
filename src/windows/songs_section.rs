use eframe::egui;

use crate::{
    components::selectable_text,
    db::AsyncState,
    libs::Pool,
    model::{SchItem, Schedule, Song},
};

pub struct SongsSection {
    state: AsyncState<Result<Vec<Song>, sqlx::Error>>,
}

impl SongsSection {
    pub fn new(pool: &Result<Pool, String>) -> Self {
        match pool {
            Ok(pool) => {
                let (tx, rx) = tokio::sync::oneshot::channel();

                let pool = pool.clone();

                let state = AsyncState::Loading(rx);
                pool.rt.spawn(async move {
                    let result = Song::get_all(&pool.db).await;
                    // println!("{:#?}",result);
                    let _ = tx.send(result);
                });
                Self { state }
            }
            Err(_) => Self {
                state: AsyncState::Idle,
            },
        }
    }
    pub fn ui(&mut self, ui: &mut egui::Ui, schedule: &mut Schedule) {
        // println!(
        //     "state: {}",
        //     match &self.state {
        //         AsyncState::Idle => "idle".to_string(),
        //         AsyncState::Loading(_) => "loading".to_string(),
        //         AsyncState::Ready(data) => format!("{:#?}", data),
        //     }
        // );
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
                    for (i, song) in songs.into_iter().enumerate() {
                        if selectable_text(
                            ui,
                            ui.make_persistent_id(("selectable_song_{}", i)),
                            |ui| {
                                ui.label(song.title());
                            },
                        )
                        .on_hover_text("Doble click para agregar")
                        .double_clicked()
                        {
                            schedule.items_mut().push(SchItem::Song {
                                title: song.title().to_owned(),
                                lyrics: song
                                    .order
                                    .iter()
                                    .cloned()
                                    .filter_map(|lyric_type| {
                                        song.lyrics
                                            .get(&lyric_type)
                                            .map(|res| (lyric_type, res.to_owned()))
                                    })
                                    .collect::<Vec<_>>(),
                            });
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
