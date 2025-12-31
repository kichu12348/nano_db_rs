mod pager;

use std::io;

use pager::pager::Pager;

use crate::pager::{pager::PAGE_SIZE, pager_manager::DbHeader};

fn main() -> io::Result<()> {
    let mut p = Pager::open_pager("test.db")?;

    let mut buff = vec![0u8; 4096];

    let header = DbHeader {
        magic: [b'A', b'A', b'M', b'N'],
        version: 1,
        page_size: PAGE_SIZE as u32,
        page_count: 1,
        free_list: 0,
    };

    p.write_header(&header)?;

    p.read_header()?;

    let data = b"hello world";

    buff[..data.len()].copy_from_slice(data);

    p.write_page(1, &buff)?;

    let res = p.read_page(1)?;

    println!("{}", String::from_utf8_lossy(&res[2..]));

    Ok(())
}
