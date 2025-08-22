use anyhow::{bail, Result};
use std::fs::File;
use std::io::prelude::*;

#[allow(unused)]
struct PageHeader {
    page_type: PageType,
    first_freeblock_offset: u16,
    cell_count: u16,
    cell_content_offset: u16,
    num_fragmented_free_bytes: u8,
    rightmost_child: Option<u32>,
}

enum PageType {
    InteriorIndex, // 0x02
    InteriorTable, // 0x05
    LeafIndex,     // 0x0a
    LeafTable,     // 0x0d
}

impl PageType {
    fn identify(t: u8) -> Result<PageType> {
        use PageType::*;
        Ok(match t {
            0x02 => InteriorIndex,
            0x05 => InteriorTable,
            0x0a => LeafIndex,
            0x0d => LeafTable,
            other => bail!("Unknown page type: 0x{other:02x}"),
        })
    }
}

impl PageHeader {
    fn read(file: &mut impl Read) -> Result<PageHeader> {
        let mut buf = [0; 8];
        file.read_exact(&mut buf)?;

        let (
            page_type,
            first_freeblock_offset,
            cell_count,
            cell_content_offset,
            num_fragmented_free_bytes,
        ) = (
            PageType::identify(buf[0])?,
            u16::from_be_bytes([buf[1], buf[2]]),
            u16::from_be_bytes([buf[3], buf[4]]),
            u16::from_be_bytes([buf[5], buf[6]]),
            buf[7],
        );

        let rightmost_child =
            if matches!(page_type, PageType::InteriorIndex | PageType::InteriorTable) {
                let mut buf = [0; 4];
                file.read_exact(&mut buf)?;
                Some(u32::from_be_bytes(buf))
            } else {
                None
            };

        Ok(PageHeader {
            page_type,
            first_freeblock_offset,
            cell_count,
            cell_content_offset,
            num_fragmented_free_bytes,
            rightmost_child,
        })
    }
}

fn main() -> Result<()> {
    // Parse arguments
    let args = std::env::args().collect::<Vec<_>>();
    match args.len() {
        0 | 1 => bail!("Missing <database path> and <command>"),
        2 => bail!("Missing <command>"),
        _ => {}
    }

    // Parse command and act accordingly
    let command = &args[2];
    match command.as_str() {
        ".dbinfo" => {
            let mut file = File::open(&args[1])?;
            let mut db_header = [0; 100];
            file.read_exact(&mut db_header)?;
            let page_header = PageHeader::read(&mut file)?;

            // The page size is stored at the 16th byte offset, using 2 bytes in big-endian order
            let page_size = u16::from_be_bytes([db_header[16], db_header[17]]);

            // Print database page size
            println!("database page size: {page_size}");

            // Print number of tables
            println!("number of tables: {}", page_header.cell_count);
        }
        _ => bail!("Missing or invalid command passed: {command}"),
    }

    Ok(())
}
