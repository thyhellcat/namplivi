//! What was written, flushed to the disk: every file the application writes before it gives it its
//! name goes through here.

use std::fs::File;
use std::io::Result;

/// Waits until what was written in `file` is on the disk.
///
/// On macOS, the standard library asks for the full flush, down to the drive's own cache, which some
/// file systems do not have: a shared folder, a network share. What was written is fine there, and
/// the ordinary flush takes its place.
pub(crate) fn to_disk(file: &File) -> Result<()> {
    let flushed = file.sync_all();
    #[cfg(target_os = "macos")]
    if flushed.as_ref().is_err_and(mac::is_no_full_flush) {
        return Ok(rustix::fs::fsync(file)?);
    }
    flushed
}

#[cfg(target_os = "macos")]
mod mac {
    use rustix::io::Errno;

    /// Whether `error`, the full flush's, says that the file system does not have it. Each file
    /// system words it its own way.
    pub fn is_no_full_flush(error: &std::io::Error) -> bool {
        Errno::from_io_error(error).is_some_and(|error| {
            [Errno::NOTTY, Errno::NOTSUP, Errno::OPNOTSUPP, Errno::NODEV].contains(&error)
        })
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    /// `/dev/null` takes what is written and has no full flush.
    #[test]
    fn a_file_system_without_the_full_flush_takes_the_ordinary_one() {
        let null = File::options().write(true).open("/dev/null").unwrap();
        let refused = null.sync_all().expect_err("no full flush there");
        assert!(mac::is_no_full_flush(&refused), "{refused}");
        to_disk(&null).unwrap();
    }

    #[test]
    fn any_other_failure_of_the_flush_is_given_back() {
        let (_end, pipe) = std::io::pipe().unwrap();
        let pipe = File::from(std::os::fd::OwnedFd::from(pipe));
        let refused = to_disk(&pipe).expect_err("a pipe has nothing to flush");
        assert!(!mac::is_no_full_flush(&refused), "{refused}");
    }
}
