// From third_party/fast_float/src/include/fast_float/bigint.h

use crate::lib::algorithm::{copy_backward, copy_n_usize, fill};
use crate::src::copies::lib::algorithm::fill_usize;
use crate::third_party::fast_float::src::include::fast_float::float_common::{cpp20_and_in_constexpr, leading_zeroes, span};
use rt::{Place as _, Ptr, Text as _};

pub const LIMB_BITS: usize = 64;

/// vector-like type that is allocated on the stack. the entire
/// buffer is pre-allocated, and only the length changes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct stackvec {
    pub data: [usize; 62],
    /// we never need more than 150 limbs
    pub length: u16,
}

impl stackvec {
    #[inline]
    pub unsafe fn construct(&self) { self.m().length = 0; }

    /// create stack vector from existing limb span.
    #[inline]
    pub unsafe fn construct_from_usize(&self, s: span<usize>) {
        self.m().length = 0;
        self.try_extend(s);
    }

    #[inline]
    pub unsafe fn index_mut(&self, index: usize) -> Ptr<usize> { self.data.p().cast::<usize>().add(index) }

    #[inline]
    pub unsafe fn index(&self, index: usize) -> Ptr<usize> { self.data.p().cast::<usize>().add(index) }

    /// index from the end of the container
    #[inline]
    pub unsafe fn rindex(&self, index: usize) -> Ptr<usize> {
        let rindex = (self.length as usize).wrapping_sub(index).wrapping_sub(1);
        self.data.p().cast::<usize>().add(rindex)
    }

    /// set the length, without bounds checking.
    #[inline]
    pub unsafe fn set_len(&self, len: usize) { self.m().length = len as u16; }

    #[inline]
    pub unsafe fn len(&self) -> usize { self.length as usize }

    #[inline]
    pub unsafe fn is_empty(&self) -> bool { self.length == 0 }

    #[inline]
    pub unsafe fn capacity(&self) -> usize { 62 }

    /// append item to vector, without bounds checking
    #[inline]
    pub unsafe fn push_unchecked(&self, value: usize) {
        *self.data.p().cast::<usize>().offset(self.length as isize).m() = value;
        self.m().length = self.length.wrapping_add(1);
    }

    /// append item to vector, returning if item was added
    #[inline]
    pub unsafe fn try_push(&self, value: usize) -> bool {
        if self.len() < self.capacity() {
            self.push_unchecked(value);
            true
        } else {
            false
        }
    }

    /// add items to the vector, from a span, without bounds checking
    #[inline]
    pub unsafe fn extend_unchecked(&self, s: span<usize>) {
        let ptr = self.data.p().cast::<usize>().offset(self.length as isize);
        copy_n_usize(s.ptr, s.len(), ptr);
        self.set_len(self.len().wrapping_add(s.len()));
    }

    /// try to add items to the vector, returning if items were added
    #[inline]
    pub unsafe fn try_extend(&self, s: span<usize>) -> bool {
        if self.len().wrapping_add(s.len()) <= self.capacity() {
            self.extend_unchecked(s);
            true
        } else {
            false
        }
    }

    /// resize the vector, without bounds checking
    /// if the new size is longer than the vector, assign value to each
    /// appended item.
    #[inline]
    pub unsafe fn resize_unchecked(&self, new_len: usize, value: usize) {
        if new_len > self.len() {
            let count = new_len.wrapping_sub(self.len());
            let first = self.data.p().cast::<usize>().add(self.len());
            let last = first.add(count);
            fill(first, last, value.p());
            self.set_len(new_len);
        } else {
            self.set_len(new_len);
        }
    }

    /// try to resize the vector, returning if the vector was resized.
    #[inline]
    pub unsafe fn try_resize(&self, new_len: usize, value: usize) -> bool {
        if new_len > self.capacity() {
            false
        } else {
            self.resize_unchecked(new_len, value);
            true
        }
    }

    /// check if any limbs are non-zero after the given index.
    /// this needs to be done in reverse order, since the index
    /// is relative to the most significant limbs.
    #[inline]
    pub unsafe fn nonzero(&self, mut index: usize) -> bool {
        while index < self.len() {
            if *self.rindex(index) != 0 {
                return true;
            }
            index += 1;
        }
        false
    }

    /// normalize the big integer, so most-significant zero limbs are removed.
    #[inline]
    pub unsafe fn normalize(&self) {
        while self.len() > 0 && *self.rindex(0) == 0 {
            self.m().length = self.length.wrapping_sub(1);
        }
    }
}

