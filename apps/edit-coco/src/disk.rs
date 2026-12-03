//! Color Computer disk images (.DSK, .JVC, .VDK, .DMK, .SDF, .OS9) for
//! File > Open from Image and Save to Image, using the coco-disk crate:
//! RS-DOS (Disk BASIC), OS-9 and DragonDOS.

use coco_disk::{
    Container, DiskImage, EntryKind, Error, FileSystem, FileType, Layout, Volume, WriteOptions,
};
use retro_core::disk::{
    DateTime, DiskEntry, DiskError, DiskErrorKind, DiskImages, DiskResult, DiskSize, DiskVolume,
};

/// OS-9's separator between a directory and what's in it.
const SEPARATOR: u8 = b'/';

/// The types a file can be saved as on an RS-DOS disk, in the order Save
/// to Image shows them: a tokenized BASIC program, ASCII text, binary data
/// and a machine-language program.
const RSDOS_TYPES: [&str; 4] = ["BAS", "TXT", "DAT", "BIN"];

pub struct CocoDisks;

/// The kinds of image file, by extension; New Image's choice indexes
/// this list, [`CONTAINERS`] gives each one's kind.
const EXTENSIONS: &[&str] = &["DSK", "JVC", "VDK", "DMK", "SDF", "OS9", "IMG"];
const CONTAINERS: [Container; 7] = [
    Container::Raw,
    Container::Jvc,
    Container::Vdk,
    Container::Dmk,
    Container::Sdf,
    Container::Raw,
    Container::Raw,
];

/// New Image's file systems, then each one's disks.
const SYSTEMS: &[&str] = &["RS-DOS", "OS-9", "DragonDOS"];
const RSDOS_SIZES: &[DiskSize] = &[
    size("35 tracks, one side (160K)"),
    size("40 tracks, one side (180K)"),
    size("80 tracks, one side (360K)"),
    size("2 x 35 tracks, two disks on one image"),
    size("2 x 40 tracks, two disks on one image"),
    size("2 x 80 tracks, two disks on one image"),
];
const OS9_SIZES: &[DiskSize] = &[
    size("35 tracks, one side (315K)"),
    size("40 tracks, one side (360K)"),
    size("40 tracks, two sides (720K)"),
    size("80 tracks, two sides (1.4M)"),
];
const DRAGON_SIZES: &[DiskSize] = &[
    size("40 tracks, one side (180K)"),
    size("80 tracks, one side (360K)"),
    size("40 tracks, two sides (360K)"),
    size("80 tracks, two sides (720K)"),
];
const fn size(label: &'static str) -> DiskSize {
    DiskSize {
        label,
        sector_size: Some(256),
    }
}

const RSDOS_LAYOUTS: [Layout; 6] = [
    Layout::RsDos35,
    Layout::RsDos40,
    Layout::RsDos80,
    Layout::RsDosDs35,
    Layout::RsDosDs40,
    Layout::RsDosDs80,
];
const OS9_LAYOUTS: [Layout; 4] = [
    Layout::Os9Ss35,
    Layout::Os9Ss40,
    Layout::Os9Ds40,
    Layout::Os9Ds80,
];
const DRAGON_LAYOUTS: [Layout; 4] = [
    Layout::DragonDos40,
    Layout::DragonDos80,
    Layout::DragonDosDs40,
    Layout::DragonDosDs80,
];

fn error(e: Error) -> DiskError {
    let kind = match e {
        Error::AlreadyExists(_) => DiskErrorKind::AlreadyExists,
        Error::Protected(_) => DiskErrorKind::Locked,
        Error::NotFound(_) => DiskErrorKind::NotFound,
        _ => DiskErrorKind::Other,
    };
    DiskError::new(kind, e.to_string())
}

