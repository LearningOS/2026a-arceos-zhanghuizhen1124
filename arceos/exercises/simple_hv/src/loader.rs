
use std::fs::File;
use std::io::{self, Read};
use axhal::paging::MappingFlags;
use axhal::mem::PAGE_SIZE_4K;
use axmm::AddrSpace;
use crate::VM_ENTRY;

pub fn load_vm_image(fname: &str, uspace: &mut AddrSpace) -> io::Result<()> {
    let mut file = File::open(fname)?;
    let mut buf = [0u8; PAGE_SIZE_4K];
    let n = file.read(&mut buf)?;
    uspace.map_alloc(VM_ENTRY.into(), PAGE_SIZE_4K,
        MappingFlags::READ | MappingFlags::WRITE | MappingFlags::EXECUTE | MappingFlags::USER, true)?;
    uspace.write(VM_ENTRY.into(), &buf[..n])
}
