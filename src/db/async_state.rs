use tokio::sync::oneshot;

pub enum AsyncState<T> {
    Idle,
    Loading(oneshot::Receiver<T>),
    Ready(T),
}

pub enum AsyncStateNRec<T> {
    Idle,
    Loading,
    Ready(T),
}