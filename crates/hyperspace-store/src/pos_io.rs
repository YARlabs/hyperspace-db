//! Positional reads and writes that do not depend on the file's shared cursor, on every
//! platform: threads may use one handle at the same time.

use std::fs::File;
use std::io;

/// Fills `buf` from `offset`.
pub fn read_exact_at(file: &File, buf: &mut [u8], offset: u64) -> io::Result<()> {
    #[cfg(unix)]
    {
        std::os::unix::fs::FileExt::read_exact_at(file, buf, offset)
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::FileExt;
        let mut done = 0;
        while done < buf.len() {
            // The offset goes with the call, so another thread's read cannot move it.
            match file.seek_read(&mut buf[done..], offset + done as u64) {
                Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
                Ok(n) => done += n,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }
}

/// Writes all of `buf` at `offset`.
pub fn write_all_at(file: &File, buf: &[u8], offset: u64) -> io::Result<()> {
    #[cfg(unix)]
    {
        std::os::unix::fs::FileExt::write_all_at(file, buf, offset)
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::FileExt;
        let mut done = 0;
        while done < buf.len() {
            match file.seek_write(&buf[done..], offset + done as u64) {
                Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
                Ok(n) => done += n,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threads_share_one_handle_without_mixing_offsets() {
        let file = tempfile::tempfile().unwrap();
        for i in 0..64u8 {
            write_all_at(&file, &[i; 512], u64::from(i) * 512).unwrap();
        }
        std::thread::scope(|s| {
            for t in 0..8u8 {
                let file = &file;
                s.spawn(move || {
                    for round in 0..200u8 {
                        let i = round.wrapping_mul(7).wrapping_add(t * 8) % 64;
                        let mut buf = [0u8; 512];
                        read_exact_at(file, &mut buf, u64::from(i) * 512).unwrap();
                        assert_eq!(buf, [i; 512]);
                    }
                });
            }
        });
        let mut past_end = [0u8; 16];
        let err = read_exact_at(&file, &mut past_end, 64 * 512 - 8).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::UnexpectedEof);
    }
}