fn volume(vol: Volume) -> DiskResult<Box<dyn DiskVolume>> {
    match vol.file_system() {
        FileSystem::Raw => Err(DiskError::other(
            "the disk has no file system the editor knows (RS-DOS, OS-9 or \
             DragonDOS): it may be unformatted, or a game's own disk",
        )),
        _ if !vol.features().files => Err(DiskError::other(format!(
            "the disk's {} file system can't be read yet",
            vol.file_system().name()
        ))),
        _ => {
            let mut vol = vol;
            // Names are typed in capitals, as BASIC does.
            vol.set_auto_uppercase(true);
            Ok(Box::new(CocoVolume(vol)))
        }
    }
}

impl DiskImages for CocoDisks {
    fn name(&self) -> &'static str {
        "Color Computer disk images"
    }

    fn extensions(&self) -> &'static [&'static str] {
        EXTENSIONS
    }

    fn open(&self, bytes: &[u8]) -> DiskResult<Box<dyn DiskVolume>> {
        volume(Volume::open(DiskImage::from_bytes(bytes).map_err(error)?).map_err(error)?)
    }

    /// Two when it holds an RS-DOS disk on each of two sides (the front
    /// and the back of a double-sided drive).
    fn volumes(&self, bytes: &[u8]) -> u32 {
        if two_sided(bytes).is_some() { 2 } else { 1 }
    }

    fn open_side(&self, bytes: &[u8], side: u32) -> DiskResult<Box<dyn DiskVolume>> {
        let image = match two_sided(bytes) {
            Some(image) => image,
            None => DiskImage::from_bytes(bytes).map_err(error)?,
        };
        volume(Volume::open_side(image, side).map_err(error)?)
    }

    fn new_systems(&self) -> &'static [&'static str] {
        SYSTEMS
    }

    fn new_sizes(&self, system: usize) -> &'static [DiskSize] {
        match system {
            0 => RSDOS_SIZES,
            1 => OS9_SIZES,
            _ => DRAGON_SIZES,
        }
    }

    /// Only OS-9 disks have a name.
    fn has_volume_name(&self, system: usize) -> bool {
        system == 1
    }

    fn volume_name_max(&self, _system: usize) -> usize {
        32
    }

    fn volume_name_label(&self) -> &'static str {
        "Disk name:"
    }

    /// VDK is the Dragon's image type; OS-9 disks are raw (.DSK or .OS9).
    fn container_holds(&self, container: usize, _sector_size: usize) -> bool {
        CONTAINERS.get(container).is_some()
    }

    fn format(&self, new: &retro_core::disk::NewDisk) -> DiskResult<Box<dyn DiskVolume>> {
        let layouts: &[Layout] = match new.system {
            0 => &RSDOS_LAYOUTS,
            1 => &OS9_LAYOUTS,
            _ => &DRAGON_LAYOUTS,
        };
        let layout = *layouts
            .get(new.size)
            .ok_or_else(|| DiskError::other("no such disk"))?;
        let container = *CONTAINERS
            .get(new.container)
            .ok_or_else(|| DiskError::other("no such image type"))?;
        let name = if new.volume_name.is_empty() {
            b"NEW".to_vec()
        } else {
            new.volume_name.clone()
        };
        let options = coco_disk::FormatOptions::named(name);
        let vol = Volume::format_with(layout, container, &options).map_err(error)?;
        volume(vol)
    }
}

struct CocoVolume(Volume);

/// The image as a double-sided one, if it holds an RS-DOS disk on each
/// side. (A raw image doesn't say how many sides it has, so one that is
/// taken for single-sided is tried as double-sided too.)
fn two_sided(bytes: &[u8]) -> Option<DiskImage> {
    let image = DiskImage::from_bytes(bytes).ok()?;
    let image = if image.sides() == 2 {
        image
    } else {
        let mut two = image;
        two.set_sides(2).ok()?;
        two
    };
    (Volume::open_side(image.clone(), 0).is_ok() && Volume::open_side(image.clone(), 1).is_ok())
        .then_some(image)
}

/// `GAMES/PACMAN` from `["GAMES", "PACMAN"]`.
fn join(path: &[Vec<u8>]) -> Vec<u8> {
    path.join(&SEPARATOR)
}

