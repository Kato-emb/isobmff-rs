//! The development tasks of this workspace, run as `cargo xtask <task>`.

use std::env;
use std::error::Error;
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, ExitCode};

use sha2::{Digest as _, Sha256};

/// The commit of `MPEGGroup/FileFormatConformance` that the files come from.
const COMMIT: &str = "767a5bcb9fa4841d1b3bb0ca112a6e7d4c6bf067";

/// The directory of the files in that repository.
const SOURCE: &str = "data/file_features/published/isobmff";

/// The directory the files are fetched into.
const DESTINATION: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../fixtures/conformance");

const CONFORMANCE_FILES: [ConformanceFile; 4] = [
    ConformanceFile {
        name: "01_simple.mp4",
        sha256: "c3d407a828ddd692c10c798ae4682b566bc977ff58a2f291f3c55f590633eedf",
    },
    ConformanceFile {
        name: "01_simple_gpac.json",
        sha256: "8b60c70420ee200a3725b121275d36bd768eca8558cdf915ad113f261194e8ea",
    },
    ConformanceFile {
        name: "02_dref_edts_img.mp4",
        sha256: "cb25f781513fd0ae11fd27bdcaa144eccdd8f97da79d126e2f6ab6f696b5da20",
    },
    ConformanceFile {
        name: "02_dref_edts_img_gpac.json",
        sha256: "fe4c9ae6bfe0f03cc30306f17bac46e6b8889de3513614c952d7859b763065db",
    },
];

struct ConformanceFile {
    name: &'static str,
    sha256: &'static str,
}

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let result = match (args.next().as_deref(), args.next()) {
        (Some("fetch-fixtures"), None) => fetch_fixtures(),
        _ => Err("usage: cargo xtask fetch-fixtures".into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

/// Fetches every conformance file that is missing or has another SHA-256.
fn fetch_fixtures() -> Result<(), Box<dyn Error>> {
    let destination = Path::new(DESTINATION);
    fs::create_dir_all(destination)?;
    for file in &CONFORMANCE_FILES {
        let path = destination.join(file.name);
        match fs::read(&path) {
            Ok(bytes) if verify(&bytes, file.sha256).is_ok() => {
                println!("{}: already there", file.name);
                continue;
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            // Not fetched again: a failed download would remove a file that may be right.
            Err(error) => return Err(format!("{}: cannot read it: {error}", file.name).into()),
        }
        let fetched = download(file, &path).and_then(|()| verify(&fs::read(&path)?, file.sha256));
        if let Err(error) = fetched {
            if path.exists() {
                fs::remove_file(&path)?;
            }
            return Err(format!("{}: {error}", file.name).into());
        }
        println!("{}: fetched", file.name);
    }
    Ok(())
}

fn download(file: &ConformanceFile, path: &Path) -> Result<(), Box<dyn Error>> {
    let name = file.name;
    // Not raw.githubusercontent.com, which serves the pointer of a file in Git LFS.
    let url =
        format!("https://github.com/MPEGGroup/FileFormatConformance/raw/{COMMIT}/{SOURCE}/{name}");
    let status = Command::new("curl")
        .args(["--fail", "--silent", "--show-error", "--location"])
        .args(["--retry", "3", "--output"])
        .arg(path)
        .arg(&url)
        .status()
        .map_err(|error| format!("cannot run curl: {error}"))?;
    if !status.success() {
        return Err(format!("curl failed to fetch {url} ({status})").into());
    }
    Ok(())
}

/// Checks `bytes` against a SHA-256 in lowercase hexadecimal.
fn verify(bytes: &[u8], sha256: &str) -> Result<(), Box<dyn Error>> {
    let found: String = Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    if found != sha256 {
        return Err(format!("the SHA-256 is {found}, not {sha256}").into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_the_bytes_of_the_sha256() {
        // Not a digest computed with `sha2`, which would repeat a mistake made in `verify`:
        // NIST publishes this one.
        let sha256 = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert!(verify(b"abc", sha256).is_ok());
        assert_eq!(
            verify(b"", sha256).unwrap_err().to_string(),
            "the SHA-256 is e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855, \
             not ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
