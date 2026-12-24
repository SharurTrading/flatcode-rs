//! Filesystem access for blueprint synchronization.

use std::{
    ffi::OsStr,
    fs::{self, File, Metadata, Permissions},
    io::{self, Write},
    path::{Component, Path, PathBuf},
};

use tempfile::NamedTempFile;

pub(super) struct Original {
    pub(super) bytes: Vec<u8>,
    pub(super) permissions: Permissions,
}

pub(super) fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

fn metadata(path: &Path) -> io::Result<Option<Metadata>> {
    match path.symlink_metadata() {
        Ok(metadata) => Ok(Some(metadata)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

pub(super) fn directory_exists(path: &Path) -> io::Result<bool> {
    match metadata(path)? {
        Some(info) if info.is_dir() => Ok(true),
        Some(_) => Err(invalid(format!(
            "expected a real directory: {}",
            path.display()
        ))),
        None => Ok(false),
    }
}

// On case-insensitive filesystems an alternate spelling may resolve to an unrelated file.
fn exact_entry(parent: &Path, name: &OsStr) -> io::Result<()> {
    for entry in fs::read_dir(parent)? {
        if entry?.file_name() == name {
            return Ok(());
        }
    }
    Err(invalid(format!(
        "ambiguous filesystem path: {}",
        parent.join(name).display()
    )))
}

pub(super) fn file_metadata(root: &Path, name: &str) -> io::Result<Option<Metadata>> {
    if !directory_exists(root)? {
        return Ok(None);
    }
    let parent = root
        .parent()
        .ok_or_else(|| invalid("missing project parent"))?;
    exact_entry(
        parent,
        root.file_name()
            .ok_or_else(|| invalid("missing project name"))?,
    )?;
    let mut path = root.to_path_buf();
    let mut components = name.split('/').peekable();
    while let Some(part) = components.next() {
        let next = path.join(part);
        let Some(info) = metadata(&next)? else {
            return Ok(None);
        };
        exact_entry(&path, OsStr::new(part))?;
        if components.peek().is_none() && info.is_file() {
            return Ok(Some(info));
        }
        if !info.is_dir() || components.peek().is_none() {
            return Err(invalid(format!(
                "unexpected filesystem entry: {}",
                next.display()
            )));
        }
        path = next;
    }
    Err(invalid("missing blueprint file path"))
}

pub(super) fn read_file(root: &Path, name: &str) -> io::Result<Option<Original>> {
    let Some(info) = file_metadata(root, name)? else {
        return Ok(None);
    };
    Ok(Some(Original {
        bytes: fs::read(root.join(name))?,
        permissions: info.permissions(),
    }))
}

pub(super) fn project_bytes(root: &Path, name: &str) -> io::Result<Option<Vec<u8>>> {
    Ok(read_file(root, name)?.map(|f| f.bytes))
}

fn require_match(root: &Path, name: &str, expected: Option<&[u8]>) -> io::Result<()> {
    let actual = read_file(root, name)?;
    if actual.as_ref().map(|file| file.bytes.as_slice()) != expected {
        return Err(invalid(format!(
            "file changed during blueprint application: {name}"
        )));
    }
    Ok(())
}

pub(super) fn replace_source(
    root: &Path,
    name: &str,
    expected: &str,
    updated: &str,
) -> io::Result<()> {
    let permissions = file_metadata(root, name)?
        .ok_or_else(|| invalid("missing source"))?
        .permissions();
    if permissions.readonly() {
        return Err(invalid("read-only source"));
    }
    write_file(
        root,
        name,
        Some(expected.as_bytes()),
        Some(updated.as_bytes()),
        Some(&permissions),
    )
}

pub(super) fn write_file(
    root: &Path,
    name: &str,
    expected: Option<&[u8]>,
    bytes: Option<&[u8]>,
    permissions: Option<&Permissions>,
) -> io::Result<()> {
    require_match(root, name, expected)?;
    let path = root.join(name);
    let Some(bytes) = bytes else {
        return fs::remove_file(path);
    };
    let parent = path
        .parent()
        .ok_or_else(|| invalid("missing file directory"))?;
    let mut staged = NamedTempFile::new_in(parent)?;
    staged.write_all(bytes)?;
    if let Some(permissions) = permissions {
        staged.as_file().set_permissions(permissions.clone())?;
    }
    staged.as_file().sync_all()?;
    require_match(root, name, expected)?;
    if expected.is_some() {
        staged.persist(path).map_err(|error| error.error)?;
    } else {
        staged
            .persist_noclobber(path)
            .map_err(|error| error.error)?;
    }
    Ok(())
}

pub(super) fn ensure_directory(
    anchor: &Path,
    path: &Path,
    created: &mut Vec<PathBuf>,
) -> io::Result<()> {
    if !directory_exists(anchor)? {
        return Err(invalid("missing locked project ancestor"));
    }
    let mut current = anchor.to_path_buf();
    for component in path
        .strip_prefix(anchor)
        .map_err(io::Error::other)?
        .components()
    {
        let Component::Normal(name) = component else {
            return Err(invalid("invalid directory path"));
        };
        let next = current.join(name);
        if !directory_exists(&next)? {
            match fs::create_dir(&next) {
                Ok(()) => created.push(next.clone()),
                Err(error)
                    if error.kind() == io::ErrorKind::AlreadyExists && directory_exists(&next)? => {
                }
                Err(error) => return Err(error),
            }
        }
        exact_entry(&current, name)?;
        current = next;
    }
    Ok(())
}

pub(super) fn location(root: &Path) -> io::Result<(PathBuf, PathBuf)> {
    let root = std::path::absolute(root)?;
    let parent = root
        .parent()
        .ok_or_else(|| invalid("missing project parent"))?;
    let name = root
        .file_name()
        .ok_or_else(|| invalid("missing project directory name"))?;
    for ancestor in parent.ancestors() {
        if metadata(ancestor)?.is_some() {
            let existing = ancestor.canonicalize()?;
            let remaining = parent.strip_prefix(ancestor).map_err(io::Error::other)?;
            if remaining
                .components()
                .any(|part| !matches!(part, Component::Normal(_)))
            {
                return Err(invalid("invalid project parent directory"));
            }
            return Ok((existing.join(remaining).join(name), existing));
        }
    }
    Err(invalid("missing existing project ancestor"))
}

pub(super) fn lock(directory: &Path) -> io::Result<File> {
    if !directory_exists(directory)? {
        return Err(invalid("missing blueprint lock directory"));
    }
    let lock = File::open(directory)?;
    lock.lock()?;
    Ok(lock)
}
