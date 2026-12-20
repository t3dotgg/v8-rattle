// From third_party/fast_float/src/include/fast_float/bigint.h

use crate::lib::__algorithm::copy_backward::copy_backward_const_usize_ptr_usize_ptr;
use crate::lib::__algorithm::copy_n::__Cr_copy_n_T_usize_T_85_fb7cf;
use crate::lib::__algorithm::fill::{__Cr_fill_T_T_T_57_ecb6f, fill_usize_ptr_i32};
use crate::third_party::fast_float::src::include::fast_float::float_common::{cpp20_and_in_constexpr, leading_zeroes, span};

pub const limb_bits: usize = 64;

/// vector-like type that is allocated on the stack. the entire
/// buffer is pre-allocated, and only the length changes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct stackvec_62 {
    pub data: [usize; 62],
    /// we never need more than 150 limbs
    pub length: u16,
}

impl stackvec_62 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { (*this).length = 0; }

    /// create stack vector from existing limb span.
    #[inline]
    pub unsafe fn ctor_span_usize(this: *mut Self, s: span<usize>) {
        (*this).length = 0;
        Self::try_extend(this, s);
    }

    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut usize {
        (&raw mut (*this).data as *mut usize).add(index)
    }

    #[inline]
    pub unsafe fn op_index_const(this: *const Self, index: usize) -> *const usize {
        (&raw const (*this).data as *const usize).add(index)
    }

    /// index from the end of the container
    #[inline]
    pub unsafe fn rindex(this: *const Self, index: usize) -> *const usize {
        let rindex = ((*this).length as usize).wrapping_sub(index).wrapping_sub(1);
        (&raw const (*this).data as *const usize).add(rindex)
    }

    /// set the length, without bounds checking.
    #[inline]
    pub unsafe fn set_len(this: *mut Self, len: usize) { (*this).length = len as u16; }

    #[inline]
    pub unsafe fn len(this: *const Self) -> usize { (*this).length as usize }

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool { (*this).length == 0 }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { 62 }

    /// append item to vector, without bounds checking
    #[inline]
    pub unsafe fn push_unchecked(this: *mut Self, value: usize) {
        *(&raw mut (*this).data as *mut usize).offset((*this).length as isize) = value;
        (*this).length = (*this).length.wrapping_add(1);
    }

    /// append item to vector, returning if item was added
    #[inline]
    pub unsafe fn try_push(this: *mut Self, value: usize) -> bool {
        if Self::len(this) < Self::capacity(this) {
            Self::push_unchecked(this, value);
            true
        } else {
            false
        }
    }

    /// add items to the vector, from a span, without bounds checking
    #[inline]
    pub unsafe fn extend_unchecked(this: *mut Self, s: span<usize>) {
        let ptr = (&raw mut (*this).data as *mut usize).offset((*this).length as isize);
        __Cr_copy_n_T_usize_T_85_fb7cf::<usize>(s.ptr, s.len(), ptr);
        Self::set_len(this, Self::len(this).wrapping_add(s.len()));
    }

    /// try to add items to the vector, returning if items were added
    #[inline]
    pub unsafe fn try_extend(this: *mut Self, s: span<usize>) -> bool {
        if Self::len(this).wrapping_add(s.len()) <= Self::capacity(this) {
            Self::extend_unchecked(this, s);
            true
        } else {
            false
        }
    }

    /// resize the vector, without bounds checking
    /// if the new size is longer than the vector, assign value to each
    /// appended item.
    #[inline]
    pub unsafe fn resize_unchecked(this: *mut Self, new_len: usize, value: usize) {
        if new_len > Self::len(this) {
            let count = new_len.wrapping_sub(Self::len(this));
            let first = (&raw mut (*this).data as *mut usize).add(Self::len(this));
            let last = first.add(count);
            __Cr_fill_T_T_T_57_ecb6f::<usize>(first, last, &raw const value);
            Self::set_len(this, new_len);
        } else {
            Self::set_len(this, new_len);
        }
    }

    /// try to resize the vector, returning if the vector was resized.
    #[inline]
    pub unsafe fn try_resize(this: *mut Self, new_len: usize, value: usize) -> bool {
        if new_len > Self::capacity(this) {
            false
        } else {
            Self::resize_unchecked(this, new_len, value);
            true
        }
    }

    /// check if any limbs are non-zero after the given index.
    /// this needs to be done in reverse order, since the index
    /// is relative to the most significant limbs.
    #[inline]
    pub unsafe fn nonzero(this: *const Self, mut index: usize) -> bool {
        while index < Self::len(this) {
            if *Self::rindex(this, index) != 0 {
                return true;
            }
            index = index.wrapping_add(1);
        }
        false
    }

    /// normalize the big integer, so most-significant zero limbs are removed.
    #[inline]
    pub unsafe fn normalize(this: *mut Self) {
        while Self::len(this) > 0 && *Self::rindex(this, 0) == 0 {
            (*this).length = (*this).length.wrapping_sub(1);
        }
    }
}

