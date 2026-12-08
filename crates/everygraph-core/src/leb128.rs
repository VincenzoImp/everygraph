// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Unsigned LEB128 integers of at most 64 bits: seven bits a byte, low bits first, the
//! high bit set on every byte but the last (Thrift's varints, the directories of
//! `PMTiles`).

/// The most bytes a 64-bit integer takes.
pub const MAX_BYTES: usize = 10;

/// Why [`read`] found no integer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leb128Error {
    /// The bytes end inside the integer.
    End,
    /// The integer does not fit in 64 bits.
    TooLarge,
}

/// The integer at `*at` of `bytes`; `*at` moves past it.
///
/// # Errors
///
/// [`Leb128Error::End`] if the bytes end inside it, [`Leb128Error::TooLarge`] if it does
/// not fit in 64 bits.
pub fn read(bytes: &[u8], at: &mut usize) -> Result<u64, Leb128Error> {
    let mut value = 0_u64;
    for shift in (0..64).step_by(7) {
        let b = *bytes.get(*at).ok_or(Leb128Error::End)?;
        *at += 1;
        let bits = u64::from(b & 0x7f);
        if shift == 63 && bits > 1 {
            return Err(Leb128Error::TooLarge);
        }
        value |= bits << shift;
        if b & 0x80 == 0 {
            return Ok(value);
        }
    }
    Err(Leb128Error::TooLarge)
}

/// The bytes of `value`, at the start of `out`.
pub fn encode(mut value: u64, out: &mut [u8; MAX_BYTES]) -> &[u8] {
    let mut n = 0;
    while value >= 0x80 {
        out[n] = (value & 0x7f) as u8 | 0x80;
        value >>= 7;
        n += 1;
    }
    out[n] = (value & 0x7f) as u8;
    &out[..=n]
}

/// Appends `value` to `out`.
pub fn write(out: &mut Vec<u8>, value: u64) {
    out.extend_from_slice(encode(value, &mut [0; MAX_BYTES]));
}
