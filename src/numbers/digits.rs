use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// As many bytes `write_integer` may write, also those behind the last digit.
pub const INTEGER_SPACE: usize = 1 + 2 + 8;

/// The eight digits of a number below 100,000,000, the first one in the lowest byte.
#[inline(always)]
pub fn eight_digits(number: u32) -> u64 {
    let high = number / 10_000;
    let fours = high as u64 | (number.wrapping_sub(high.wrapping_mul(10_000)) as u64) << 32;
    let hundreds = fours.wrapping_mul(10_486) >> 20 & 0x7f_0000_007f;
    let twos = hundreds.wrapping_add(fours.wrapping_sub(hundreds.wrapping_mul(100)) << 16);
    let tens = twos.wrapping_mul(103) >> 10 & 0x000f_000f_000f_000f;
    tens.wrapping_add(twos.wrapping_sub(tens.wrapping_mul(10)) << 8)
}

/// Writes the digits of a number, with a minus before them if it is negative, and gives the place behind them.
#[inline(always)]
pub unsafe fn write_integer(to: *mut u8, number: i32) -> *mut u8 {
    let mut to = to;
    let mut rest = number as u32;
    if rest < 10 {
        *to = b'0'.wrapping_add(rest as u8);
        return to.wrapping_add(1);
    }
    if number < 0 {
        *to = b'-';
        to = to.wrapping_add(1);
        rest = rest.wrapping_neg();
    }
    let ascii = 0x3030_3030_3030_3030;
    if rest >= 100_000_000 {
        let first = rest / 100_000_000;
        rest = rest.wrapping_sub(first.wrapping_mul(100_000_000));
        if first >= 10 {
            *to = b'0'.wrapping_add((first / 10) as u8);
            to = to.wrapping_add(1);
        }
        *to = b'0'.wrapping_add((first % 10) as u8);
        to.wrapping_add(1).cast::<u64>().write_unaligned(eight_digits(rest) | ascii);
        return to.wrapping_add(9);
    }
    // At least one digit isn't zero.
    let digits = eight_digits(rest);
    let zeros = digits.trailing_zeros() >> 3;
    to.cast::<u64>().write_unaligned((digits | ascii) >> (zeros << 3));
    to.wrapping_add(8usize.wrapping_sub(zeros as usize))
}
