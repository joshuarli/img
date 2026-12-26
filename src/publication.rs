//! Atomic no-clobber creation and explicitly authorized source replacement.

use std::{ffi::{CString, OsStr}, fs::{File, Metadata}, io::{self, Read, Write}, os::{fd::{AsRawFd, FromRawFd}, unix::{ffi::OsStrExt, fs::{MetadataExt, PermissionsExt}}}, path::{Component, Path, PathBuf}, sync::atomic::{AtomicU64, Ordering}};

#[cfg(target_os="macos")]
mod macos;

static NEXT: AtomicU64 = AtomicU64::new(0);

fn cstring(value: &OsStr) -> io::Result<CString> {
    CString::new(value.as_bytes()).map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "NUL in path"))
}

fn open_at(parent: &File, name: &OsStr, flags: i32) -> io::Result<File> {
    let name = cstring(name)?;
    // SAFETY: parent is live, name is NUL-terminated, and the returned fd is uniquely owned.
    let fd = unsafe { libc::openat(parent.as_raw_fd(), name.as_ptr(), flags | libc::O_CLOEXEC | libc::O_NOFOLLOW, 0o600) };
    if fd < 0 { return Err(io::Error::last_os_error()); }
    // SAFETY: openat returned a new valid descriptor.
    Ok(unsafe { File::from_raw_fd(fd) })
}

fn directory(path: &Path) -> io::Result<File> {
    let mut dir = File::open(if path.is_absolute() { "/" } else { "." })?;
    for component in path.components() {
        match component {
            Component::RootDir | Component::CurDir => {},
            Component::Normal(name) => { dir = open_at(&dir, name, libc::O_RDONLY | libc::O_DIRECTORY)?; },
            Component::ParentDir => { dir = open_at(&dir, OsStr::new(".."), libc::O_RDONLY | libc::O_DIRECTORY)?; },
            _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, "unsupported path component")),
        }
    }
    Ok(dir)
}

fn split(path: &Path) -> io::Result<(File, CString)> {
    let name = path.file_name().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "destination has no filename"))?;
    Ok((directory(path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new(".")))?, cstring(name)?))
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Identity { device: u64, inode: u64, size: u64, modified: (i64, i64), changed: (i64, i64) }

impl Identity {
    fn from(metadata: Metadata) -> io::Result<Self> {
        if !metadata.is_file() { return Err(io::Error::new(io::ErrorKind::InvalidInput, "input is not a regular file")); }
        Ok(Self { device: metadata.dev(), inode: metadata.ino(), size: metadata.len(),
            modified: (metadata.mtime(), metadata.mtime_nsec()), changed: (metadata.ctime(), metadata.ctime_nsec()) })
    }
}

/// An opened regular source. Symlinks in any component are rejected.
pub struct Source {
    file: File,
    dir: File,
    name: CString,
    identity: Identity,
}

impl Source {
    /// Open a regular source and retain its identity.
    pub fn open(path: &Path) -> io::Result<Self> {
        let (dir, name) = split(path)?;
        Self::open_in(dir,name)
    }

    fn open_in(dir:File,name:CString)->io::Result<Self> {
        let file = open_at(&dir, OsStr::from_bytes(name.as_bytes()), libc::O_RDONLY | libc::O_NONBLOCK)?;
        let identity = Identity::from(file.metadata()?)?;
        Ok(Self { file, dir, name, identity })
    }

    /// Device and inode identity, without converting paths to strings.
    pub fn file_id(&self) -> (u64, u64) { (self.identity.device, self.identity.inode) }
    /// Metadata from the opened source.
    pub fn metadata(&self) -> io::Result<Metadata> { self.file.metadata() }

    /// Whether the opened file was written to since. What was read of it then may be neither the old nor the new content.
    pub fn changed(&self) -> io::Result<bool> {
        let now = Identity::from(self.file.metadata()?)?;
        Ok((now.size, now.modified) != (self.identity.size, self.identity.modified))
    }

