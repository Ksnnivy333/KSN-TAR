//! Keep Windows media objects in a disposable process. The only data shared
//! with the shell are owned messages and bounded BGRA images over private pipes.
use serde::{Deserialize, Serialize};
use smooth_platform::{image::Pixels, media::{self, Cmd, Player, Track}, util, Post};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::{Arc, mpsc::{channel, Sender, Receiver, RecvTimeoutError}};
use std::time::{Duration, Instant};
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

#[derive(Serialize, Deserialize)]
enum Event {
    Players(Vec<Player>),
    Track(Option<Track>, Cover),
}

#[derive(Serialize, Deserialize)]
enum Cover { None, Same, New(u32, u32) }

fn send(event: Event, pixels: &[u8]) {
    let mut pipe = io::stdout().lock();
    if serde_json::to_writer(&mut pipe, &event).is_err()
        || pipe.write_all(b"\n").is_err()
        || pipe.write_all(pixels).is_err()
        || pipe.flush().is_err()
    {
        std::process::exit(0);
    }
}

pub fn run(generation: u32) {
    let previous = std::sync::Mutex::new(None::<Arc<Pixels>>);
    let tx = media::start_with_exit(Arc::new(move |track| {
        let current = track.as_ref().and_then(|t| t.cover.clone());
        let mut last = previous.lock().unwrap();
        let (cover, bytes) = match current.as_ref() {
            None => (Cover::None, &[][..]),
            Some(p) if last.as_ref().is_some_and(|old| Arc::ptr_eq(old, p)) => (Cover::Same, &[][..]),
            Some(p) => (Cover::New(p.w, p.h), p.bgra.as_slice()),
        };
        send(Event::Track(track, cover), bytes);
        *last = current;
    }), Arc::new(|players| send(Event::Players(players), &[])), generation, || std::process::exit(1));
    // EOF also ends the worker if the shell is terminated unexpectedly.
    for line in io::stdin().lock().lines().map_while(Result::ok) {
        let Ok(cmd) = serde_json::from_str(&line) else { break };
        if tx.send(cmd).is_err() { break; }
    }
}

fn read_cover(pipe: &mut impl Read, cover: Cover, previous: Option<Arc<Pixels>>) -> io::Result<Option<Arc<Pixels>>> {
    match cover {
        Cover::None => Ok(None),
        Cover::Same => Ok(previous),
        Cover::New(w @ 1..=400, h @ 1..=400) => {
            let mut bgra = vec![0; (w*h*4) as usize];
            pipe.read_exact(&mut bgra)?;
            Ok(Some(Arc::new(Pixels { w,h,bgra })))
        }
        _ => Err(io::ErrorKind::InvalidData.into()),
    }
}

fn receive(mut pipe: impl BufRead, post: &Post<Option<Track>>, players: &Post<Vec<Player>>) -> io::Result<()> {
    let mut cover = None;
    loop {
        let mut line = Vec::new();
        pipe.by_ref().take(1 << 20).read_until(b'\n', &mut line)?;
        if line.last() != Some(&b'\n') { return Err(io::ErrorKind::UnexpectedEof.into()); }
        match serde_json::from_slice(&line)? {
            Event::Players(list) => players(list),
            Event::Track(mut track, change) => {
                cover = read_cover(&mut pipe, change, cover)?;
                if let Some(t) = &mut track { t.cover = cover.clone(); }
                post(track);
            }
        }
    }
}

fn supervise(rx: Receiver<Cmd>, post: Post<Option<Track>>, players: Post<Vec<Player>>) {
    let Ok(exe) = std::env::current_exe() else { return };
    let mut delay = 1;
    for generation in 1..=u32::MAX {
        let start = Instant::now();
        if let Ok(mut child) = Command::new(&exe)
            .arg("--media-worker").arg(generation.to_string())
            .creation_flags(CREATE_NO_WINDOW.0)
            .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn()
        {
            let mut input = child.stdin.take().unwrap();
            let output = child.stdout.take().unwrap();
            let disconnected = std::thread::scope(|scope| {
                let reader = scope.spawn(|| receive(BufReader::new(output), &post, &players));
                let mut disconnected = false;
                while !reader.is_finished() {
                    match rx.recv_timeout(Duration::from_millis(500)) {
                        Ok(cmd) => {
                            if serde_json::to_writer(&mut input, &cmd).is_err() || input.write_all(b"\n").is_err() { break; }
                        }
                        Err(RecvTimeoutError::Disconnected) => { disconnected = true; break; }
                        Err(RecvTimeoutError::Timeout) => (),
                    }
                }
                drop(input);
                let _ = child.kill();
                let _ = child.wait();
                disconnected
            });
            if disconnected { return; }
        }
        post(None);
        players(Vec::new());
        if start.elapsed() >= Duration::from_secs(60) { delay = 1; }
        // Never replay presses intended for a session that just disappeared.
        let until = Instant::now() + Duration::from_secs(delay);
        while Instant::now() < until {
            if let Err(RecvTimeoutError::Disconnected) = rx.recv_timeout(until.saturating_duration_since(Instant::now())) { return; }
        }
        delay = (delay * 2).min(60);
    }
}

pub fn start(post: Post<Option<Track>>, players: Post<Vec<Player>>) -> Sender<Cmd> {
    let (tx,rx) = channel();
    util::thread("media supervisor", move || supervise(rx, post, players));
    tx
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_cover_and_reuse() {
        let mut bytes = &[1,2,3,4][..];
        let a = read_cover(&mut bytes, Cover::New(1,1), None).unwrap().unwrap();
        let b = read_cover(&mut bytes, Cover::Same, Some(a.clone())).unwrap().unwrap();
        assert!(Arc::ptr_eq(&a,&b));
        assert!(read_cover(&mut bytes, Cover::New(400,400), None).is_err());
        assert!(read_cover(&mut bytes, Cover::New(u32::MAX,400), None).is_err());
    }
    #[test]
    fn transport_commands_round_trip() {
        for c in [Cmd::Preview(1<<32, media::Button::Next), Cmd::Seek(1.25), Cmd::Toggle, Cmd::Shuffle, Cmd::Repeat] {
            assert_eq!(serde_json::from_slice::<Cmd>(&serde_json::to_vec(&c).unwrap()).unwrap(), c);
        }
    }
}
