//! 内存缓冲区解析的测试。

use super::read_u16;

#[test]
fn read_u16_decodes_little_endian_from_buffer() {
    let bytes = [0x34, 0x12, 0xFF];
    assert_eq!(read_u16(&bytes, 0), 0x1234);
    assert_eq!(read_u16(&bytes, 1), 0xFF12);
}