    fn verify(&self) -> io::Result<()> {
        let current = open_at(&self.dir, OsStr::from_bytes(self.name.as_bytes()), libc::O_RDONLY | libc::O_NONBLOCK)?;
        if Identity::from(current.metadata()?)? != self.identity || Identity::from(self.file.metadata()?)? != self.identity {
            return Err(io::Error::other("source changed before replacement"));
        }
        Ok(())
    }
}

/// A source held under an exclusive cooperative lock on its parent directory.
/// Callers must exclude external writers that do not honor this lock.
pub struct ReplacementSource { source: Source }

impl ReplacementSource {
    /// Acquire the directory lock without waiting, then open the source.
    /// Returns `WouldBlock` when another owner holds the directory lock.
    pub fn open(path:&Path)->io::Result<Self> {
        let (dir,name)=split(path)?;
        // SAFETY: dir is a live directory descriptor. Dropping the source releases the lock.
        if unsafe {libc::flock(dir.as_raw_fd(),libc::LOCK_EX|libc::LOCK_NB)}<0 {return Err(io::Error::last_os_error());}
        Ok(Self {source:Source::open_in(dir,name)?})
    }
}

impl Drop for ReplacementSource {
    /// A close alone keeps the lock while any copy of the descriptor is open, such as one in a program that another
    /// thread is just starting. Publication borrows the source, so its own copy is closed before this runs.
    fn drop(&mut self) {
        // SAFETY: the directory descriptor remains live until the fields are dropped.
        unsafe { libc::flock(self.source.dir.as_raw_fd(), libc::LOCK_UN); }
    }
}

impl std::ops::Deref for ReplacementSource {
    type Target=Source;
    fn deref(&self)->&Source {&self.source}
}

impl Read for ReplacementSource {
    fn read(&mut self,bytes:&mut [u8])->io::Result<usize> {self.source.read(bytes)}
}

impl Read for Source {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> { self.file.read(bytes) }
}

/// Publication authority. Replacement requires the originally opened source.
pub enum Destination<'a> {
    /// Atomically create a previously absent destination.
    New(&'a Path),
    /// Replace a locked source after an identity check; external writers must be excluded by the caller.
    Replace(&'a ReplacementSource),
}

/// A failed publication distinguishes committed output from unpublished work.
#[derive(Debug)]
pub struct PublishError {
    committed: bool,
    cause: io::Error,
}

impl PublishError {
    /// Whether the output was published before a later cleanup or durability error.
    pub fn committed(&self) -> bool { self.committed }
}
impl std::fmt::Display for PublishError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.committed { write!(f, "output committed; durability or cleanup failed: {}", self.cause) } else { self.cause.fmt(f) }
    }
}
impl std::error::Error for PublishError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> { Some(&self.cause) }
}

/// Lets the same people read and write `new` as `old`: owner and group as far as this process may set them, mode bits and,
/// on Linux, the access control list. Where the group cannot be kept, its rights shrink to everyone's.
fn keep_access(old: &File, new: &File) -> io::Result<()> {
    let wanted = old.metadata()?;
    let created = new.metadata()?;
    if (created.uid(), created.gid()) != (wanted.uid(), wanted.gid()) {
        // SAFETY: fchown takes a live descriptor and no pointers; u32::MAX leaves the owner as it is.
        unsafe {
            if libc::fchown(new.as_raw_fd(), wanted.uid(), wanted.gid()) < 0 { libc::fchown(new.as_raw_fd(), u32::MAX, wanted.gid()); }
        }
    }
    let kept = new.metadata()?;
    let same_group = kept.gid() == wanted.gid();
    let listed = copy_access_list(old, new, same_group)?;
    new.set_permissions(std::fs::Permissions::from_mode(access_mode(wanted.mode(), kept.uid() == wanted.uid(), same_group, listed)))
}

fn access_mode(mode: u32, same_owner: bool, same_group: bool, listed: bool) -> u32 {
    let mut kept = mode & 0o7777;
    if !same_owner { kept &= !0o4000; }
    if !same_group { kept &= !0o2000; }
    // With an access control list the group's place in the mode holds the limit for everyone the list names.
    if !same_group && !listed { kept &= !0o070 | mode << 3; }
    kept
}

