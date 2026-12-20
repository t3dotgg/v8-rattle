//! Bit fields. A field has its bits from `at` on, `width` of them, in a unit of 1, 2, 4 or 8 bytes, which is aligned. For all others there are
//! `bits_get_wide` and its two relatives, which take the address of the first byte.
//!
//! The arguments are constants in all calls, so each is a few instructions.

pub trait Unit: Copy {
    type Signed: Copy;
    const BITS: u32;
    fn field(self, at: u32, width: u32) -> Self;
    fn signed_field(self, at: u32, width: u32) -> Self::Signed;
    fn with_field(self, at: u32, width: u32, value: Self) -> Self;
}

macro_rules! unit {
    ($($name:ty, $signed:ty;)*) => { $(impl Unit for $name {
        type Signed = $signed;
        const BITS: u32 = <$name>::BITS;
        #[inline(always)]
        fn field(self, at: u32, width: u32) -> Self {
            // PERF: the test of a bit that stays where it is is one instruction, and to shift it down first makes three. An instruction has room for 32 bits
            // of a mask, with a sign.
            if width == 1 && at != 0 && (at < 31 || <$name>::BITS == 32) {
                return (self & (1 as $name).wrapping_shl(at) != 0) as $name;
            }
            self.wrapping_shr(at) & <$name>::MAX.wrapping_shr(<$name>::BITS.wrapping_sub(width))
        }
        #[inline(always)]
        fn signed_field(self, at: u32, width: u32) -> $signed {
            (self.wrapping_shl(<$name>::BITS.wrapping_sub(at).wrapping_sub(width)) as $signed).wrapping_shr(<$name>::BITS.wrapping_sub(width))
        }
        #[inline(always)]
        fn with_field(self, at: u32, width: u32, value: Self) -> Self {
            let mask = <$name>::MAX.wrapping_shr(<$name>::BITS.wrapping_sub(width));
            // PERF: a field at the top loses what is too much of the value in the shift.
            let value = if at.wrapping_add(width) == <$name>::BITS { value } else { value & mask };
            (self & !mask.wrapping_shl(at)) | value.wrapping_shl(at)
        }
    })* };
}
unit! { u8, i8; u16, i16; u32, i32; u64, i64; }

// `read_unaligned` would keep a local object in memory.
#[inline(always)]
pub unsafe fn bits_get<U: Unit>(unit: *const U, at: u32, width: u32) -> U {
    (*unit).field(at, width)
}

/// The same for a field of a signed type.
#[inline(always)]
pub unsafe fn bits_get_signed<U: Unit>(unit: *const U, at: u32, width: u32) -> U::Signed {
    (*unit).signed_field(at, width)
}

#[inline(always)]
pub unsafe fn bits_set<U: Unit>(unit: *mut U, at: u32, width: u32, value: U) {
    *unit = (*unit).with_field(at, width, value);
}

/// A field of up to 64 bits that starts at any bit after `p` and may end in the ninth byte, as in a packed class. It touches no byte that has
/// none of the field's bits.
#[inline]
pub unsafe fn bits_get_wide(p: *const u8, at: u32, width: u32) -> u64 {
    let (first, at) = (p.add((at >> 3) as usize), at & 7);
    let bytes = at.wrapping_add(width).wrapping_add(7) >> 3;
    let mut value = 0u128;
    let mut i = 0u32;
    while i < bytes {
        value |= (*first.add(i as usize) as u128).wrapping_shl(i.wrapping_mul(8));
        i = i.wrapping_add(1);
    }
    (value.wrapping_shr(at) as u64) & u64::MAX.wrapping_shr(64u32.wrapping_sub(width))
}

#[inline]
pub unsafe fn bits_get_wide_signed(p: *const u8, at: u32, width: u32) -> i64 {
    let room = 64u32.wrapping_sub(width);
    (bits_get_wide(p, at, width).wrapping_shl(room) as i64).wrapping_shr(room)
}

#[inline]
pub unsafe fn bits_set_wide(p: *mut u8, at: u32, width: u32, value: u64) {
    let (first, at) = (p.add((at >> 3) as usize), at & 7);
    let bytes = at.wrapping_add(width).wrapping_add(7) >> 3;
    let mask = (u64::MAX.wrapping_shr(64u32.wrapping_sub(width)) as u128).wrapping_shl(at);
    let value = (value as u128).wrapping_shl(at) & mask;
    let mut i = 0u32;
    while i < bytes {
        let byte = first.add(i as usize);
        let shift = i.wrapping_mul(8);
        *byte = (*byte & !(mask.wrapping_shr(shift) as u8)) | value.wrapping_shr(shift) as u8;
        i = i.wrapping_add(1);
    }
}