#[inline(always)]
pub unsafe fn empty_hi64(truncated: Ptr<bool>) -> usize {
    *truncated.m() = false;
    0
}

#[inline(always)]
pub unsafe fn uint64_hi64(r0: usize, truncated: Ptr<bool>) -> usize {
    *truncated.m() = false;
    let shl = leading_zeroes(r0);
    r0.wrapping_shl(shl as u32)
}

#[inline(always)]
pub unsafe fn uint64_hi64_usize(r0: usize, r1: usize, truncated: Ptr<bool>) -> usize {
    let shl = leading_zeroes(r0);
    if shl == 0 {
        *truncated.m() = r1 != 0;
        r0
    } else {
        let shr: i32 = 64i32.wrapping_sub(shl);
        *truncated.m() = r1.wrapping_shl(shl as u32) != 0;
        r0.wrapping_shl(shl as u32) | r1.wrapping_shr(shr as u32)
    }
}

/// add two small integers, checking for overflow.
/// we want an efficient operation. for msvc, where
/// we don't have built-in intrinsics, this is still
/// pretty fast.
#[inline(always)]
pub unsafe fn scalar_add(x: usize, y: usize, overflow: Ptr<bool>) -> usize {
    let mut z: usize = 0;
    // gcc and clang

    if !cpp20_and_in_constexpr() {
        *overflow.m() = rt::add_overflow(x, y, z.p());
        return z;
    }
    // generic, this still optimizes correctly on MSVC.
    z = x.wrapping_add(y);
    *overflow.m() = z < x;
    z
}

/// multiply two small integers, getting both the high and low bits.
#[inline(always)]
pub unsafe fn scalar_mul(x: usize, y: usize, carry: Ptr<usize>) -> usize {
    // GCC and clang both define it as an extension.
    let z = (x as u128).wrapping_mul(y as u128).wrapping_add(*carry as u128);
    *carry.m() = (z >> LIMB_BITS) as usize;
    z as usize
}

/// add scalar value to bigint starting from offset.
/// used in grade school multiplication
#[inline]
pub unsafe fn small_add_from(vec: Ptr<stackvec>, y: usize, start: usize) -> bool {
    let mut index = start;
    let mut carry = y;
    let mut overflow = false;
    while carry != 0 && index < vec.len() {
        *vec.index_mut(index).m() = scalar_add(*vec.index_mut(index), carry, overflow.p());
        carry = overflow as usize;
        index += 1;
    }
    if carry != 0 {
        if !vec.try_push(carry) {
            return false;
        }
    }
    true
}

/// add scalar value to bigint.
#[inline(always)]
pub unsafe fn small_add(vec: Ptr<stackvec>, y: usize) -> bool { small_add_from(vec, y, 0) }

/// multiply bigint by scalar value.
#[inline]
pub unsafe fn small_mul(vec: Ptr<stackvec>, y: usize) -> bool {
    let mut carry: usize = 0;
    let mut index: usize = 0;
    while index < vec.len() {
        *vec.index_mut(index).m() = scalar_mul(*vec.index_mut(index), y, carry.p());
        index += 1;
    }
    if carry != 0 {
        if !vec.try_push(carry) {
            return false;
        }
    }
    true
}

/// add bigint to bigint starting from index.
/// used in grade school multiplication
#[inline]
pub unsafe fn large_add_from(x: Ptr<stackvec>, y: span<usize>, start: usize) -> bool {
    // the effective x buffer is from `xstart..x.len()`, so exit early
    // if we can't get that current range.
    if x.len() < start || y.len() > x.len().wrapping_sub(start) {
        if !x.try_resize(y.len().wrapping_add(start), 0) {
            return false;
        }
    }
    let mut carry = false;
    for index in 0..y.len() {
        let mut xi = *x.index_mut(index.wrapping_add(start));
        let yi = *y.index(index);
        let mut c1 = false;
        let mut c2 = false;
        xi = scalar_add(xi, yi, c1.p());
        if carry {
            xi = scalar_add(xi, 1, c2.p());
        }
        *x.index_mut(index.wrapping_add(start)).m() = xi;
        carry = c1 | c2;
    }
    // handle overflow
    if carry {
        if !small_add_from(x, 1, y.len().wrapping_add(start)) {
            return false;
        }
    }
    true
}

