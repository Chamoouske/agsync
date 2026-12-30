//! Reading a file of the config dir that may not be a file: opening a FIFO blocks until
//! someone writes to it, and a link to `/dev/zero` never ends.

use std::io;
use std::path::Path;

/// `std::fs::read_to_string` of a regular file; anything else is an error, never read.
pub fn read_to_string(path: &Path) -> io::Result<String> {
    if !std::fs::metadata(path)?.is_file() {
        return Err(io::Error::other("não é um arquivo comum"));
    }
    std::fs::read_to_string(path)
}
