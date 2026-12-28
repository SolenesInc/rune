//! What `Player` says about a clip whose bytes come late, with the real AVPlayer reading from an
//! HTTP server that holds back everything past a gate. No window, no AppKit, no GPU.

mod common;

#[cfg(not(target_os = "macos"))]
fn main() {
    let _ = common::should_run_test("fork_slow_link_macos", false);
}

#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
fn main() {
    use rune_media_av::video::{Clock, enable_playback};
    use rune_media_av::{Player, PlayerState};
    use std::ffi::c_void;
    use std::io::{BufRead, BufReader, Write};
    use std::net::{TcpListener, TcpStream};
    use std::sync::{Arc, Condvar, Mutex};
    use std::time::Duration;

    if !common::should_run_test("fork_slow_link_macos", true) {
        return;
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        static kCFRunLoopDefaultMode: *const c_void;
        fn CFRunLoopRunInMode(mode: *const c_void, seconds: f64, return_after_source_handled: u8) -> i32;
    }

    /// One second each, of four pictures.
    const GROUPS: usize = 40;
    /// Kept far apart in the file, so AVPlayer has to ask for a far one by its own range.
    const APART: usize = 100_000;
    /// How long the player waits for a picture it has the bytes for.
    const SEEK_PATIENCE: Duration = Duration::from_secs(2);

    /// `rgbw.mp4`'s one second, `GROUPS` times over, and where each second's bytes start.
    fn long_clip() -> (Vec<u8>, Vec<usize>) {
        let short = include_bytes!("../../rune/tests/fixtures/rgbw.mp4");
        let boxed = |name: &[u8; 4], body: &[u8]| {
            let mut out = u32::try_from(body.len() + 8).unwrap().to_be_bytes().to_vec();
            out.extend_from_slice(name);
            out.extend_from_slice(body);
            out
        };
        let words = |words: &[u32]| words.iter().flat_map(|w| w.to_be_bytes()).collect::<Vec<u8>>();
        let word = |b: &[u8], at: usize| u32::from_be_bytes(b[at..at + 4].try_into().unwrap());
        let children = |body: &[u8]| {
            let (mut at, mut found) = (0, Vec::new());
            while at < body.len() {
                let size = word(body, at) as usize;
                found.push((<[u8; 4]>::try_from(&body[at + 4..at + 8]).unwrap(), body[at + 8..at + size].to_vec()));
                at += size;
            }
            found
        };
        let many = GROUPS as u32;
        let sizes = [0x29c, 0x19, 0x28, 0x22];
        let build = |chunks: &[u32]| {
            fn rebuild(
                body: &[u8],
                children: &dyn Fn(&[u8]) -> Vec<([u8; 4], Vec<u8>)>,
                boxed: &dyn Fn(&[u8; 4], &[u8]) -> Vec<u8>,
                leaf: &dyn Fn(&[u8; 4], &mut Vec<u8>),
            ) -> Vec<u8> {
                let mut out = Vec::new();
                for (name, mut body) in children(body) {
                    if matches!(&name, b"trak" | b"mdia" | b"minf" | b"stbl" | b"edts") {
                        body = rebuild(&body, children, boxed, leaf);
                    } else {
                        leaf(&name, &mut body);
                    }
                    out.extend(boxed(&name, &body));
                }
                out
            }
            let lengthen = |body: &mut Vec<u8>, at: usize| {
                let longer = word(body, at) * many;
                body[at..at + 4].copy_from_slice(&longer.to_be_bytes());
            };
            let leaf = |name: &[u8; 4], body: &mut Vec<u8>| match name {
                b"mvhd" | b"mdhd" => lengthen(body, 16),
                b"tkhd" => lengthen(body, 20),
                b"elst" => lengthen(body, 8),
                b"stts" => *body = words(&[0, 1, 4 * many, 4096]),
                b"stss" => {
                    let keys = (0..many).flat_map(|group| [1, 3, 4].map(|key| 4 * group + key));
                    *body = words(&[&[0, 3 * many][..], &keys.collect::<Vec<_>>()].concat());
                }
                b"stsz" => *body = words(&[&[0, 0, 4 * many][..], &sizes.repeat(GROUPS)].concat()),
                b"stco" => *body = words(&[&[0, many][..], chunks].concat()),
                _ => {}
            };
            let moov = children(short).into_iter().find(|(name, _)| name == b"moov").unwrap().1;
            boxed(b"moov", &rebuild(&moov, &children, &boxed, &leaf))
        };
        let mut file = short[..32].to_vec();
        let media = file.len() + build(&vec![0; GROUPS]).len() + 8;
        let starts: Vec<usize> = (0..GROUPS).map(|group| media + group * APART).collect();
        file.extend(build(&starts.iter().map(|&at| at as u32).collect::<Vec<_>>()));
        let mut data = vec![0; GROUPS * APART];
        for group in 0..GROUPS {
            data[group * APART..][..767].copy_from_slice(&short[851..]);
        }
        file.extend(boxed(b"mdat", &data));
        (file, starts)
    }

    /// Serves the clip, holding back the bytes from `sent` on until `open`.
    struct SlowLink {
        url: String,
        sent: Arc<(Mutex<usize>, Condvar)>,
    }

    impl SlowLink {
        fn holding_from(file: Vec<u8>, held: usize) -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let url = format!("http://{}/clip", listener.local_addr().unwrap());
            let sent = Arc::new((Mutex::new(held), Condvar::new()));
            let (file, gate) = (Arc::new(file), sent.clone());
            std::thread::spawn(move || {
                for stream in listener.incoming().flatten() {
                    let (file, gate) = (file.clone(), gate.clone());
                    std::thread::spawn(move || answer(stream, &file, &gate));
                }
            });
            Self { url, sent }
        }
        fn open(&self) {
            *self.sent.0.lock().unwrap() = usize::MAX;
            self.sent.1.notify_all();
        }
    }

    fn answer(mut stream: TcpStream, file: &[u8], gate: &(Mutex<usize>, Condvar)) {
        let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
        loop {
            let (mut from, mut to, mut asked) = (0, file.len() - 1, false);
            loop {
                let Some(Ok(line)) = lines.next() else { return };
                if line.is_empty() {
                    break;
                }
                asked = true;
                if let Some(range) = line.to_ascii_lowercase().strip_prefix("range: bytes=") {
                    let (first, last) = range.split_once('-').unwrap();
                    from = first.parse().unwrap();
                    to = last.parse().map_or(to, |last: usize| last.min(to));
                }
            }
            if !asked {
                return;
            }
            let head = format!(
                "HTTP/1.1 206 Partial Content\r\nContent-Type: video/mp4\r\nAccept-Ranges: bytes\r\nContent-Length: {}\r\nContent-Range: bytes {from}-{to}/{}\r\n\r\n",
                to + 1 - from,
                file.len(),
            );
            if stream.write_all(head.as_bytes()).is_err() {
                return;
            }
            while from <= to {
                let mut sent = gate.0.lock().unwrap();
                while from >= *sent {
                    sent = gate.1.wait(sent).unwrap();
                }
                let end = (to + 1).min(*sent).min(from + 16_384);
                drop(sent);
                if stream.write_all(&file[from..end]).is_err() {
                    return;
                }
                from = end;
            }
        }
    }

    fn pump(secs: f64) {
        // SAFETY: called on the main thread; `kCFRunLoopDefaultMode` is a static CoreFoundation constant.
        unsafe { CFRunLoopRunInMode(kCFRunLoopDefaultMode, secs, 0) };
    }

    let pull_until = |what: &str, clip: &Player, wake: &Arc<rune_core::live::Wake>, done: &mut dyn FnMut() -> bool| {
        let start = rune_core::time::now();
        while !done() {
            assert!(
                start.elapsed() < Duration::from_secs(30),
                "never {what}: state={:?} time={} presented={:?} seeking={} buffering={}",
                clip.state(),
                clip.time(),
                clip.presented_time(),
                clip.is_seeking(),
                clip.is_buffering(),
            );
            pump(0.005);
            let _ = clip.surface().pull_video(Clock::Display(rune_core::time::now()), wake, None);
        }
    };

    enable_playback();
    let (file, starts) = long_clip();
    let wake = rune_core::live::Wake::new(Arc::new(|| {}));

    let link = SlowLink::holding_from(file.clone(), starts[30]);
    let clip = Player::url(&link.url);
    clip.play();
    pull_until("played", &clip, &wake, &mut || clip.presented_time().is_some_and(|shown| shown >= 0.5));
    clip.seek(35.3);
    let without_bytes = |clip: &Player, to: f64| {
        let asked = rune_core::time::now();
        pull_until("outlasted the patience for a picture", clip, &wake, &mut || {
            assert!(clip.is_seeking(), "the jump to {to} ended at {:?}", clip.presented_time());
            assert_eq!(clip.time(), to);
            asked.elapsed() > SEEK_PATIENCE + Duration::from_secs(1)
        });
    };
    let lands = |clip: &Player, to: f64| {
        pull_until("arrived", clip, &wake, &mut || !clip.is_seeking());
        let landed = clip.presented_time().unwrap();
        assert!((to - 0.5..to + 2.0).contains(&landed), "the jump to {to} landed on {landed}");
    };
    without_bytes(&clip, 35.3);
    clip.pause();
    clip.seek(37.3);
    without_bytes(&clip, 37.3);
    link.open();
    lands(&clip, 37.3);
    clip.play();
    clip.seek(33.3);
    lands(&clip, 33.3);

    let link = SlowLink::holding_from(file, starts[5]);
    let clip = Player::url(&link.url);
    clip.seek(3.0);
    clip.play();
    pull_until("ran out of bytes", &clip, &wake, &mut || clip.presented_time().is_some() && clip.is_buffering());
    assert_eq!(clip.state(), PlayerState::Playing);
    link.open();
    pull_until("played on", &clip, &wake, &mut || !clip.is_buffering() && clip.presented_time().is_some_and(|shown| shown >= 5.0));
    clip.pause();
    assert!(!clip.is_buffering());
}
