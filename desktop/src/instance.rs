//! One running app per data directory. A later launch asks the running app to show its main
//! window and exits, because the running app may be living in the tray with no window open.

use std::io;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;

use futures::channel::mpsc::{unbounded, UnboundedReceiver};

pub enum Claim {
    First(UnixListener),
    /// Another instance is running and has been asked to show itself.
    Forwarded,
}

pub fn claim(dir: &Path) -> io::Result<Claim> {
    let path = dir.join("instance.sock");
    if UnixStream::connect(&path).is_ok() {
        return Ok(Claim::Forwarded);
    }
    // Left behind by an instance that crashed.
    let _ = std::fs::remove_file(&path);
    std::fs::create_dir_all(dir)?;
    UnixListener::bind(&path).map(Claim::First)
}

/// Yields once for every later launch.
pub fn launches(listener: UnixListener) -> UnboundedReceiver<()> {
    let (tx, rx) = unbounded();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            if stream.is_ok() && tx.unbounded_send(()).is_err() {
                break;
            }
        }
    });
    rx
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::StreamExt;

    #[test]
    fn a_second_launch_reaches_the_first() {
        let dir = std::env::temp_dir().join(format!("pomodoru-instance-{}", std::process::id()));
        let Claim::First(listener) = claim(&dir).unwrap() else { panic!("first launch owns the socket") };
        let mut launches = launches(listener);
        assert!(matches!(claim(&dir).unwrap(), Claim::Forwarded), "second launch is forwarded");
        assert_eq!(futures::executor::block_on(launches.next()), Some(()));
        drop(launches);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_stale_socket_is_replaced() {
        let dir = std::env::temp_dir().join(format!("pomodoru-stale-{}", std::process::id()));
        drop(claim(&dir).unwrap());
        assert!(matches!(claim(&dir).unwrap(), Claim::First(_)), "dead socket is taken over");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
