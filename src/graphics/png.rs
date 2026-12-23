//! Writes an image as a PNG file.
use super::image::Image;

const COMPRESSION: u8 = 6;

pub fn encode(image: &Image) -> Vec<u8> {
    let mut header = vec![];
    header.extend_from_slice(&(image.width as u32).to_be_bytes());
    header.extend_from_slice(&(image.height as u32).to_be_bytes());
    header.extend_from_slice(&[8, 2, 0, 0, 0]); // 8 bits per color, RGB, nothing special

    let mut data = Vec::with_capacity(image.height * (1 + 3 * image.width));
    for y in 0..image.height {
        data.push(0); // row without filter
        for pixel in image.row(y) {
            data.extend_from_slice(&pixel.to_be_bytes()[1..]);
        }
    }

    let mut file = b"\x89PNG\r\n\x1a\n".to_vec();
    add_chunk(&mut file, b"IHDR", &header);
    add_chunk(&mut file, b"IDAT", &miniz_oxide::deflate::compress_to_vec_zlib(&data, COMPRESSION));
    add_chunk(&mut file, b"IEND", b"");
    file
}

fn add_chunk(file: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    file.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let start = file.len();
    file.extend_from_slice(kind);
    file.extend_from_slice(data);
    let checksum = crc32(&file[start..]);
    file.extend_from_slice(&checksum.to_be_bytes());
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            let carry = crc & 1;
            crc >>= 1;
            if carry == 1 {
                crc ^= 0xedb8_8320;
            }
        }
    }
    !crc
}
