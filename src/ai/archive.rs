//! Streams the files inside a compressed tar archive, without unpacking it.
//!
//! Nothing is written to disk, so a member's path is only ever a name: it cannot escape
//! a directory it is never extracted to.

use std::fs::File;
use std::io::{self, BufReader, Read};
use std::path::{Component, Path, PathBuf};

use super::discover_files;

/// The largest zstd window accepted, as a power of two: what `zstd --long` (27) needs.
/// An archive asking for more would make the reader hold that much memory, so it is
/// reported as unreadable instead.
const MAX_ZSTD_WINDOW_LOG: u32 = 27;

pub(crate) fn is_archive(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    let name = name.to_ascii_lowercase();
    [".tar.zst", ".tar.gz", ".tgz"]
        .iter()
        .any(|suffix| name.ends_with(suffix))
}

pub(super) fn discover_archives(root: &Path) -> Vec<PathBuf> {
    discover_files(root, is_archive)
}

/// Hands every regular file in the archive to `consume` with its path, in archive order.
/// Stops at the first error: a compressed stream has nothing readable after one.
pub(super) fn for_archived_files(
    archive: &Path,
    mut consume: impl FnMut(&Path, &mut dyn Read) -> io::Result<()>,
) -> io::Result<()> {
    let file = BufReader::with_capacity(128 * 1024, File::open(archive)?);
    let zstd = archive
        .extension()
        .is_some_and(|value| value.eq_ignore_ascii_case("zst"));
    let reader: Box<dyn Read> = if zstd {
        let mut decoder = zstd::stream::read::Decoder::with_buffer(file)?;
        decoder.window_log_max(MAX_ZSTD_WINDOW_LOG)?;
        Box::new(decoder)
    } else {
        Box::new(flate2::bufread::MultiGzDecoder::new(file))
    };
    let mut archive = tar::Archive::new(reader);
    for entry in archive.entries()? {
        let mut entry = entry?;
        if !entry.header().entry_type().is_file() {
            continue;
        }
        // Drops a leading `./`, so a member is named as the file it was made from.
        let path: PathBuf = entry
            .path()?
            .components()
            .filter(|component| matches!(component, Component::Normal(_)))
            .collect();
        consume(&path, &mut entry)?;
    }
    // A tar ends before its compressed stream does. Reading the rest is what makes a
    // truncated or corrupt tail an error rather than a short archive.
    io::copy(&mut archive.into_inner(), &mut io::sink())?;
    Ok(())
}