/// Gives `new` the access control list of `old`, or none if `old` has none, because the folder may have given it one.
/// Returns whether there is a list.
#[cfg(target_os="linux")]
fn copy_access_list(old: &File, new: &File, same_group: bool) -> io::Result<bool> {
    const NAME: &std::ffi::CStr = c"system.posix_acl_access";
    let absent = |error: &io::Error| matches!(error.raw_os_error(), Some(libc::ENODATA | libc::ENOTSUP | libc::ENOSYS));
    let mut list = vec![0u8; 65536];
    // SAFETY: the descriptor and NUL-terminated name are live and the buffer is writable for its length.
    let length = unsafe { libc::fgetxattr(old.as_raw_fd(), NAME.as_ptr(), list.as_mut_ptr().cast(), list.len()) };
    if length < 0 {
        let error = io::Error::last_os_error();
        if !absent(&error) { return Err(error); }
        // SAFETY: the descriptor and NUL-terminated name are live.
        if unsafe { libc::fremovexattr(new.as_raw_fd(), NAME.as_ptr()) } < 0 {
            let error = io::Error::last_os_error();
            if !absent(&error) { return Err(error); }
        }
        return Ok(false);
    }
    list.truncate(length as usize);
    if !same_group { shrink_owning_group(&mut list); }
    // SAFETY: the descriptor, NUL-terminated name and value are live for the call.
    if unsafe { libc::fsetxattr(new.as_raw_fd(), NAME.as_ptr(), list.as_ptr().cast(), list.len(), 0) } < 0 { return Err(io::Error::last_os_error()); }
    Ok(true)
}
/// Takes from the owning group in an access control list what everyone does not have.
#[cfg(target_os="linux")]
fn shrink_owning_group(list: &mut [u8]) {
    // After a four-byte version each entry is a two-byte tag, two bytes of rights and a four-byte number.
    const OWNING_GROUP: u8 = 0x04;
    const EVERYONE: u8 = 0x20;
    let Some(entries) = list.get_mut(4..) else { return };
    let everyone = entries.chunks_exact(8).find(|entry| entry[0] == EVERYONE).map_or(0, |entry| entry[2]);
    for entry in entries.chunks_exact_mut(8).filter(|entry| entry[0] == OWNING_GROUP) { entry[2] &= everyone; }
}
#[cfg(not(target_os="linux"))]
fn copy_access_list(_old: &File, _new: &File, _same_group: bool) -> io::Result<bool> { Ok(false) }

struct Pending {
    dir: File,
    name: CString,
    file: File,
    /// The name is gone, by a rename or a removal, and may belong to another process by now.
    settled: bool,
}

impl Drop for Pending {
    fn drop(&mut self) {
        if self.settled { return; }
        // SAFETY: both the directory fd and NUL-terminated temporary name remain live.
        unsafe { libc::unlinkat(self.dir.as_raw_fd(), self.name.as_ptr(), 0); }
    }
}

