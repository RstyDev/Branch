use std::sync::Arc;

use eframe::egui;

use crate::{
    components::selectable_text, db::AsyncState, libs::Pool, model::{SchItem, Schedule, ScheduleJson, Song}, windows::SongWindow,
};
// #[derive(Clone)]
pub struct SongsSection {
    state: AsyncState<Result<Vec<Song>, sqlx::Error>>,
    pool: Option<Pool>,
}

impl SongsSection {
    pub fn new(pool: &Result<Pool, String>) -> Self {
        match pool {
            Ok(pool) => {
                let (tx, rx) = tokio::sync::oneshot::channel();
                let pool2 = pool.clone();
                let state = AsyncState::Loading(rx);
                pool.rt.spawn(async move {
                    let result = Song::get_all(&pool2.db).await;
                    // println!("{:#?}",result);
                    let _ = tx.send(result);
                });
                Self { state, pool: Some(pool.to_owned()) }
            },
            Err(e) => {
                println!("{}",e);
                Self { state: AsyncState::Idle, pool: None }
            },
        }
        
    }
    pub fn ui(&mut self, ui: &mut egui::Ui, schedule: &mut Schedule, song_window: &mut Option<SongWindow>, json: &ScheduleJson, images: &Vec<(String, Arc<[u8]>)>) {
        match &mut self.state {
            AsyncState::Idle => {
                println!("idle");
            }

            AsyncState::Loading(rx) => {
                println!("loading");
                match rx.try_recv() {
                    Ok(result) => {
                        self.state = AsyncState::Ready(result);
                        *schedule = Schedule::from_json(json, images, &self);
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
                    egui::ScrollArea::vertical()
                        .id_salt("songs_tab_scroll")
                        .show(ui, |ui| {
                            for (i, song) in songs.into_iter().enumerate() {
                                let song_i =  selectable_text(
                                    ui,
                                    ui.make_persistent_id(("selectable_song_{}", i)),
                                    |ui| {
                                        ui.label(song.title());
                                    },
                                )
                                .on_hover_text("Doble click para agregar");
                                if song_i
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
                                if song_i.middle_clicked() && let Some(pool) = &self.pool {

                                    *song_window = Some(SongWindow::from_song(pool.clone(), song.clone()));
                                }
                                // ui.label(song.title());
                            }
                        });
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
        pub fn state(&self) -> &AsyncState<Result<Vec<Song>, sqlx::Error>>{
            &self.state
        }
}
