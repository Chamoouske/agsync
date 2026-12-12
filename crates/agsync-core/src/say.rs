//! Lines for the user. The core never writes to a terminal: it hands each line to the
//! sink the program installed with [`set_sink`], and drops it when there is none.

use std::sync::OnceLock;

/// Where a line goes on a terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stream {
    /// Normal output: stdout.
    Out,
    /// Warnings and failures: stderr.
    Err,
}

/// Receives every line the core says.
pub type Sink = fn(Stream, &str);

static SINK: OnceLock<Sink> = OnceLock::new();

/// Installs `sink` for the rest of the process; a later call changes nothing.
pub fn set_sink(sink: Sink) {
    let _ = SINK.set(sink);
}

/// Hands `text` to the sink, if one was installed.
pub fn line(stream: Stream, text: &str) {
    if let Some(sink) = SINK.get() {
        sink(stream, text);
    }
}

/// A normal line, formatted as `format!` does.
macro_rules! out {
    ($($arg:tt)*) => {
        $crate::say::line($crate::say::Stream::Out, &format!($($arg)*))
    };
}

/// A warning or failure line, formatted as `format!` does.
macro_rules! err {
    ($($arg:tt)*) => {
        $crate::say::line($crate::say::Stream::Err, &format!($($arg)*))
    };
}

pub(crate) use {err, out};

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    static HEARD: Mutex<Vec<(Stream, String)>> = Mutex::new(Vec::new());

    fn collect(stream: Stream, text: &str) {
        if text.starts_with("say-test:") {
            HEARD.lock().unwrap().push((stream, text.to_string()));
        }
    }

    #[test]
    fn lines_reach_the_sink_in_order_with_their_stream() {
        set_sink(collect);
        out!("say-test: {} removido", "mcp");
        err!("say-test: falhou");
        out!("say-test: fim");
        let heard = HEARD.lock().unwrap().clone();
        assert_eq!(
            heard,
            vec![
                (Stream::Out, "say-test: mcp removido".to_string()),
                (Stream::Err, "say-test: falhou".to_string()),
                (Stream::Out, "say-test: fim".to_string()),
            ]
        );
    }
}
