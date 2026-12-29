// Per-user render worker. One anonymous pipe in each direction, lifetime bound to Studio.
use serde_json::Value;
use std::cell::RefCell;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
pub enum Worker {
    Local(crate::background::Engine),
    Separate(RefCell<Pipe>),
}
pub struct Pipe {
    child: Child,
    tx: ChildStdin,
    rx: BufReader<ChildStdout>,
}
impl Drop for Pipe {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
impl Worker {
    pub fn start(offset: f64, separate: bool) -> Option<Self> {
        if separate {
            let mut child = Command::new(std::env::current_exe().ok()?)
                .arg("--render-worker")
                .arg(offset.to_string())
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .ok()?;
            let tx = child.stdin.take()?;
            let rx = BufReader::new(child.stdout.take()?);
            Some(Self::Separate(RefCell::new(Pipe { child, tx, rx })))
        } else {
            crate::background::Engine::new(offset).map(Self::Local)
        }
    }
    pub fn step(&self, v: &Value, paint: bool) -> Option<Value> {
        match self {
            Self::Local(e) => e.step(v, paint),
            Self::Separate(p) => {
                let mut io = p.borrow_mut();
                writeln!(io.tx, "{}{}", if paint { '1' } else { '0' }, v).ok()?;
                let mut line = String::new();
                io.rx.read_line(&mut line).ok()?;
                serde_json::from_str(&line).ok()
            }
        }
    }
}
pub fn serve() {
    let Some(e) = crate::background::Engine::new(
        std::env::args()
            .nth(2)
            .and_then(|s| s.parse().ok())
            .unwrap_or_default(),
    ) else {
        return;
    };
    let mut output = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        let Some((flag, data)) = line.split_at_checked(1) else {
            return;
        };
        let Ok(input) = serde_json::from_str(data) else {
            return;
        };
        let Some(v) = e.step(&input, flag == "1") else {
            return;
        };
        if writeln!(output, "{v}")
            .and_then(|_| output.flush())
            .is_err()
        {
            return;
        }
    }
}
