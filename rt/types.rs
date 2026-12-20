//! Types of C++ that have no counterpart, only as much as declarations need: they have the right size, and can be copied.

/// `__float128`
#[allow(non_camel_case_types)]
#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct f128([u8; 16]);

/// `_Float16` and `__fp16`. Nobody computes with it, there are only conversions, which give what the CPU's own (F16C) give, also for what isn't a number.
#[allow(non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct f16(u16);

/// All of its numbers are numbers of `f32` too.
#[inline]
pub fn f16_to_f32(x: f16) -> f32 {
    let bits = x.0 as u32;
    let (sign, exponent, fraction) = ((bits & 0x8000) << 16, bits >> 10 & 31, bits & 0x3ff);
    match exponent {
        0 => f32::from_bits((fraction as f32 * f32::from_bits(0x33800000)).to_bits() | sign), // so many times two to the power of -24
        31 => f32::from_bits(sign | 0x7f800000 | fraction << 13 | ((fraction != 0) as u32) << 22),
        _ => f32::from_bits(sign | exponent.wrapping_add(112) << 23 | fraction << 13),
    }
}

#[inline]
pub fn f16_from_f32(x: f32) -> f16 {
    f16_from_f64(x as f64)
}

/// The nearest one, and the even one of two that are equally near.
pub fn f16_from_f64(x: f64) -> f16 {
    let bits = x.to_bits();
    let (sign, exponent, fraction) = ((bits >> 48 & 0x8000) as u16, (bits >> 52 & 0x7ff) as i32, bits & ((1 << 52) - 1));
    if exponent == 0x7ff {
        return f16(sign | 0x7c00 | (fraction >> 42) as u16 | ((fraction != 0) as u16) << 9);
    }
    let exponent = exponent.wrapping_sub(1023 - 15); // as an `f16` has it
    if exponent >= 31 {
        return f16(sign | 0x7c00);
    }
    if exponent < -10 {
        return f16(sign); // less than half of the smallest one
    }
    // What stays and what is cut off. Below the normal numbers, the leading one is a part of the fraction, and more is cut off.
    let (kept, cut) = if exponent > 0 { ((exponent as u64) << 52 | fraction, 42) } else { (1 << 52 | fraction, 43i32.wrapping_sub(exponent) as u32) };
    let (whole, rest, half) = (kept >> cut, kept & (1u64 << cut).wrapping_sub(1), 1u64 << cut.wrapping_sub(1));
    // One more may go over into the exponent, up to infinity, and that is right.
    f16(sign | whole.wrapping_add((rest > half || rest == half && whole & 1 != 0) as u64) as u16)
}

/// What a pointer to a table of virtual functions points to, before it is cast to the table's own type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Table(*const ());

/// A type that the translator has no words for.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Unknown(u8);
