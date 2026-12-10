//! Zero-compression DEFLATE Stored-Block RGBA PNG encoder (0ms zlib in wasmi)
//! + Base64 encoder for filterless vector-clip SVG wrapping.

const fn make_crc_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut n = 0usize;
    while n < 256 {
        let mut c = n as u32;
        let mut k = 0;
        while k < 8 {
            c = if (c & 1) != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
            k += 1;
        }
        table[n] = c;
        n += 1;
    }
    table
}

const CRC_TABLE: [u32; 256] = make_crc_table();

fn crc32_two(a: &[u8], b: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in a {
        crc = CRC_TABLE[((crc ^ byte as u32) & 0xFF) as usize] ^ (crc >> 8);
    }
    for &byte in b {
        crc = CRC_TABLE[((crc ^ byte as u32) & 0xFF) as usize] ^ (crc >> 8);
    }
    !crc
}

fn adler32_update(mut s1: u32, mut s2: u32, data: &[u8]) -> (u32, u32) {
    const MOD: u32 = 65521;
    for chunk in data.chunks(5552) {
        for &b in chunk {
            s1 += b as u32;
            s2 += s1;
        }
        s1 %= MOD;
        s2 %= MOD;
    }
    (s1, s2)
}

fn write_chunk(out: &mut Vec<u8>, tag: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(tag);
    out.extend_from_slice(data);
    out.extend_from_slice(&crc32_two(tag, data).to_be_bytes());
}

pub fn encode_rgba_stored_png(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let row_bytes = (width as usize) * 4;
    let raw_len = (row_bytes + 1) * (height as usize);
    let num_blocks = (raw_len + 65534) / 65535;
    let zlib_len = 2 + raw_len + num_blocks * 5 + 4;

    let mut out = Vec::with_capacity(8 + 25 + 12 + zlib_len + 12);
    out.extend_from_slice(b"\x89PNG\r\n\x1a\n");

    let mut ihdr = [0u8; 13];
    ihdr[0..4].copy_from_slice(&width.to_be_bytes());
    ihdr[4..8].copy_from_slice(&height.to_be_bytes());
    ihdr[8] = 8;
    ihdr[9] = 6;
    write_chunk(&mut out, b"IHDR", &ihdr);

    let mut zlib = Vec::with_capacity(zlib_len);
    zlib.push(0x78);
    zlib.push(0x01);

    let mut s1 = 1u32;
    let mut s2 = 0u32;
    let mut block_buf = Vec::with_capacity(65535);
    let mut remaining = raw_len;

    let flush_block = |zlib: &mut Vec<u8>, buf: &mut Vec<u8>, is_final: bool| {
        let len = buf.len() as u16;
        zlib.push(if is_final { 1 } else { 0 });
        zlib.extend_from_slice(&len.to_le_bytes());
        zlib.extend_from_slice(&(!len).to_le_bytes());
        zlib.extend_from_slice(buf);
        buf.clear();
    };

    for y in 0..(height as usize) {
        let row = &rgba[y * row_bytes..(y + 1) * row_bytes];
        let (ns1, ns2) = adler32_update(s1, s2, &[0u8]);
        let (ns1, ns2) = adler32_update(ns1, ns2, row);
        s1 = ns1;
        s2 = ns2;

        if block_buf.len() == 65535 {
            flush_block(&mut zlib, &mut block_buf, false);
        }
        block_buf.push(0u8);
        remaining -= 1;

        let mut offset = 0;
        while offset < row.len() {
            let space = 65535 - block_buf.len();
            let take = space.min(row.len() - offset);
            block_buf.extend_from_slice(&row[offset..offset + take]);
            offset += take;
            remaining -= take;
            if block_buf.len() == 65535 && remaining > 0 {
                flush_block(&mut zlib, &mut block_buf, false);
            }
        }
    }
    flush_block(&mut zlib, &mut block_buf, true);
    zlib.extend_from_slice(&((s2 << 16) | s1).to_be_bytes());
    write_chunk(&mut out, b"IDAT", &zlib);
    write_chunk(&mut out, b"IEND", &[]);
    out
}

pub fn base64_encode(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((data.len() + 2) / 3 * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((triple >> 6) & 0x3F) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(triple & 0x3F) as usize] as char
        } else {
            '='
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stored_png_roundtrip_bit_exact() {
        let w = 97u32;
        let h = 63u32;
        let mut rgba = vec![0u8; (w * h * 4) as usize];
        for (i, b) in rgba.iter_mut().enumerate() {
            *b = ((i * 37 + 13) % 256) as u8;
        }
        let encoded = encode_rgba_stored_png(w, h, &rgba);
        let decoder = png::Decoder::new(encoded.as_slice());
        let mut reader = decoder.read_info().unwrap();
        let mut decoded = vec![0u8; reader.output_buffer_size()];
        let info = reader.next_frame(&mut decoded).unwrap();
        assert_eq!((info.width, info.height), (w, h));
        assert_eq!(&decoded[..info.buffer_size()], rgba.as_slice());
    }
}
