use serde::Serialize;
use std::{
    fs, io,
    os::windows::{
        fs::{MetadataExt, OpenOptionsExt},
        io::AsRawHandle,
    },
    path::Path,
};
use windows::{
    Win32::{Foundation::HANDLE, Storage::FileSystem::*},
    core::HSTRING,
};

#[derive(Serialize)]
pub struct Disk {
    pub root: String,
    total: u64,
    pub free: u64,
    pub system: bool,
    kind: u32,
}
pub fn disks() -> Vec<Disk> {
    let mask = unsafe { GetLogicalDrives() };
    let sys = std::env::var("SystemDrive").unwrap_or_default();
    (0..26)
        .filter(|i| mask & (1 << i) != 0)
        .filter_map(|i| {
            let root = format!("{}:\\", (b'A' + i) as char);
            let name = HSTRING::from(&root);
            let kind = unsafe { GetDriveTypeW(&name) };
            if !matches!(kind, 2 | 3 | 5 | 6) {
                return None;
            }
            let (mut total, mut free) = (0, 0);
            unsafe { GetDiskFreeSpaceExW(&name, Some(&mut free), Some(&mut total), None) }.ok()?;
            Some(Disk {
                system: root[..2].eq_ignore_ascii_case(&sys),
                root,
                total,
                free,
                kind,
            })
        })
        .collect()
}

// Reparse, offline, recall on open or data access.
fn blocked(a: u32) -> bool {
    a & (0x400 | 0x1000 | 0x40000 | 0x400000) != 0
}
pub fn local(p: &Path) -> bool {
    use std::path::{Component, Prefix};
    p.is_absolute()
        && matches!(p.components().next(),Some(Component::Prefix(x)) if matches!(x.kind(),Prefix::Disk(_)|Prefix::VerbatimDisk(_)))
        && !p.components().any(|c| matches!(c, Component::ParentDir))
        && matches!(
            unsafe { GetDriveTypeW(&HSTRING::from(p.ancestors().last().unwrap().as_os_str())) },
            2 | 3 | 6
        )
}
pub fn safe(p: &Path) -> bool {
    local(p)
        && p.ancestors()
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .all(|x| fs::symlink_metadata(x).is_ok_and(|m| !blocked(m.file_attributes())))
}
pub fn allowed(m: &fs::Metadata) -> bool {
    !blocked(m.file_attributes())
}
pub struct Entry {
    pub id: [u8; 12],
    pub size: u64,
    pub allocated: Option<u64>,
    pub modified: i64,
}
pub fn inspect(path: &Path) -> io::Result<Entry> {
    let f = fs::OpenOptions::new()
        .access_mode(0x80)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT.0 | FILE_FLAG_OPEN_NO_RECALL.0)
        .open(path)?;
    let h = HANDLE(f.as_raw_handle());
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    let mut standard = FILE_STANDARD_INFO::default();
    unsafe { GetFileInformationByHandle(h, &mut info) }?;
    let index = (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow);
    if blocked(info.dwFileAttributes) || index == 0 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut id = [0; 12];
    id[..4].copy_from_slice(&info.dwVolumeSerialNumber.to_le_bytes());
    id[4..].copy_from_slice(&index.to_le_bytes());
    let allocated = unsafe {
        GetFileInformationByHandleEx(
            h,
            FileStandardInfo,
            (&raw mut standard).cast(),
            size_of::<FILE_STANDARD_INFO>() as u32,
        )
    }
    .ok()
    .and_then(|_| standard.AllocationSize.try_into().ok());
    let t = info.ftLastWriteTime;
    Ok(Entry {
        id,
        size: (u64::from(info.nFileSizeHigh) << 32) | u64::from(info.nFileSizeLow),
        allocated,
        modified: (((u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime)) / 10000000)
            as i64
            - 11644473600,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn attributes() {
        for flag in [0x400, 0x1000, 0x40000, 0x400000] {
            assert!(blocked(flag))
        }
        assert!(!blocked(0x20));
    }
    #[test]
    fn traversal() {
        assert!(!local(Path::new(r"C:\test\..\other")));
        assert!(!local(Path::new(r"\\server\drive")));
    }
}
