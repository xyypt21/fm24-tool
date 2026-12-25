//! 内存缓冲区解析的测试。

use super::decode_u16;

#[test]
fn decode_u16_reads_little_endian_from_buffer() {
    let bytes = [0x34, 0x12, 0xFF];
    assert_eq!(decode_u16(&bytes, 0), 0x1234);
    assert_eq!(decode_u16(&bytes, 1), 0xFF12);
}
