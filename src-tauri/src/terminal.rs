use super::{err, App, R};
use ease_core::{Frame, Pty};
use std::collections::{hash_map::Entry, VecDeque};
use tauri::{
    ipc::{Channel, InvokeResponseBody},
    State,
};
use tokio::{
    sync::mpsc,
    time::{timeout, Duration},
};

const WINDOW: usize = 256 * 1024;
const CHUNK: usize = 32 * 1024;
const FRAME_LIMIT: usize = 128;

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    Text(String),
    Size(u32, u32),
}
pub enum Input {
    Write(u64, Action),
    Ack(u32),
}

// A frame starts with a little-endian sequence number. A header alone means EOF.
#[derive(Default)]
struct Window {
    sent: u32,
    acknowledged: u32,
    sizes: VecDeque<usize>,
    bytes: usize,
}
impl Window {
    fn writable(&self) -> bool {
        self.bytes + CHUNK <= WINDOW && self.sizes.len() < FRAME_LIMIT
    }
    fn frame(&mut self, chunk: &[u8]) -> Vec<u8> {
        self.sent += 1;
        self.sizes.push_back(chunk.len());
        self.bytes += chunk.len();
        [self.sent.to_le_bytes().as_slice(), chunk].concat()
    }
    fn ack(&mut self, seq: u32) -> bool {
        if seq > self.sent {
            return false;
        }
        while self.acknowledged < seq {
            self.bytes -= self.sizes.pop_front().unwrap();
            self.acknowledged += 1;
        }
        true
    }
}

#[tauri::command]
pub async fn terminal(
    state: State<'_, App>,
    id: String,
    tab: String,
    cols: u32,
    rows: u32,
    output: Channel,
) -> R<()> {
    let a = state.get(&id)?;
    let term = timeout(Duration::from_secs(12), a.ssh.shell(cols, rows))
        .await
        .map_err(|_| "终端建立超时")?
        .map_err(err)?;
    let (tx, rx) = mpsc::channel(128);
    match a.terms.lock().map_err(err)?.entry(tab) {
        Entry::Occupied(_) => return Err("终端标识重复".into()),
        Entry::Vacant(slot) => {
            slot.insert(tx);
        }
    }
    tokio::spawn(pump(term, rx, output));
    Ok(())
}

async fn pump(mut term: Pty, mut rx: mpsc::Receiver<Input>, output: Channel) {
    let mut window = Window::default();
    let mut pending: VecDeque<Vec<u8>> = VecDeque::new();
    let mut expected = 1;
    while !rx.is_closed() {
        if window.writable() {
            if let Some(bytes) = pending.pop_front() {
                if output
                    .send(InvokeResponseBody::Raw(window.frame(&bytes)))
                    .is_err()
                {
                    break;
                }
                continue;
            }
        }
        // Keep servicing input, resize and close even when the renderer is behind.
        tokio::select! {
            input = rx.recv() => match input {
                Some(Input::Ack(n)) => if !window.ack(n) {break},
                Some(Input::Write(n, action)) => {
                    if n < expected {continue}
                    if n != expected {break}
                    expected += 1;
                    let result = match action {
                        Action::Text(s) => term.data_bytes(s.into_bytes()).await,
                        Action::Size(w, h) => term.window_change(w, h, 0, 0).await,
                    };
                    if result.is_err() { break }
                }
                None => break,
            },
            msg = term.wait(), if window.writable() => match msg {
                Some(Frame::Data{data} | Frame::ExtendedData{data,..}) => {
                    pending.extend(data.chunks(CHUNK).map(<[u8]>::to_vec));
                },
                None | Some(Frame::Eof | Frame::Close | Frame::Failure) => break,
                _ => (),
            }
        }
    }
    let _ = output.send(InvokeResponseBody::Raw(
        (window.sent + 1).to_le_bytes().to_vec(),
    ));
    let _ = term.close().await;
}