#[inline(always)]
pub unsafe fn empty_hi64(truncated: *mut bool) -> usize {
    *truncated = false;
    0
}

#[inline(always)]
pub unsafe fn uint64_hi64(r0: usize, truncated: *mut bool) -> usize {
    *truncated = false;
    let shl = leading_zeroes(r0);
    r0.wrapping_shl(shl as u32)
}

#[inline(always)]
pub unsafe fn uint64_hi64_usize(r0: usize, r1: usize, truncated: *mut bool) -> usize {
    let shl = leading_zeroes(r0);
    if shl == 0 {
        *truncated = r1 != 0;
        r0
    } else {
        let shr: i32 = 64i32.wrapping_sub(shl);
        *truncated = r1.wrapping_shl(shl as u32) != 0;
        r0.wrapping_shl(shl as u32) | r1.wrapping_shr(shr as u32)
    }
}

/// add two small integers, checking for overflow.
/// we want an efficient operation. for msvc, where
/// we don't have built-in intrinsics, this is still
/// pretty fast.
#[inline(always)]
pub unsafe fn scalar_add(x: usize, y: usize, overflow: *mut bool) -> usize {
    let mut z: usize = 0;
    // gcc and clang

    if !cpp20_and_in_constexpr() {
        *overflow = rt::add_overflow(x, y, &raw mut z);
        return z;
    }
    // generic, this still optimizes correctly on MSVC.
    z = x.wrapping_add(y);
    *overflow = z < x;
    z
}

/// multiply two small integers, getting both the high and low bits.
#[inline(always)]
pub unsafe fn scalar_mul(x: usize, y: usize, carry: *mut usize) -> usize {
    // GCC and clang both define it as an extension.
    let z = (x as u128).wrapping_mul(y as u128).wrapping_add(*carry as u128);
    *carry = z.wrapping_shr(limb_bits as u32) as usize;
    z as usize
}

/// add scalar value to bigint starting from offset.
/// used in grade school multiplication
#[inline]
pub unsafe fn small_add_from_62(vec: *mut stackvec_62, y: usize, start: usize) -> bool {
    let mut index = start;
    let mut carry = y;
    let mut overflow = false;
    while carry != 0 && index < stackvec_62::len(vec) {
        *stackvec_62::op_index(vec, index) = scalar_add(*stackvec_62::op_index(vec, index), carry, &raw mut overflow);
        carry = overflow as usize;
        index = index.wrapping_add(1);
    }
    if carry != 0 {
        if !stackvec_62::try_push(vec, carry) {
            return false;
        }
    }
    true
}

/// add scalar value to bigint.
#[inline(always)]
pub unsafe fn small_add_62(vec: *mut stackvec_62, y: usize) -> bool { small_add_from_62(vec, y, 0) }

/// multiply bigint by scalar value.
#[inline]
pub unsafe fn small_mul_62(vec: *mut stackvec_62, y: usize) -> bool {
    let mut carry: usize = 0;
    let mut index: usize = 0;
    while index < stackvec_62::len(vec) {
        *stackvec_62::op_index(vec, index) = scalar_mul(*stackvec_62::op_index(vec, index), y, &raw mut carry);
        index = index.wrapping_add(1);
    }
    if carry != 0 {
        if !stackvec_62::try_push(vec, carry) {
            return false;
        }
    }
    true
}

/// add bigint to bigint starting from index.
/// used in grade school multiplication
#[inline]
pub unsafe fn large_add_from_62(x: *mut stackvec_62, y: span<usize>, start: usize) -> bool {
    // the effective x buffer is from `xstart..x.len()`, so exit early
    // if we can't get that current range.
    if stackvec_62::len(x) < start || y.len() > stackvec_62::len(x).wrapping_sub(start) {
        if !stackvec_62::try_resize(x, y.len().wrapping_add(start), 0) {
            return false;
        }
    }
    let mut carry = false;
    for index in 0..y.len() {
        let mut xi = *stackvec_62::op_index(x, index.wrapping_add(start));
        let yi = *y.op_index(index);
        let mut c1 = false;
        let mut c2 = false;
        xi = scalar_add(xi, yi, &raw mut c1);
        if carry {
            xi = scalar_add(xi, 1, &raw mut c2);
        }
        *stackvec_62::op_index(x, index.wrapping_add(start)) = xi;
        carry = c1 | c2;
    }
    // handle overflow
    if carry {
        if !small_add_from_62(x, 1, y.len().wrapping_add(start)) {
            return false;
        }
    }
    true
}