/// An RS-DOS file's type as the editor's list shows it.
fn rsdos_kind(file_type: Option<FileType>, ascii: Option<bool>) -> &'static str {
    match (file_type, ascii) {
        (Some(FileType::Basic), _) => "BAS",
        (Some(FileType::Data), Some(true)) => "TXT",
        (Some(FileType::Data), _) => "DAT",
        (Some(FileType::MachineCode), _) => "BIN",
        (Some(FileType::Text), _) => "TXT",
        _ => "",
    }
}

impl DiskVolume for CocoVolume {
    /// "RS-DOS, 60 granules free (138,240 bytes)".
    fn info(&self) -> String {
        let fs = self.0.file_system().name();
        match (self.0.free_bytes(), self.0.file_system()) {
            (Ok(bytes), FileSystem::RsDos) => {
                let granules = self.0.free_granules().unwrap_or(0);
                format!("{fs}, {granules} granules free ({bytes} bytes)")
            }
            (Ok(bytes), _) => format!("{fs}, {bytes} bytes free"),
            (Err(_), _) => fs.to_string(),
        }
    }

    fn volume_name(&self) -> Option<Vec<u8>> {
        self.0.volume_name().filter(|n| !n.is_empty())
    }

    fn has_directories(&self) -> bool {
        self.0.features().directories
    }

    fn has_dates(&self) -> bool {
        false
    }

    /// The images have no write-protect flag (a read-only image file is
    /// treated as write-protected by the editor).
    fn write_protected(&self) -> bool {
        false
    }

