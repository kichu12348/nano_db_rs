use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};

pub const PAGE_SIZE: usize = 4096;

pub struct Pager {
    file: File,
    pub file_size: u64,
}

impl Pager {
    pub fn open_pager(path: &str) -> io::Result<Self> {
        let file: File = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(path)?;

        let file_size: u64 = file.metadata()?.len();

        Ok(Self {
            file: file,
            file_size: file_size,
        })
    }

    pub fn write_page(&mut self, page_num: u32, data: &[u8]) -> io::Result<()> {
        if data.len() != PAGE_SIZE {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "data must be exactly one page",
            ));
        }

        let offset: u64 = page_num as u64 * PAGE_SIZE as u64;

        self.file.seek(SeekFrom::Start(offset))?;

        self.file.write_all(data)?;
        let end_pos: u64 = offset + PAGE_SIZE as u64;
        if end_pos > self.file_size {
            self.file_size = end_pos;
        }

        Ok(())
    }

    pub fn read_page(&mut self, page_num: u32) -> io::Result<Vec<u8>> {
        let offset = page_num as u64 * PAGE_SIZE as u64;

        if offset >= self.file_size {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "page doesnt exist",
            ));
        }

        self.file.seek(SeekFrom::Start(offset))?;

        let mut buffer = vec![0u8; PAGE_SIZE];
        self.file.read_exact(&mut buffer)?;
        Ok(buffer)
    }
}