impl Pending {
    fn create(dir: File) -> io::Result<Self> {
        for _ in 0..100 {
            let name = CString::new(format!(".img-tmp-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed))).unwrap();
            match open_at(&dir, OsStr::from_bytes(name.as_bytes()), libc::O_RDWR | libc::O_CREAT | libc::O_EXCL) {
                Ok(file) => return Ok(Self { dir, name, file, settled: false }),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {},
                Err(error) => return Err(error),
            }
        }
        Err(io::Error::new(io::ErrorKind::AlreadyExists, "temporary-name budget exhausted"))
    }

    /// Takes the place of `target`. The caller has the authority to replace it.
    fn replace(&mut self, target: &CString) -> io::Result<()> {
        // SAFETY: both names are NUL-terminated and relative to the same live directory.
        if unsafe { libc::renameat(self.dir.as_raw_fd(), self.name.as_ptr(), self.dir.as_raw_fd(), target.as_ptr()) } < 0 { return Err(io::Error::last_os_error()); }
        self.settled = true;
        Ok(())
    }
}

#[cfg(target_os="macos")]
unsafe extern "C" { unsafe fn renameatx_np(old_dirfd: libc::c_int, old: *const libc::c_char, new_dirfd: libc::c_int, new: *const libc::c_char, flags: libc::c_uint) -> libc::c_int; }

fn unsupported_exclusive_rename(error: &io::Error) -> bool {
    let Some(errno)=error.raw_os_error() else {return false;};
    errno==libc::ENOSYS||errno==libc::EINVAL||errno==libc::ENOTSUP||errno==libc::EOPNOTSUPP
}

#[cfg(target_os="macos")]
fn rename_new_exclusive_when_supported(dir:&File,old:&CString,target:&CString)->io::Result<bool> {
    // SAFETY: dir is live, both names are NUL-terminated, and no pointer is retained.
    let result=unsafe{renameatx_np(dir.as_raw_fd(),old.as_ptr(),dir.as_raw_fd(),target.as_ptr(),libc::RENAME_EXCL)};
    if result==0 {return Ok(true);}
    let error=io::Error::last_os_error();
    if unsupported_exclusive_rename(&error) {return Ok(false);}
    Err(error)
}

#[cfg(target_os="linux")]
fn rename_new_exclusive_when_supported(dir:&File,old:&CString,target:&CString)->io::Result<bool> {
    // SAFETY: dir is live, both names are NUL-terminated, and no pointer is retained.
    let result=unsafe{libc::syscall(libc::SYS_renameat2,dir.as_raw_fd(),old.as_ptr(),dir.as_raw_fd(),target.as_ptr(),libc::RENAME_NOREPLACE)};
    if result==0 {return Ok(true);}
    let error=io::Error::last_os_error();
    if unsupported_exclusive_rename(&error) {return Ok(false);}
    Err(error)
}

#[cfg(not(any(target_os="macos",target_os="linux")))]
fn rename_new_exclusive_when_supported(_dir:&File,_old:&CString,_target:&CString)->io::Result<bool> {Ok(false)}

/// Flush and sync a destination-directory temporary file, then publish atomically.
/// A new destination never overwrites any existing directory entry.
pub fn publish(bytes: &[u8], destination: Destination<'_>, modified: Option<std::time::SystemTime>) -> Result<(), PublishError> {
    publish_cancellable(bytes,destination,modified,&crate::cancellation::Cancellation::default())
}

/// Check cancellation before staging and before starting the final publication step.
pub fn publish_cancellable(bytes: &[u8], destination: Destination<'_>, modified: Option<std::time::SystemTime>, cancellation: &crate::cancellation::Cancellation) -> Result<(), PublishError> {
    let mut committed = false;
    let result = (|| {
        if cancellation.is_cancelled() {return Err(io::Error::new(io::ErrorKind::Interrupted,"publication cancelled"));}
        let (dir, target) = match &destination {
            Destination::New(path) => split(path)?,
            Destination::Replace(source) => (source.dir.try_clone()?, source.name.clone()),
        };
        let mut pending = Pending::create(dir)?;
        pending.file.write_all(bytes)?;
        if let Some(modified) = modified { pending.file.set_modified(modified)?; }
        if let Destination::Replace(source) = &destination { keep_access(&source.file, &pending.file)?; }
        pending.file.flush()?;
        pending.file.sync_all()?;
        if cancellation.is_cancelled() {return Err(io::Error::new(io::ErrorKind::Interrupted,"publication cancelled"));}
        let result = match &destination {
            Destination::New(_) => {
                if rename_new_exclusive_when_supported(&pending.dir,&pending.name,&target)? {
                    pending.settled=true;
                    0
                } else {
                    // SAFETY: directory descriptors and both NUL-terminated names remain live. linkat fails atomically if target exists.
                    unsafe { libc::linkat(pending.dir.as_raw_fd(), pending.name.as_ptr(), pending.dir.as_raw_fd(), target.as_ptr(), 0) }
                }
            },
            Destination::Replace(source) => {
                source.verify()?;
                pending.replace(&target)?;
                0
            },
        };
        if result < 0 { return Err(io::Error::last_os_error()); }
        committed = true;
        if !pending.settled {
            // SAFETY: this name is owned by pending.
            let removed = unsafe { libc::unlinkat(pending.dir.as_raw_fd(), pending.name.as_ptr(), 0) };
            if removed < 0 { return Err(io::Error::last_os_error()); }
            pending.settled = true;
        }
        pending.dir.sync_all()?;
        Ok(())
    })();
    result.map_err(|cause| PublishError { committed, cause })
}

/// Resolve a destination parent without following symlinks and return a native path key.
pub fn destination_key(path: &Path) -> io::Result<PathBuf> {
    let name=path.file_name().ok_or_else(||io::Error::other("missing filename"))?;
    let mut ancestor=path.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let mut missing=Vec::new();
    let dir=loop {
        match directory(ancestor) {
            Ok(dir)=>break dir,
            Err(error) if error.kind()==io::ErrorKind::NotFound=>{
                missing.push(ancestor.file_name().ok_or_else(||io::Error::other("invalid destination ancestor"))?);
                ancestor=ancestor.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(Path::new("."));
            },
            Err(error)=>return Err(error),
        }
    };
    let mut key=ancestor.canonicalize()?;
    for part in missing.into_iter().rev() { key.push(collision_name(&dir,part)?); }
    Ok(key.join(collision_name(&dir,name)?))
}

/// Create destination ancestors without traversing symlinks.
pub fn create_parent(path: &Path) -> io::Result<()> {
    let parent=path.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let mut dir=File::open(if parent.is_absolute() { "/" } else { "." })?;
    for component in parent.components() {
        match component {
            Component::RootDir|Component::CurDir=>{},
            Component::Normal(name)=>{
                let encoded=cstring(name)?;
                // SAFETY: directory fd and NUL-terminated name are live; no pointers are retained.
                let created=unsafe { libc::mkdirat(dir.as_raw_fd(),encoded.as_ptr(),0o755) };
                if created<0 { let error=io::Error::last_os_error(); if error.kind()!=io::ErrorKind::AlreadyExists { return Err(error); } }
                dir=open_at(&dir,name,libc::O_RDONLY|libc::O_DIRECTORY)?;
            },
            Component::ParentDir=>{ dir=open_at(&dir,OsStr::new(".."),libc::O_RDONLY|libc::O_DIRECTORY)?; },
            _=>return Err(io::Error::new(io::ErrorKind::InvalidInput,"unsupported path component")),
        }
    }
    Ok(())
}

/// Native directory entry inspected without following links.
pub struct DirectoryEntry {
    /// Entry name relative to its directory.
    pub name: std::ffi::OsString,
    /// Device and inode from the no-follow directory entry.
    pub file_id: (u64,u64),
    /// Entry is a directory.
    pub directory: bool,
    /// Entry is a regular file.
    pub file: bool,
    /// Entry is a symlink.
    pub symlink: bool,
}
/// Read a directory through a no-follow handle. Returned names are sorted natively.
pub fn read_directory(path:&Path)->io::Result<Vec<DirectoryEntry>> {
    use std::os::fd::IntoRawFd;
    struct Entries(*mut libc::DIR);
    impl Drop for Entries { fn drop(&mut self) { // SAFETY: fdopendir owns this live stream exclusively.
        unsafe {libc::closedir(self.0);}
    } }
    let fd=directory(path)?.into_raw_fd();
    // SAFETY: fd is an owned directory descriptor, transferred only on success.
    let raw=unsafe {libc::fdopendir(fd)};
    if raw.is_null() {let error=io::Error::last_os_error(); // SAFETY: failed fdopendir did not consume fd.
        unsafe {libc::close(fd);} return Err(error);}
    let entries=Entries(raw);let mut output=vec![];
    loop {
        // SAFETY: platform errno pointer is thread-local and valid for this thread.
        unsafe { *errno_pointer()=0; }
        // SAFETY: stream is live, uniquely owned, and not accessed by another thread.
        let entry=unsafe {libc::readdir(entries.0)};
        if entry.is_null() {let error=io::Error::last_os_error();if error.raw_os_error()!=Some(0) {return Err(error);}break;}
        // SAFETY: readdir supplies a NUL-terminated name valid until its next call.
        let name=unsafe {std::ffi::CStr::from_ptr((*entry).d_name.as_ptr())};
        if name.to_bytes()==b"."||name.to_bytes()==b".." {continue;}
        // SAFETY: stat is plain C data; fstatat initializes it on success.
        let mut stat:libc::stat=unsafe {std::mem::zeroed()};
        // SAFETY: live directory descriptor, entry name and output pointer; no link following.
        if unsafe {libc::fstatat(fd,name.as_ptr(),&mut stat,libc::AT_SYMLINK_NOFOLLOW)}<0 {return Err(io::Error::last_os_error());}
        let kind=stat.st_mode & libc::S_IFMT;
        output.push(DirectoryEntry {file_id:(stat.st_dev as u64,stat.st_ino as u64),name:OsStr::from_bytes(name.to_bytes()).to_owned(),directory:kind==libc::S_IFDIR,file:kind==libc::S_IFREG,symlink:kind==libc::S_IFLNK});
    }
    output.sort_by(|a,b|a.name.cmp(&b.name));Ok(output)
}
#[cfg(target_os="macos")]
fn errno_pointer()->*mut libc::c_int { // SAFETY: OS accessor returns this thread's errno location.
    unsafe {libc::__error()}
}
#[cfg(target_os="linux")]
fn errno_pointer()->*mut libc::c_int { // SAFETY: OS accessor returns this thread's errno location.
    unsafe {libc::__errno_location()}
}

#[cfg(target_os="macos")]
fn collision_name(directory:&File,name:&OsStr)->io::Result<std::ffi::OsString> {macos::name(directory,name)}
#[cfg(not(target_os="macos"))]
fn collision_name(_directory:&File,name:&OsStr)->io::Result<std::ffi::OsString> {Ok(name.to_owned())}

/// Resolve a regular directory's device and inode without following any symlinks.
pub fn directory_file_id(path:&Path)->io::Result<(u64,u64)> {
    let metadata=directory(path)?.metadata()?;Ok((metadata.dev(),metadata.ino()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let path = std::env::temp_dir().canonicalize().unwrap().join(format!("img-publication-{name}-{}", std::process::id()));
        std::fs::create_dir(&path).unwrap();
        path
    }

    fn replace(path: &Path) {
        let source = ReplacementSource::open(path).unwrap();
        publish(b"other", Destination::Replace(&source), None).unwrap();
        assert_eq!(std::fs::read(path).unwrap(), b"other");
    }

    #[test]
    fn a_published_file_leaves_its_temporary_name_to_others() {
        let scratch = scratch("name");
        let mut pending = Pending::create(directory(&scratch).unwrap()).unwrap();
        let name = scratch.join(OsStr::from_bytes(pending.name.as_bytes()));
        pending.replace(&cstring("photo".as_ref()).unwrap()).unwrap();
        // A process with the same number, in another container, stages its own file.
        std::fs::write(&name, "another photo").unwrap();
        drop(pending);
        assert_eq!(std::fs::read(&name).unwrap(), b"another photo");
        std::fs::remove_dir_all(&scratch).unwrap();
    }

    #[test]
    fn a_group_that_cannot_be_kept_leaves_no_rights_to_another() {
        assert_eq!(access_mode(0o106_640, true, true, false), 0o6640);
        assert_eq!(access_mode(0o106_640, false, false, false), 0o600);
        assert_eq!(access_mode(0o100_664, true, false, false), 0o644);
        assert_eq!(access_mode(0o100_660, true, false, true), 0o660, "the limit of a list");
    }

    #[test]
    fn a_replacement_keeps_owner_group_and_mode() {
        let scratch = scratch("owner");
        let path = scratch.join("source");
        std::fs::write(&path, "bytes").unwrap();
        // SAFETY: geteuid has no arguments or failure.
        if unsafe { libc::geteuid() } == 0 { std::os::unix::fs::chown(&path, Some(1234), Some(2345)).unwrap(); }
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o640)).unwrap();
        let access = |metadata: Metadata| (metadata.uid(), metadata.gid(), metadata.mode());
        let before = access(path.metadata().unwrap());
        replace(&path);
        assert_eq!(access(path.metadata().unwrap()), before);
        std::fs::remove_dir_all(&scratch).unwrap();
    }

    #[test]
    #[cfg(target_os="linux")]
    fn a_replacement_keeps_the_access_control_list_and_takes_none_from_the_folder() {
        const NOBODY: u32 = u32::MAX;
        fn list(entries: &[(u16, u16, u32)]) -> Vec<u8> {
            let mut bytes = 2u32.to_le_bytes().to_vec();
            for (tag, rights, number) in entries {
                bytes.extend([tag.to_le_bytes(), rights.to_le_bytes()].concat());
                bytes.extend(number.to_le_bytes());
            }
            bytes
        }
        fn set(path: &Path, name: &std::ffi::CStr, value: &[u8]) -> io::Result<()> {
            let path = cstring(path.as_os_str())?;
            // SAFETY: both names and the value are live for the call.
            if unsafe { libc::setxattr(path.as_ptr(), name.as_ptr(), value.as_ptr().cast(), value.len(), 0) } < 0 { return Err(io::Error::last_os_error()); }
            Ok(())
        }
        fn get(path: &Path) -> Option<Vec<u8>> {
            let path = cstring(path.as_os_str()).unwrap();
            let mut value = vec![0u8; 1024];
            // SAFETY: both names are live and the buffer is writable for its length.
            let length = unsafe { libc::getxattr(path.as_ptr(), c"system.posix_acl_access".as_ptr(), value.as_mut_ptr().cast(), value.len()) };
            (length >= 0).then(|| { value.truncate(length as usize); value })
        }
        let scratch = scratch("list");
        let path = scratch.join("source");
        std::fs::write(&path, "bytes").unwrap();
        // Another user may read and write, and the owning group may do nothing.
        let guest = list(&[(0x01, 6, NOBODY), (0x02, 6, 1001), (0x04, 0, NOBODY), (0x10, 6, NOBODY), (0x20, 0, NOBODY)]);
        match set(&path, c"system.posix_acl_access", &guest) {
            Err(error) if error.raw_os_error() == Some(libc::ENOTSUP) => { std::fs::remove_dir_all(&scratch).unwrap(); return; },
            result => result.unwrap(),
        }
        replace(&path);
        assert_eq!(get(&path), Some(guest.clone()));

        let private = scratch.join("private");
        std::fs::write(&private, "bytes").unwrap();
        std::fs::set_permissions(&private, std::fs::Permissions::from_mode(0o640)).unwrap();
        set(&scratch, c"system.posix_acl_default", &guest).unwrap();
        replace(&private);
        assert_eq!((get(&private), private.metadata().unwrap().mode() & 0o7777), (None, 0o640));

        let mut shrunk = list(&[(0x01, 6, NOBODY), (0x02, 6, 1001), (0x04, 6, NOBODY), (0x10, 6, NOBODY), (0x20, 4, NOBODY)]);
        shrink_owning_group(&mut shrunk);
        assert_eq!(shrunk, list(&[(0x01, 6, NOBODY), (0x02, 6, 1001), (0x04, 4, NOBODY), (0x10, 6, NOBODY), (0x20, 4, NOBODY)]));
        std::fs::remove_dir_all(&scratch).unwrap();
    }

    #[test]
    fn dropping_a_replacement_source_releases_its_lock_while_a_copy_of_the_descriptor_is_open() {
        let scratch = std::env::temp_dir().canonicalize().unwrap().join(format!("img-publication-{}", std::process::id()));
        std::fs::create_dir(&scratch).unwrap();
        let path = scratch.join("source");
        std::fs::write(&path, "bytes").unwrap();
        let source = ReplacementSource::open(&path).unwrap();
        let copy = source.source.dir.try_clone().unwrap();
        publish(b"other", Destination::Replace(&source), None).unwrap();
        assert_eq!(ReplacementSource::open(&path).err().unwrap().kind(), io::ErrorKind::WouldBlock);
        drop(source);
        assert!(ReplacementSource::open(&path).is_ok());
        drop(copy);
        std::fs::remove_dir_all(&scratch).unwrap();
    }
}
