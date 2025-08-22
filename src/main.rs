use anyhow::{bail, Result};
use std::fs::File;
use std::io::{prelude::*, SeekFrom};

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
            println!("number of tables: {}", page_header.num_cells);
        }
        ".tables" => {
            let mut file = File::open(&args[1])?;
            // skip db header
            file.seek(SeekFrom::Start(100))?;
            let page_header = PageHeader::read(&mut file)?;
        }
        _ => bail!("Missing or invalid command passed: {command}"),
    }

    Ok(())
}

struct Sqlite {
    file: File,
    header: DbHeader,
    pages: todo!(),
}

struct DbHeader {
    header_string: [u8; 16],
    page_size: u16,
    file_format_write_version: u8,
    file_format_read_version: u8,
    reserved_space: u8,
    max_embedded_payload_fraction: u8,
    min_embedded_payload_fraction: u8,
    leaf_payload_fraction: u8,
    file_change_counter: u32,
    database_size_pages: u32,
    first_freelist_page: u32,
    number_of_freelist_pages: u32,
    schema_cookie: u32,
    schema_format_number: u32,
    default_page_cache_size: u32,
    largest_root_btree_page_number: u32,
    database_text_encoding: u32,
    user_version: u32,
    incremental_vacuum_mode: u32,
    application_id: u32,
    reserved: [u8; 20],
    version_valid_for: u32,
    sqlite_version_number: u32,
}

#[allow(unused)]
struct PageHeader {
    page_type: u8,
    first_freeblock_offset: u16,
    num_cells: u16,
    cell_content_area_offset: u16,
    num_fragmented_free_bytes: u8,
    rightmost_child: Option<u32>,
}

#[repr(u8)]
#[derive(PartialEq)]
enum PageType {
    InteriorIndex = 0x02,
    InteriorTable = 0x05,
    LeafIndex = 0x0a,
    LeafTable = 0x0d,
}

impl TryFrom<u8> for PageType {
    type Error = anyhow::Error;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        use PageType::*;
        Ok(match value {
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
            num_cells,
            cell_content_area_offset,
            num_fragmented_free_bytes,
        ) = (
            buf[0],
            u16::from_be_bytes([buf[1], buf[2]]),
            u16::from_be_bytes([buf[3], buf[4]]),
            u16::from_be_bytes([buf[5], buf[6]]),
            buf[7],
        );

        let rightmost_child = if matches!(
            PageType::try_from(page_type)?,
            PageType::InteriorIndex | PageType::InteriorTable
        ) {
            let mut buf = [0; 4];
            file.read_exact(&mut buf)?;
            Some(u32::from_be_bytes(buf))
        } else {
            None
        };

        Ok(PageHeader {
            page_type,
            first_freeblock_offset,
            num_cells,
            cell_content_area_offset,
            num_fragmented_free_bytes,
            rightmost_child,
        })
    }
}
