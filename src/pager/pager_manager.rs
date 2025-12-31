use std::io::Result;

use crate::pager::pager::{PAGE_SIZE, Pager};

pub struct DbHeader {
    pub magic: [u8; 4],
    pub version: u16,
    pub page_size: u32,
    pub page_count: u32,
    pub free_list: u32,
}

impl Pager {
    pub fn write_header(&mut self, h: &DbHeader) -> Result<()> {
        let mut buff = vec![0u8; PAGE_SIZE];

        buff[0..4].copy_from_slice(&h.magic);
        buff[4..6].copy_from_slice(&h.version.to_le_bytes());
        buff[6..10].copy_from_slice(&h.page_size.to_le_bytes());
        buff[10..14].copy_from_slice(&h.page_count.to_be_bytes());
        buff[14..18].copy_from_slice(&h.free_list.to_le_bytes());

        self.write_page(0, &buff)?;

        Ok(())
    }

    pub fn read_header(&mut self) -> Result<DbHeader> {
        let page = self.read_page(0)?;

        Ok(DbHeader {
            magic: page[0..4].try_into().unwrap(),
            version: u16::from_le_bytes(page[4..6].try_into().unwrap()),
            page_size: u32::from_le_bytes(page[6..10].try_into().unwrap()),
            page_count: u32::from_le_bytes(page[10..14].try_into().unwrap()),
            free_list: u32::from_le_bytes(page[14..18].try_into().unwrap()),
        })
    }
}