/// grade-school multiplication algorithm
#[inline]
pub unsafe fn long_mul(x: Ptr<stackvec>, y: span<usize>) -> bool {
    let xs = span::<usize>::with_ptr(x.data.p().cast(), x.len());
    rt::local!(z = stackvec::construct_from_usize(xs));
    let zs = span::<usize>::with_ptr(z.data.p().cast(), z.len());
    if y.len() != 0 {
        let y0 = *y.index(0);
        if !small_mul(x, y0) {
            return false;
        }
        for index in 1..y.len() {
            let yi = *y.index(index);
            rt::local!(zi = stackvec::construct());
            if yi != 0 {
                // re-use the same buffer throughout
                zi.set_len(0);
                if !zi.try_extend(zs) {
                    return false;
                }
                if !small_mul(zi, yi) {
                    return false;
                }
                let zis = span::<usize>::with_ptr(zi.data.p().cast(), zi.len());
                if !large_add_from(x, zis, index) {
                    return false;
                }
            }
        }
    }
    x.normalize();
    true
}

/// grade-school multiplication algorithm
#[inline]
pub unsafe fn large_mul(x: Ptr<stackvec>, y: span<usize>) -> bool {
    if y.len() == 1 {
        if !small_mul(x, *y.index(0)) {
            return false;
        }
    } else if !long_mul(x, y) {
        return false;
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pow5_tables {
    pub _empty: u8,
}

impl pow5_tables {
    pub const LARGE_STEP: u32 = 135;
}

pub static SMALL_POWER_OF_5: rt::Const<[usize; 28]> = rt::Const::new([
    1,
    5,
    25,
    125,
    625,
    3125,
    15625,
    78125,
    390625,
    1953125,
    9765625,
    48828125,
    244140625,
    1220703125,
    6103515625,
    30517578125,
    152587890625,
    762939453125,
    3814697265625,
    19073486328125,
    95367431640625,
    476837158203125,
    2384185791015625,
    11920928955078125,
    59604644775390625,
    298023223876953125,
    1490116119384765625,
    7450580596923828125,
]);

pub static LARGE_POWER_OF_5: rt::Const<[usize; 5]> = rt::Const::new([
    1414648277510068013,
    9180637584431281687,
    4539964771860779200,
    10482974169319127550,
    198276706040285095,
]);

/// big integer type. implements a small subset of big integer
/// arithmetic, using simple algorithms since asymptotically
/// faster algorithms are slower for a small number of limbs.
/// all operations assume the big-integer is normalized.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct bigint {
    /// storage of the limbs, in little-endian order.
    pub vec: stackvec,
}

impl bigint {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().vec = rt::zeroed!(stackvec);
        self.vec.construct();
    }

    #[inline]
    pub unsafe fn construct_from_usize(&self, value: usize) {
        self.m().vec = rt::zeroed!(stackvec);
        self.vec.construct();
        self.vec.push_unchecked(value);
        self.vec.normalize();
    }

    /// get the high 64 bits from the vector, and if bits were truncated.
    /// this is to get the significant digits for the float.
    #[inline]
    pub unsafe fn hi64(&self, truncated: Ptr<bool>) -> usize {
        if self.vec.len() == 0 {
            empty_hi64(truncated)
        } else if self.vec.len() == 1 {
            uint64_hi64(*self.vec.rindex(0), truncated)
        } else {
            let result = uint64_hi64_usize(*self.vec.rindex(0), *self.vec.rindex(1), truncated);
            *truncated.m() |= self.vec.nonzero(2);
            result
        }
    }

    /// compare two big integers, returning the large value.
    /// assumes both are normalized. if the return value is
    /// negative, other is larger, if the return value is
    /// positive, this is larger, otherwise they are equal.
    /// the limbs are stored in little-endian order, so we
    /// must compare the limbs in ever order.
    #[inline]
    pub unsafe fn compare(&self, other: Ptr<Self>) -> i32 {
        if self.vec.len() > other.vec.len() {
            1
        } else if self.vec.len() < other.vec.len() {
            -1
        } else {
            let mut index = self.vec.len();
            while index > 0 {
                let xi = *self.vec.index(index - 1);
                let yi = *other.vec.index(index - 1);
                if xi > yi {
                    return 1;
                } else if xi < yi {
                    return -1;
                }
                index -= 1;
            }
            0
        }
    }

    /// shift left each limb n bits, carrying over to the new limb
    /// returns true if we were able to shift all the digits.
    #[inline]
    pub unsafe fn shl_bits(&self, n: usize) -> bool {
        // Internally, for each item, we shift left by n, and add the previous
        // right shifted limb-bits.
        // For example, we transform (for u8) shifted left 2, to:
        //      b10100100 b01000010
        //      b10 b10010001 b00001000
        let shl = n;
        let shr = LIMB_BITS.wrapping_sub(shl);
        let mut prev: usize = 0;
        let mut index: usize = 0;
        while index < self.vec.len() {
            let xi = *self.vec.index_mut(index);
            *self.vec.index_mut(index).m() = xi.wrapping_shl(shl as u32) | prev.wrapping_shr(shr as u32);
            prev = xi;
            index += 1;
        }
        let carry = prev.wrapping_shr(shr as u32);
        if carry != 0 {
            return self.vec.try_push(carry);
        }
        true
    }

    /// move the limbs left by `n` limbs.
    #[inline]
    pub unsafe fn shl_limbs(&self, n: usize) -> bool {
        if n.wrapping_add(self.vec.len()) > self.vec.capacity() {
            false
        } else if !self.vec.is_empty() {
            // move limbs
            let dst = self.vec.data.p().cast::<usize>().add(n);
            let src = self.vec.data.p().cast::<usize>();
            copy_backward(src, src.add(self.vec.len()), dst.add(self.vec.len()));
            // fill in empty limbs
            let first = self.vec.data.p().cast::<usize>();
            let last = first.add(n);
            fill_usize(first, last, Ptr::to(&mut 0));
            self.vec.set_len(n.wrapping_add(self.vec.len()));
            true
        } else {
            true
        }
    }

    /// move the limbs left by `n` bits.
    #[inline]
    pub unsafe fn shl(&self, n: usize) -> bool {
        let rem = n % LIMB_BITS;
        let div = n / LIMB_BITS;
        if rem != 0 {
            if !self.shl_bits(rem) {
                return false;
            }
        }
        if div != 0 {
            if !self.shl_limbs(div) {
                return false;
            }
        }
        true
    }

    /// get the number of leading zeros in the bigint.
    #[inline]
    pub unsafe fn ctlz(&self) -> i32 { if self.vec.is_empty() { 0 } else { leading_zeroes(*self.vec.rindex(0)) } }

    /// get the number of bits in the bigint.
    #[inline]
    pub unsafe fn bit_length(&self) -> i32 {
        let lz = self.ctlz();
        (LIMB_BITS.wrapping_mul(self.vec.len()) as i32).wrapping_sub(lz)
    }

    #[inline]
    pub unsafe fn mul(&self, y: usize) -> bool { small_mul(self.vec.p(), y) }

    #[inline]
    pub unsafe fn add(&self, y: usize) -> bool { small_add(self.vec.p(), y) }

    /// multiply as if by 2 raised to a power.
    #[inline]
    pub unsafe fn pow2(&self, exp: u32) -> bool { self.shl(exp as usize) }

    /// multiply as if by 5 raised to a power.
    #[inline]
    pub unsafe fn pow5(&self, mut exp: u32) -> bool {
        // multiply by a power of 5
        let large_length: usize = rt::len(LARGE_POWER_OF_5.p());
        let large = span::<usize>::with_ptr(LARGE_POWER_OF_5.p().cast(), large_length);
        while exp >= pow5_tables::LARGE_STEP {
            if !large_mul(self.vec.p(), large) {
                return false;
            }
            exp -= pow5_tables::LARGE_STEP;
        }
        let small_step: u32 = 27;
        let max_native: usize = 7450580596923828125;
        while exp >= small_step {
            if !small_mul(self.vec.p(), max_native) {
                return false;
            }
            exp -= small_step;
        }
        if exp != 0 {
            // Work around clang bug https://godbolt.org/z/zedh7rrhc
            // This is similar to https://github.com/llvm/llvm-project/issues/47746,
            // except the workaround described there don't work here
            if !small_mul(self.vec.p(), *SMALL_POWER_OF_5.p().cast::<usize>().offset(exp as isize)) {
                return false;
            }
        }
        true
    }

    /// multiply as if by 10 raised to a power.
    #[inline]
    pub unsafe fn pow10(&self, exp: u32) -> bool {
        if !self.pow5(exp) {
            return false;
        }
        self.pow2(exp)
    }
}