    fn file_types(&self) -> &'static [&'static str] {
        if self.0.file_system() == FileSystem::RsDos {
            &RSDOS_TYPES
        } else {
            &[]
        }
    }

    /// RS-DOS and DragonDOS names are NAME.EXT; OS-9's are one name.
    fn names_have_extensions(&self) -> bool {
        self.0.file_system() != FileSystem::Os9
    }

    fn name_max(&self) -> usize {
        if self.0.file_system() == FileSystem::Os9 {
            29
        } else {
            12
        }
    }

    fn list(&self, dir: &[Vec<u8>]) -> DiskResult<Vec<DiskEntry>> {
        let entries = self.0.list(join(dir)).map_err(error)?;
        Ok(entries
            .into_iter()
            .map(|e| DiskEntry {
                is_dir: e.kind == EntryKind::Directory,
                size: e.size,
                sectors: e.sectors,
                locked: e.locked.unwrap_or(false),
                modified: None,
                damaged: e.damaged,
                kind: rsdos_kind(e.file_type, e.ascii).to_string(),
                name: e.name,
            })
            .collect())
    }

    fn read(&self, path: &[Vec<u8>]) -> DiskResult<Vec<u8>> {
        self.0.read(join(path)).map_err(error)
    }

    fn write(
        &mut self,
        path: &[Vec<u8>],
        data: &[u8],
        replace: bool,
        _when: Option<DateTime>,
        file_type: usize,
    ) -> DiskResult<()> {
        let options = match RSDOS_TYPES.get(file_type) {
            Some(&"BAS") => WriteOptions::rsdos(FileType::Basic, false),
            Some(&"TXT") => WriteOptions::rsdos(FileType::Data, true),
            Some(&"BIN") => WriteOptions::rsdos(FileType::MachineCode, false),
            _ => WriteOptions::rsdos(FileType::Data, false),
        };
        self.0.set_overwrite(replace);
        let done = self.0.write(join(path), data, &options).map_err(error);
        self.0.set_overwrite(false);
        done
    }

    fn make_dir(
        &mut self,
        path: &[Vec<u8>],
        _when: Option<DateTime>,
        _size: u32,
    ) -> DiskResult<()> {
        self.0
            .make_dir(join(path), &WriteOptions::default())
            .map_err(error)
    }

    fn rename(&mut self, path: &[Vec<u8>], new_name: &[u8]) -> DiskResult<()> {
        self.0.rename(join(path), new_name).map_err(error)
    }

    fn delete(&mut self, path: &[Vec<u8>]) -> DiskResult<()> {
        self.0.delete(join(path)).map_err(error)
    }

    fn check_name(&self, name: &[u8]) -> DiskResult<()> {
        self.0.check_name(name).map_err(error)
    }

    /// Printable ASCII, letters in capitals, but not the characters no
    /// name can have.
    fn name_char(&self, code: u8) -> Option<u8> {
        match code {
            b':' | b'/' | b'\\' | b'*' | b'?' | b'"' => None,
            0x21..=0x7E => Some(code.to_ascii_uppercase()),
            _ => None,
        }
    }

    fn to_bytes(&self) -> Vec<u8> {
        self.0.image().to_bytes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(names: &[&str]) -> Vec<Vec<u8>> {
        names.iter().map(|n| n.as_bytes().to_vec()).collect()
    }

    fn new_disk(system: usize, size: usize) -> Box<dyn DiskVolume> {
        CocoDisks
            .format(&retro_core::disk::NewDisk {
                system,
                size,
                sectors: 0,
                sector_size: 256,
                container: 0,
                volume_name: b"TEST".to_vec(),
                volume_id: Vec::new(),
            })
            .unwrap()
    }

    #[test]
    fn rsdos_write_read_and_types() {
        let mut vol = new_disk(0, 0);
        assert_eq!(vol.info(), "RS-DOS, 68 granules free (156672 bytes)");
        vol.write(&p(&["HELLO.BAS"]), b"\xff\x00\x02\x00\x00", false, None, 0)
            .unwrap();
        vol.write(&p(&["NOTES.TXT"]), b"HI\r", false, None, 1)
            .unwrap();
        let again = CocoDisks.open(&vol.to_bytes()).unwrap();
        let list = again.list(&[]).unwrap();
        let kinds: Vec<&str> = list.iter().map(|e| e.kind.as_str()).collect();
        assert_eq!(kinds, ["BAS", "TXT"]);
        assert_eq!(again.read(&p(&["NOTES.TXT"])).unwrap(), b"HI\r");
        let mut vol = again;
        let e = vol
            .write(&p(&["NOTES.TXT"]), b"X", false, None, 1)
            .unwrap_err();
        assert_eq!(e.kind, DiskErrorKind::AlreadyExists);
        vol.write(&p(&["NOTES.TXT"]), b"X", true, None, 1).unwrap();
        vol.rename(&p(&["NOTES.TXT"]), b"NEW.TXT").unwrap();
        vol.delete(&p(&["NEW.TXT"])).unwrap();
        assert_eq!(vol.list(&[]).unwrap().len(), 1);
    }

    #[test]
    fn two_sided_images_have_two_volumes() {
        let one = new_disk(0, 0).to_bytes();
        assert_eq!(CocoDisks.volumes(&one), 1);
        let two = new_disk(0, 3).to_bytes();
        assert_eq!(CocoDisks.volumes(&two), 2);
        // Each side is a disk of its own.
        let mut front = CocoDisks.open_side(&two, 0).unwrap();
        front
            .write(&p(&["FRONT.TXT"]), b"A", false, None, 1)
            .unwrap();
        let mut back = CocoDisks.open_side(&front.to_bytes(), 1).unwrap();
        assert!(back.list(&[]).unwrap().is_empty());
        back.write(&p(&["BACK.TXT"]), b"B", false, None, 1).unwrap();
        let front = CocoDisks.open_side(&back.to_bytes(), 0).unwrap();
        assert_eq!(front.list(&[]).unwrap().len(), 1);
    }

    #[test]
    fn os9_has_directories_and_a_name() {
        let mut vol = new_disk(1, 0);
        assert!(vol.has_directories());
        assert_eq!(vol.volume_name(), Some(b"TEST".to_vec()));
        vol.make_dir(&p(&["CMDS"]), None, 0).unwrap();
        vol.write(&p(&["CMDS", "HELLO"]), b"ABC", false, None, 0)
            .unwrap();
        assert_eq!(vol.read(&p(&["CMDS", "HELLO"])).unwrap(), b"ABC");
        assert!(vol.list(&[]).unwrap()[0].is_dir);
    }
}
