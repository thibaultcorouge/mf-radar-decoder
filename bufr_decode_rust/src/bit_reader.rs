/// Extracts a specified number of bits from a raw byte slice.
///
/// # Arguments
///
/// * `data` - A slice of bytes representing the binary data (e.g., BUFR file content).
/// * `start_bit` - The absolute bit offset from where to start reading.
/// * `n_bits` - The number of consecutive bits to extract (up to 64).
///
/// # Returns
///
/// * `u64` - The extracted bits represented as an unsigned 64-bit integer.
pub fn extract_bits(data: &[u8], start_bit: usize, n_bits: usize) -> u64 {
    if n_bits == 0 {
        return 0;
    }
    
    let mut result = 0;
    
    for i in 0..n_bits {
        let byte_idx = (start_bit + i) / 8;
        let bit_idx = 7 - ((start_bit + i) % 8);
        
        let bit = (data[byte_idx] >> bit_idx) & 1;
        result = (result << 1) | (bit as u64);
    }
    
    result
}