#[tauri::command]
pub fn close_terminal(state: State<App>, id: String, tab: String) -> R<()> {
    state.get(&id)?.terms.lock().map_err(err)?.remove(&tab);
    Ok(())
}
async fn dispatch(state: State<'_, App>, id: String, tab: String, msg: Input) -> R<()> {
    let tx = state
        .get(&id)?
        .terms
        .lock()
        .map_err(err)?
        .get(&tab)
        .cloned()
        .ok_or("终端已关闭")?;
    tx.send(msg).await.map_err(|_| "终端已关闭".into())
}
#[tauri::command]
pub async fn input(
    state: State<'_, App>,
    id: String,
    tab: String,
    seq: u64,
    action: Action,
) -> R<()> {
    dispatch(state, id, tab, Input::Write(seq, action)).await
}
#[tauri::command]
pub async fn ack(state: State<'_, App>, id: String, tab: String, seq: u32) -> R<()> {
    dispatch(state, id, tab, Input::Ack(seq)).await
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    #[ignore = "run via tests/loopback.py"]
    async fn terminal_roundtrip() {
        use std::{env::var, path::PathBuf};
        timeout(Duration::from_secs(30), async {
            let ssh = ease_core::Session::login(
                "127.0.0.1",
                var("EASE_RAW_PORT").unwrap().parse().unwrap(),
                "demo",
                var("EASE_FP").unwrap(),
                var("EASE_PASSWORD").unwrap(),
                None,
            )
            .await
            .unwrap();
            let term = ssh.shell(100, 30).await.unwrap();
            let (tx, rx) = mpsc::channel(128);
            let (capture, mut output) = mpsc::unbounded_channel();
            let chan = Channel::new(move |body| {
                let InvokeResponseBody::Raw(bytes) = body else {
                    panic!("expected binary output")
                };
                capture.send(bytes).unwrap();
                Ok(())
            });
            let pump_task = tokio::spawn(pump(term, rx, chan));
            assert_eq!(&output.recv().await.unwrap()[4..], b"ready|");
            // The terminal must stay usable on a server with SFTP disabled.
            assert!(ssh.sftp().await.is_err());
            tx.send(Input::Write(1, Action::Text("中文".into())))
                .await
                .unwrap();
            tx.send(Input::Write(1, Action::Text("duplicate".into())))
                .await
                .unwrap();
            tx.send(Input::Write(2, Action::Size(88, 24)))
                .await
                .unwrap();
            let mut got = Vec::new();
            while !got.ends_with(b"88x24|") {
                got.extend_from_slice(&output.recv().await.unwrap()[4..]);
            }
            assert_eq!(got, "中文88x24|".as_bytes());
            tx.send(Input::Write(3, Action::Text("burst".into())))
                .await
                .unwrap();
            let mut total = 0;
            let mut last = 0;
            while total < WINDOW - CHUNK {
                let frame = output.recv().await.unwrap();
                last = u32::from_le_bytes(frame[..4].try_into().unwrap());
                total += frame.len() - 4;
            }
            // Intentionally delay all ACKs until the fixture receives Ctrl+C.
            tx.send(Input::Write(4, Action::Text("\x03".into())))
                .await
                .unwrap();
            let flag = PathBuf::from(var("EASE_TMP").unwrap()).join("interrupted");
            while !flag.exists() {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            tx.send(Input::Ack(last)).await.unwrap();
            let mut tail = Vec::new();
            while !tail.ends_with(b"interrupted|") {
                let bytes = output.recv().await.unwrap();
                last += 1;
                assert_eq!(bytes[..4], last.to_le_bytes());
                tail.extend_from_slice(&bytes[4..]);
                tx.send(Input::Ack(last)).await.unwrap();
            }
            assert_eq!(total + tail.len(), 384 * 1024 + b"interrupted|".len());
            drop(tx);
            pump_task.await.unwrap();
            ssh.disconnect().await.unwrap();
        })
        .await
        .expect("terminal round trip timed out");
    }
    #[test]
    fn output_is_bounded_and_ack_is_cumulative() {
        let mut w = Window::default();
        while w.writable() {
            w.frame(&vec![0; CHUNK]);
        }
        assert_eq!(w.bytes, WINDOW);
        assert!(!w.ack(w.sent + 1));
        assert_eq!(w.bytes, WINDOW);
        assert!(w.ack(3) && w.ack(2));
        assert_eq!(w.bytes, WINDOW - 3 * CHUNK);
        assert!(w.writable());
        assert!(w.ack(w.sent));
        assert_eq!(w.bytes, 0);
        for _ in 0..FRAME_LIMIT {
            w.frame(&[42]);
        }
        assert!(!w.writable());
    }
}
