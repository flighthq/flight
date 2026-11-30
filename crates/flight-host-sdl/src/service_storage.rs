//! flight-compiler: rust-only
//! Directory-relative storage for the SDL service host.

use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io::{self, Write};
use std::os::unix::ffi::OsStringExt;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use rustix::fs::{self, AtFlags, Dir, FileType, Mode, OFlags};

pub(crate) struct ServiceStorage {
    root: File,
    next_temporary: AtomicU64,
}

impl ServiceStorage {
    pub(crate) fn open(root: &Path) -> io::Result<Self> {
        std::fs::create_dir_all(root)?;
        let root = fs::open(root, directory_flags(), Mode::empty())?;
        Ok(Self {
            root: root.into(),
            next_temporary: AtomicU64::new(0),
        })
    }

    pub(crate) fn directory(&self, path: &Path, create: bool) -> io::Result<File> {
        let mut directory = self.root.try_clone()?;
        for component in path.components() {
            let Component::Normal(name) = component else {
                return Err(invalid_path());
            };
            directory = open_directory(&directory, name, create)?;
        }
        Ok(directory)
    }

    pub(crate) fn entries(&self, path: &Path) -> io::Result<Vec<(OsString, FileType)>> {
        read_entries(&self.directory(path, false)?)
    }

    pub(crate) fn file(&self, path: &Path, flags: OFlags) -> io::Result<File> {
        let (parent, name) = self.parent(path, flags.contains(OFlags::CREATE))?;
        let file = fs::openat(
            &parent,
            name,
            flags | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK,
            Mode::RUSR | Mode::WUSR,
        )?;
        let file = File::from(file);
        if !file.metadata()?.is_file() {
            return Err(invalid_path());
        }
        Ok(file)
    }

    #[cfg(feature = "filesystem")]
    pub(crate) fn metadata(&self, path: &Path) -> io::Result<std::fs::Metadata> {
        if path.as_os_str().is_empty() {
            return self.root.metadata();
        }
        let (parent, name) = self.parent(path, false)?;
        let file = fs::openat(
            &parent,
            name,
            OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK,
            Mode::empty(),
        )?;
        File::from(file).metadata()
    }

    pub(crate) fn read_text(&self, path: &Path) -> io::Result<String> {
        use std::io::Read;
        let mut text = String::new();
        self.file(path, OFlags::RDONLY)?.read_to_string(&mut text)?;
        Ok(text)
    }

    #[cfg(feature = "filesystem")]
    pub(crate) fn remove_directory(&self, path: &Path, recursive: bool) -> io::Result<()> {
        let (parent, name) = self.parent(path, false)?;
        if recursive {
            clear_directory(&open_directory(&parent, name, false)?)?;
        }
        fs::unlinkat(&parent, name, AtFlags::REMOVEDIR)?;
        Ok(())
    }

    pub(crate) fn remove_file(&self, path: &Path) -> io::Result<()> {
        let (parent, name) = self.parent(path, false)?;
        fs::unlinkat(&parent, name, AtFlags::empty())?;
        Ok(())
    }

    #[cfg(feature = "filesystem")]
    pub(crate) fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        let (from_parent, from_name) = self.parent(from, false)?;
        let (to_parent, to_name) = self.parent(to, true)?;
        fs::renameat(&from_parent, from_name, &to_parent, to_name)?;
        Ok(())
    }

    pub(crate) fn write_atomic(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        let (directory, name) = self.parent(path, true)?;
        let (mut file, temporary) = loop {
            let id = self.next_temporary.fetch_add(1, Ordering::Relaxed);
            let temporary = format!(".flight-tmp-{}-{id}", std::process::id());
            match fs::openat(
                &directory,
                temporary.as_str(),
                OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC,
                Mode::RUSR | Mode::WUSR,
            ) {
                Ok(file) => break (File::from(file), temporary),
                Err(rustix::io::Errno::EXIST) => continue,
                Err(error) => return Err(error.into()),
            }
        };
        let result = file.write_all(bytes).and_then(|()| {
            fs::renameat(&directory, temporary.as_str(), &directory, name).map_err(Into::into)
        });
        if result.is_err() {
            let _ = fs::unlinkat(&directory, temporary.as_str(), AtFlags::empty());
        }
        result
    }

    fn parent<'a>(&self, path: &'a Path, create: bool) -> io::Result<(File, &'a OsStr)> {
        let name = path.file_name().ok_or_else(invalid_path)?;
        let parent = path.parent().ok_or_else(invalid_path)?;
        Ok((self.directory(parent, create)?, name))
    }
}

#[cfg(feature = "filesystem")]
pub(crate) fn relative_path(path: &str) -> io::Result<PathBuf> {
    let mut relative = PathBuf::new();
    for component in Path::new(path).components() {
        match component {
            Component::CurDir => {}
            Component::Normal(name) => relative.push(name),
            _ => return Err(invalid_path()),
        }
    }
    Ok(relative)
}

#[cfg(feature = "filesystem")]
fn clear_directory(directory: &File) -> io::Result<()> {
    for (name, kind) in read_entries(directory)? {
        let flags = if kind == FileType::Directory {
            clear_directory(&open_directory(directory, &name, false)?)?;
            AtFlags::REMOVEDIR
        } else {
            AtFlags::empty()
        };
        fs::unlinkat(directory, &name, flags)?;
    }
    Ok(())
}

fn directory_flags() -> OFlags {
    OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC
}

fn invalid_path() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        "expected a regular file or a root-relative path",
    )
}

fn open_directory(parent: &File, name: &OsStr, create: bool) -> io::Result<File> {
    if create {
        match fs::mkdirat(parent, name, Mode::RWXU) {
            Ok(()) | Err(rustix::io::Errno::EXIST) => {}
            Err(error) => return Err(error.into()),
        }
    }
    Ok(fs::openat(parent, name, directory_flags(), Mode::empty())?.into())
}

fn read_entries(directory: &File) -> io::Result<Vec<(OsString, FileType)>> {
    let mut entries = Vec::new();
    for entry in Dir::read_from(directory)? {
        let entry = entry?;
        let name = entry.file_name().to_bytes();
        if name == b"." || name == b".." {
            continue;
        }
        let kind = if entry.file_type() == FileType::Unknown {
            let stat = fs::statat(directory, entry.file_name(), AtFlags::SYMLINK_NOFOLLOW)?;
            FileType::from_raw_mode(stat.st_mode)
        } else {
            entry.file_type()
        };
        entries.push((OsString::from_vec(name.to_vec()), kind));
    }
    Ok(entries)
}
