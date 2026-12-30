use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use directories::ProjectDirs;
use interprocess::local_socket::{prelude::*, Name, Stream};
use tempfile::NamedTempFile;

const TOKEN_BYTES: usize = 32;

/// Where app and native host meet. Both derive it from the user's data
/// folder, so that they agree without configuration.
#[derive(Debug, Clone)]
pub struct Endpoint {
    directory: PathBuf,
}

impl Endpoint {
    pub fn new(directory: PathBuf) -> Self {
        Self { directory }
    }

    /// `None` if the user has no home folder.
    pub fn for_user() -> Option<Self> {
        ProjectDirs::from("com", "archiveflow", "ArchiveFlow")
            .map(|directories| Self::new(directories.data_local_dir().join("companion")))
    }

    pub(crate) fn connect(&self) -> io::Result<Stream> {
        Stream::connect(self.socket_name()?)
    }

    #[cfg(unix)]
    pub(crate) fn socket_name(&self) -> io::Result<Name<'static>> {
        use interprocess::local_socket::GenericFilePath;
        self.directory
            .join("app.sock")
            .to_fs_name::<GenericFilePath>()
    }

    /// Windows pipes share one namespace, so the folder becomes the name.
    #[cfg(windows)]
    pub(crate) fn socket_name(&self) -> io::Result<Name<'static>> {
        use interprocess::local_socket::GenericNamespaced;
        let folder = hex::encode(self.directory.to_string_lossy().as_bytes());
        // Pipe names are limited to 256 characters. The end differs most.
        let start = folder.len().saturating_sub(200);
        format!("archiveflow-{}", &folder[start..]).to_ns_name::<GenericNamespaced>()
    }

    /// Creates the folder, accessible only to the current user.
    pub(crate) fn prepare(&self) -> io::Result<()> {
        fs::create_dir_all(&self.directory)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&self.directory, fs::Permissions::from_mode(0o700))?;
        }
        Ok(())
    }

    /// Replaces the token. Temporary files are private to the user from the
    /// moment they are created.
    pub(crate) fn create_token(&self) -> io::Result<String> {
        let mut bytes = [0; TOKEN_BYTES];
        getrandom::fill(&mut bytes).map_err(io::Error::other)?;
        let token = hex::encode(bytes);
        let mut file = NamedTempFile::new_in(&self.directory)?;
        file.write_all(token.as_bytes())?;
        file.persist(self.token_path())
            .map_err(|error| error.error)?;
        Ok(token)
    }

    pub(crate) fn read_token(&self) -> io::Result<String> {
        fs::read_to_string(self.token_path())
    }

    fn token_path(&self) -> PathBuf {
        self.directory.join("token")
    }

    pub fn directory(&self) -> &Path {
        &self.directory
    }
}
