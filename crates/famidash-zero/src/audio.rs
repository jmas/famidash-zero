//! PCM from the NES APU, played by `pacat` beside the app.

use std::io::Write;
use std::path::Path;
use std::process::{Child, Command, Stdio};

pub struct Audio {
    child: Option<Child>,
    buf: Vec<u8>,
}

impl Audio {
    pub fn new() -> Audio {
        Audio {
            child: None,
            buf: Vec::with_capacity(4096),
        }
    }

    pub fn start(&mut self) {
        self.stop();
        if !cfg!(target_os = "linux") || !Path::new("/usr/bin/pacat").exists() {
            return;
        }
        let mut cmd = Command::new("/usr/bin/pacat");
        cmd.args([
            "--raw",
            "--format=s16le",
            "--rate=48000",
            "--channels=1",
            "--latency-msec=40",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

        #[cfg(target_os = "linux")]
        unsafe {
            use std::os::unix::process::CommandExt;
            cmd.pre_exec(|| {
                if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM) == -1 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }

        if let Ok(child) = cmd.spawn() {
            self.child = Some(child);
        }
    }

    pub fn write(&mut self, samples: &[i16]) {
        if samples.is_empty() {
            return;
        }
        self.buf.clear();
        for s in samples {
            self.buf.extend_from_slice(&s.to_le_bytes());
        }
        let Self { child, buf } = self;
        if let Some(c) = child {
            let ok = c
                .stdin
                .as_mut()
                .map(|stdin| stdin.write_all(buf).is_ok())
                .unwrap_or(false);
            if !ok {
                *child = None;
            }
        }
    }

    pub fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

impl Drop for Audio {
    fn drop(&mut self) {
        self.stop();
    }
}
