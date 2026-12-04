//! Generation of the configuration file given to MediaMTX.

use nix::unistd::mkstemp;

use std::env;
use std::fs::File;
use std::io::{self, Write};
use std::os::unix::io::FromRawFd;
use std::path::PathBuf;

/// Render a complete MediaMTX configuration that serves the Pi camera.
///
/// * `port` - the port on which RTSP is served.
/// * `domain` - the path of the stream within the RTSP URI.
/// * `username`, `password` - the credentials required to read the stream.
///
/// Returns the configuration as YAML.
pub fn render_config(port: u16, domain: &str, username: &str, password: &str) -> String {
    let domain = quote(domain);
    let username = quote(username);
    let password = quote(password);
    format!(
        "rtspAddress: ':{port}'
rtmp: no
hls: no
webrtc: no
srt: no

authInternalUsers:
  - user: {username}
    pass: {password}
    permissions:
      - action: read
        path: {domain}

paths:
  {domain}:
    source: rpiCamera
    rpiCameraWidth: 1280
    rpiCameraHeight: 720
"
    )
}

/// Write `content` to a new, uniquely named file in the temporary directory,
/// readable only by its owner. The file is not deleted automatically.
///
/// Returns the path of the file.
///
/// # Errors
///
/// Fails if the file cannot be created or written.
pub fn write_temp_file(content: &str) -> io::Result<PathBuf> {
    let template = env::temp_dir().join("pepys-mediamtx-XXXXXX");
    let (descriptor, result) = mkstemp(&template)?;
    // SAFETY: mkstemp has just opened this descriptor, and nothing else owns it.
    let mut file = unsafe { File::from_raw_fd(descriptor) };
    file.write_all(content.as_bytes())?;
    Ok(result)
}

/// A YAML single-quoted scalar, in which only the quote itself needs escaping.
fn quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

#[cfg(test)]
mod test {
    use super::*;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn test_render_config() {
        let result = render_config(1234, "some_domain", "some_user", "it's: #secret");

        assert!(result.contains("rtspAddress: ':1234'\n"));
        assert!(result.contains("  - user: 'some_user'\n"));
        assert!(result.contains("    pass: 'it''s: #secret'\n"));
        assert!(result.contains("        path: 'some_domain'\n"));
        assert!(result.contains("paths:\n  'some_domain':\n    source: rpiCamera\n"));
    }

    #[test]
    fn test_write_temp_file() {
        let first = write_temp_file("some content").unwrap();
        let second = write_temp_file("some content").unwrap();

        assert_ne!(first, second);
        assert_eq!(fs::read_to_string(&first).unwrap(), "some content");
        assert_eq!(fs::metadata(&first).unwrap().permissions().mode() & 0o777, 0o600);

        fs::remove_file(first).unwrap();
        fs::remove_file(second).unwrap();
    }
}