/// grade-school multiplication algorithm
#[inline]
pub unsafe fn long_mul_62(x: *mut stackvec_62, y: span<usize>) -> bool {
    let xs = span::<usize>::new_T(&raw mut (*x).data as *const usize, stackvec_62::len(x));
    rt::local!(z, stackvec_62);
    stackvec_62::ctor_span_usize(z, xs);
    let zs = span::<usize>::new_T(&raw mut (*z).data as *const usize, stackvec_62::len(z));
    if y.len() != 0 {
        let y0 = *y.op_index(0);
        if !small_mul_62(x, y0) {
            return false;
        }
        for index in 1..y.len() {
            let yi = *y.op_index(index);
            rt::local!(zi, stackvec_62);
            stackvec_62::ctor(zi);
            if yi != 0 {
                // re-use the same buffer throughout
                stackvec_62::set_len(zi, 0);
                if !stackvec_62::try_extend(zi, zs) {
                    return false;
                }
                if !small_mul_62(zi, yi) {
                    return false;
                }
                let zis = span::<usize>::new_T(&raw mut (*zi).data as *const usize, stackvec_62::len(zi));
                if !large_add_from_62(x, zis, index) {
                    return false;
                }
            }
        }
    }
    stackvec_62::normalize(x);
    true
}

/// grade-school multiplication algorithm
#[inline]
pub unsafe fn large_mul_62(x: *mut stackvec_62, y: span<usize>) -> bool {
    if y.len() == 1 {
        if !small_mul_62(x, *y.op_index(0)) {
            return false;
        }
    } else if !long_mul_62(x, y) {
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
    pub const large_step: u32 = 135;
}

pub static pow5_tables_small_power_of_5: rt::Const<[usize; 28]> = rt::Const::new([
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

pub static pow5_tables_large_power_of_5: rt::Const<[usize; 5]> = rt::Const::new([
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
    pub vec: stackvec_62,
}

impl bigint {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).vec = rt::zeroed!(stackvec_62);
        stackvec_62::ctor(&raw mut (*this).vec);
    }

    #[inline]
    pub unsafe fn ctor_usize(this: *mut Self, value: usize) {
        (*this).vec = rt::zeroed!(stackvec_62);
        stackvec_62::ctor(&raw mut (*this).vec);
        stackvec_62::push_unchecked(&raw mut (*this).vec, value);
        stackvec_62::normalize(&raw mut (*this).vec);
    }

    /// get the high 64 bits from the vector, and if bits were truncated.
    /// this is to get the significant digits for the float.
    #[inline]
    pub unsafe fn hi64(this: *const Self, truncated: *mut bool) -> usize {
        if stackvec_62::len(&raw const (*this).vec) == 0 {
            empty_hi64(truncated)
        } else if stackvec_62::len(&raw const (*this).vec) == 1 {
            uint64_hi64(*stackvec_62::rindex(&raw const (*this).vec, 0), truncated)
        } else {
            let result = uint64_hi64_usize(
                *stackvec_62::rindex(&raw const (*this).vec, 0),
                *stackvec_62::rindex(&raw const (*this).vec, 1),
                truncated,
            );
            *truncated |= stackvec_62::nonzero(&raw const (*this).vec, 2);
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
    pub unsafe fn compare(this: *const Self, other: *const Self) -> i32 {
        if stackvec_62::len(&raw const (*this).vec) > stackvec_62::len(&raw const (*other).vec) {
            1
        } else if stackvec_62::len(&raw const (*this).vec) < stackvec_62::len(&raw const (*other).vec) {
            -1
        } else {
            let mut index = stackvec_62::len(&raw const (*this).vec);
            while index > 0 {
                let xi = *stackvec_62::op_index_const(&raw const (*this).vec, index.wrapping_sub(1));
                let yi = *stackvec_62::op_index_const(&raw const (*other).vec, index.wrapping_sub(1));
                if xi > yi {
                    return 1;
                } else if xi < yi {
                    return -1;
                }
                index = index.wrapping_sub(1);
            }
            0
        }
    }

    /// shift left each limb n bits, carrying over to the new limb
    /// returns true if we were able to shift all the digits.
    #[inline]
    pub unsafe fn shl_bits(this: *mut Self, n: usize) -> bool {
        // Internally, for each item, we shift left by n, and add the previous
        // right shifted limb-bits.
        // For example, we transform (for u8) shifted left 2, to:
        //      b10100100 b01000010
        //      b10 b10010001 b00001000
        let shl = n;
        let shr = limb_bits.wrapping_sub(shl);
        let mut prev: usize = 0;
        let mut index: usize = 0;
        while index < stackvec_62::len(&raw const (*this).vec) {
            let xi = *stackvec_62::op_index(&raw mut (*this).vec, index);
            *stackvec_62::op_index(&raw mut (*this).vec, index) =
                xi.wrapping_shl(shl as u32) | prev.wrapping_shr(shr as u32);
            prev = xi;
            index = index.wrapping_add(1);
        }
        let carry = prev.wrapping_shr(shr as u32);
        if carry != 0 {
            return stackvec_62::try_push(&raw mut (*this).vec, carry);
        }
        true
    }

    /// move the limbs left by `n` limbs.
    #[inline]
    pub unsafe fn shl_limbs(this: *mut Self, n: usize) -> bool {
        if n.wrapping_add(stackvec_62::len(&raw const (*this).vec)) > stackvec_62::capacity(&raw const (*this).vec) {
            false
        } else if !stackvec_62::is_empty(&raw const (*this).vec) {
            // move limbs
            let dst = (&raw mut (*this).vec.data as *mut usize).add(n);
            let src = &raw mut (*this).vec.data as *const usize;
            copy_backward_const_usize_ptr_usize_ptr(
                src,
                src.add(stackvec_62::len(&raw const (*this).vec)),
                dst.add(stackvec_62::len(&raw const (*this).vec)),
            );
            // fill in empty limbs
            let first = &raw mut (*this).vec.data as *mut usize;
            let last = first.add(n);
            fill_usize_ptr_i32(first, last, &0);
            stackvec_62::set_len(&raw mut (*this).vec, n.wrapping_add(stackvec_62::len(&raw const (*this).vec)));
            true
        } else {
            true
        }
    }

    /// move the limbs left by `n` bits.
    #[inline]
    pub unsafe fn shl(this: *mut Self, n: usize) -> bool {
        let rem = n % limb_bits;
        let div = n / limb_bits;
        if rem != 0 {
            if !Self::shl_bits(this, rem) {
                return false;
            }
        }
        if div != 0 {
            if !Self::shl_limbs(this, div) {
                return false;
            }
        }
        true
    }

    /// get the number of leading zeros in the bigint.
    #[inline]
    pub unsafe fn ctlz(this: *const Self) -> i32 {
        if stackvec_62::is_empty(&raw const (*this).vec) {
            0
        } else {
            leading_zeroes(*stackvec_62::rindex(&raw const (*this).vec, 0))
        }
    }

    /// get the number of bits in the bigint.
    #[inline]
    pub unsafe fn bit_length(this: *const Self) -> i32 {
        let lz = Self::ctlz(this);
        (limb_bits.wrapping_mul(stackvec_62::len(&raw const (*this).vec)) as i32).wrapping_sub(lz)
    }

    #[inline]
    pub unsafe fn mul(this: *mut Self, y: usize) -> bool { small_mul_62(&raw mut (*this).vec, y) }

    #[inline]
    pub unsafe fn add(this: *mut Self, y: usize) -> bool { small_add_62(&raw mut (*this).vec, y) }

    /// multiply as if by 2 raised to a power.
    #[inline]
    pub unsafe fn pow2(this: *mut Self, exp: u32) -> bool { Self::shl(this, exp as usize) }

    /// multiply as if by 5 raised to a power.
    #[inline]
    pub unsafe fn pow5(this: *mut Self, mut exp: u32) -> bool {
        // multiply by a power of 5
        let large_length: usize = size_of::<[usize; 5]>() / size_of::<usize>();
        let large = span::<usize>::new_T(pow5_tables_large_power_of_5.p() as *const usize, large_length);
        while exp >= pow5_tables::large_step {
            if !large_mul_62(&raw mut (*this).vec, large) {
                return false;
            }
            exp = exp.wrapping_sub(pow5_tables::large_step);
        }
        let small_step: u32 = 27;
        let max_native: usize = 7450580596923828125;
        while exp >= small_step {
            if !small_mul_62(&raw mut (*this).vec, max_native) {
                return false;
            }
            exp = exp.wrapping_sub(small_step);
        }
        if exp != 0 {
            // Work around clang bug https://godbolt.org/z/zedh7rrhc
            // This is similar to https://github.com/llvm/llvm-project/issues/47746,
            // except the workaround described there don't work here
            if !small_mul_62(
                &raw mut (*this).vec,
                *(pow5_tables_small_power_of_5.p() as *const usize).offset(exp as isize),
            ) {
                return false;
            }
        }
        true
    }

    /// multiply as if by 10 raised to a power.
    #[inline]
    pub unsafe fn pow10(this: *mut Self, exp: u32) -> bool {
        if !Self::pow5(this, exp) {
            return false;
        }
        Self::pow2(this, exp)
    }
}
