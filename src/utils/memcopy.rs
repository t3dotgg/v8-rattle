// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/memcopy.h

use crate::src::base::memcopy;

#[inline]
pub unsafe fn mem_move(dest: *mut rt::c_void, src: *const rt::c_void, size: usize) {
    memcopy::mem_move(dest, src, size);
}

#[inline]
pub unsafe fn mem_copy(dest: *mut rt::c_void, src: *const rt::c_void, size: usize) {
    memcopy::mem_copy(dest, src, size);
}

/// Copies words from |src| to |dst|. The data spans must not overlap.
/// |src| and |dst| must be TWord-size aligned.
#[inline]
pub unsafe fn copy_impl<T: Copy>(dst_ptr: *mut T, src_ptr: *const T, count: usize) {
    let t_word_size: usize = size_of::<T>();
    // Preserve the domain of `count`. This ensures that e.g. `uint32_t` counts
    // stay within `uint32_t` byte range for security reasons.
    let byte_size = count * t_word_size;
    mem_copy(dst_ptr as *mut rt::c_void, src_ptr as *const rt::c_void, byte_size);
}

#[inline]
pub unsafe fn copy_impl_u32(dst_ptr: *mut u32, src_ptr: *const u32, count: u32) {
    let t_word_size = size_of::<u32>() as u32;
    // Preserve the domain of `count`. This ensures that e.g. `uint32_t` counts
    // stay within `uint32_t` byte range for security reasons.
    let byte_size = count.wrapping_mul(t_word_size);
    mem_copy(dst_ptr as *mut rt::c_void, src_ptr as *const rt::c_void, byte_size as usize);
}

/// Copies tagged words from |src| to |dst|. The data spans must not overlap.
/// |src| and |dst| must be kTaggedSize-aligned.
/// Copies `count` tagged words from `src` to `dst`.  The data spans must not
/// overlap. `src` and `dst` must be kTaggedSize-aligned. The size is passed as
/// `uint32_t` as tagged copies are only used for on-heap objects which never
/// exceed the 32-bit range.
#[inline]
pub unsafe fn copy_tagged(dst: usize, src: usize, count: u32) {
    copy_impl_u32(dst as *mut u32, src as *const u32, count);
}

/// Copies `count` bytes from `src` to `dst`.  The data spans must not overlap.
#[inline]
pub unsafe fn copy_bytes<T: Copy>(dst: *mut T, src: *const T, count: usize) { copy_impl::<T>(dst, src, count); }

pub trait CopyChars_2: Sized {
    unsafe fn copy_chars(dst: Self, src: *const i8, count: usize);
}

// Copy from 8bit/16bit chars to 8bit/16bit chars. Values are zero-extended if
// needed. Ranges are not allowed to overlap.
#[inline]
pub unsafe fn copy_chars_i8_u8(dst: *mut u8, src: *const i8, count: usize) {
    match (size_of::<i8>(), size_of::<u8>()) {
        (1, 1) | (2, 2) => {
            rt::mem::memcpy(dst.cast(), src.cast(), count.wrapping_mul(size_of::<u8>()));
        }
        (1, 2) => widen(dst.cast(), src.cast(), count),
        (2, 1) => narrow(dst.cast(), src.cast(), count),
        // The code points of a string, which are few.
        (4, 2) => {
            for i in 0..count {
                *dst.cast::<u16>().add(i) = *src.cast::<u32>().add(i) as u16;
            }
        }
        _ => unreachable!(),
    }
}

#[inline]
pub unsafe fn copy_chars_i8_u16(dst: *mut u16, src: *const i8, count: usize) {
    match (size_of::<i8>(), size_of::<u16>()) {
        (1, 1) | (2, 2) => {
            rt::mem::memcpy(dst.cast(), src.cast(), count.wrapping_mul(size_of::<u16>()));
        }
        (1, 2) => widen(dst.cast(), src.cast(), count),
        (2, 1) => narrow(dst.cast(), src.cast(), count),
        // The code points of a string, which are few.
        (4, 2) => {
            for i in 0..count {
                *dst.cast::<u16>().add(i) = *src.cast::<u32>().add(i) as u16;
            }
        }
        _ => unreachable!(),
    }
}

#[inline]
pub unsafe fn copy_chars_u8_u16(dst: *mut u16, src: *const u8, count: usize) {
    match (size_of::<u8>(), size_of::<u16>()) {
        (1, 1) | (2, 2) => {
            rt::mem::memcpy(dst.cast(), src.cast(), count.wrapping_mul(size_of::<u16>()));
        }
        (1, 2) => widen(dst.cast(), src.cast(), count),
        (2, 1) => narrow(dst.cast(), src.cast(), count),
        // The code points of a string, which are few.
        (4, 2) => {
            for i in 0..count {
                *dst.cast::<u16>().add(i) = *src.cast::<u32>().add(i) as u16;
            }
        }
        _ => unreachable!(),
    }
}

pub trait CopyChars<SrcType>: Sized {
    unsafe fn copy_chars(dst: Self, src: *const SrcType, count: usize);
}

#[inline]
pub unsafe fn copy_chars_u8_u8(dst: *mut u8, src: *const u8, count: usize) {
    match (size_of::<u8>(), size_of::<u8>()) {
        (1, 1) | (2, 2) => {
            rt::mem::memcpy(dst.cast(), src.cast(), count.wrapping_mul(size_of::<u8>()));
        }
        (1, 2) => widen(dst.cast(), src.cast(), count),
        (2, 1) => narrow(dst.cast(), src.cast(), count),
        // The code points of a string, which are few.
        (4, 2) => {
            for i in 0..count {
                *dst.cast::<u16>().add(i) = *src.cast::<u32>().add(i) as u16;
            }
        }
        _ => unreachable!(),
    }
}

#[inline]
pub unsafe fn copy_chars_u8_u16_2(dst: *mut u16, src: *const u8, count: usize) {
    match (size_of::<u8>(), size_of::<u16>()) {
        (1, 1) | (2, 2) => {
            rt::mem::memcpy(dst.cast(), src.cast(), count.wrapping_mul(size_of::<u16>()));
        }
        (1, 2) => widen(dst.cast(), src.cast(), count),
        (2, 1) => narrow(dst.cast(), src.cast(), count),
        // The code points of a string, which are few.
        (4, 2) => {
            for i in 0..count {
                *dst.cast::<u16>().add(i) = *src.cast::<u32>().add(i) as u16;
            }
        }
        _ => unreachable!(),
    }
}

#[inline]
pub unsafe fn copy_chars_u32(dst: *mut u16, src: *const u32, count: usize) {
    match (size_of::<u32>(), size_of::<u16>()) {
        (1, 1) | (2, 2) => {
            rt::mem::memcpy(dst.cast(), src.cast(), count.wrapping_mul(size_of::<u16>()));
        }
        (1, 2) => widen(dst.cast(), src.cast(), count),
        (2, 1) => narrow(dst.cast(), src.cast(), count),
        // The code points of a string, which are few.
        (4, 2) => {
            for i in 0..count {
                *dst.cast::<u16>().add(i) = *src.cast::<u32>().add(i) as u16;
            }
        }
        _ => unreachable!(),
    }
}

#[inline]
pub unsafe fn copy_chars_u16_u8(dst: *mut u8, src: *const u16, count: usize) {
    match (size_of::<u16>(), size_of::<u8>()) {
        (1, 1) | (2, 2) => {
            rt::mem::memcpy(dst.cast(), src.cast(), count.wrapping_mul(size_of::<u8>()));
        }
        (1, 2) => widen(dst.cast(), src.cast(), count),
        (2, 1) => narrow(dst.cast(), src.cast(), count),
        // The code points of a string, which are few.
        (4, 2) => {
            for i in 0..count {
                *dst.cast::<u16>().add(i) = *src.cast::<u32>().add(i) as u16;
            }
        }
        _ => unreachable!(),
    }
}

#[inline]
pub unsafe fn copy_chars_u16_u16(dst: *mut u16, src: *const u16, count: usize) {
    match (size_of::<u16>(), size_of::<u16>()) {
        (1, 1) | (2, 2) => {
            rt::mem::memcpy(dst.cast(), src.cast(), count.wrapping_mul(size_of::<u16>()));
        }
        (1, 2) => widen(dst.cast(), src.cast(), count),
        (2, 1) => narrow(dst.cast(), src.cast(), count),
        // The code points of a string, which are few.
        (4, 2) => {
            for i in 0..count {
                *dst.cast::<u16>().add(i) = *src.cast::<u32>().add(i) as u16;
            }
        }
        _ => unreachable!(),
    }
}

impl CopyChars_2 for *mut u8 {
    #[inline(always)]
    unsafe fn copy_chars(dst: Self, src: *const i8, count: usize) { copy_chars_i8_u8(dst, src, count) }
}

impl CopyChars_2 for *mut u16 {
    #[inline(always)]
    unsafe fn copy_chars(dst: Self, src: *const i8, count: usize) { copy_chars_i8_u16(dst, src, count) }
}

impl CopyChars<u8> for *mut u8 {
    #[inline(always)]
    unsafe fn copy_chars(dst: Self, src: *const u8, count: usize) { copy_chars_u8_u8(dst, src, count) }
}

impl CopyChars<u8> for *mut u16 {
    #[inline(always)]
    unsafe fn copy_chars(dst: Self, src: *const u8, count: usize) { copy_chars_u8_u16_2(dst, src, count) }
}

impl CopyChars<u16> for *mut u8 {
    #[inline(always)]
    unsafe fn copy_chars(dst: Self, src: *const u16, count: usize) { copy_chars_u16_u8(dst, src, count) }
}

impl CopyChars<u16> for *mut u16 {
    #[inline(always)]
    unsafe fn copy_chars(dst: Self, src: *const u16, count: usize) { copy_chars_u16_u16(dst, src, count) }
}

/// Fills `destination` with `count` `value`s.
#[inline]
pub unsafe fn relaxed_memset(destination: *mut u32, value: u32, count: usize) {
    memcopy::relaxed_memset(destination, value, count);
}

/// The bytes of a vector. Loops that write a text from its start copy each short piece of it as one of these: what they write behind the piece comes later anyway, so nothing depends on the length.
pub const BLOCK: usize = 32;

/// Whether a block from here on lies on the page of the byte before it. Then it can be read if that byte or the first one can. What it has behind the text never counts, but another thread may write there: so no
/// block goes behind a text in builds with a sanitizer, which would report that.
#[inline(always)]
pub fn is_on_one_page(from: usize) -> bool { !cfg!(sanitizer) && from.wrapping_sub(1) & 4095 <= 4095 - BLOCK }

#[inline(always)]
pub unsafe fn copy_block(to: *mut u8, from: usize) {
    rt::x86::_mm256_storeu_si256(to.cast(), rt::x86::_mm256_loadu_si256(from as *const _));
}

/// Copies `$n` characters, each cut to its low byte or extended with zeros.
macro_rules! convert_block {
    ($src:expr => $dst:expr, $SrcType:ident => $DstType:ident, $n:literal) => {
        $dst.cast::<rt::Vector<$DstType, $n>>().write_unaligned(rt::vector::convert::<$DstType, $SrcType, $n>(
            $src.cast::<rt::Vector<$SrcType, $n>>().read_unaligned(),
        ))
    };
}
pub(crate) use convert_block;

/// Characters of one width to those of the other. The last block of a size may write some characters a second time, so that none is left for a smaller one.
macro_rules! copy_all {
    ($src:ident => $dst:ident, $count:ident, $SrcType:ident => $DstType:ident, $copy_4:ident) => {
        if $count >= 16 {
            let mut done = 0;
            while $count.wrapping_sub(done) >= 32 {
                crate::src::utils::memcopy::convert_block!($src.add(done) => $dst.add(done), $SrcType => $DstType, 32);
                done = done.wrapping_add(32);
            }
            if $count.wrapping_sub(done) > 16 {
                crate::src::utils::memcopy::convert_block!($src.add(done) => $dst.add(done), $SrcType => $DstType, 16);
            }
            let last = $count.wrapping_sub(16);
            crate::src::utils::memcopy::convert_block!($src.add(last) => $dst.add(last), $SrcType => $DstType, 16);
        } else if $count >= 8 {
            let last = $count.wrapping_sub(8);
            crate::src::utils::memcopy::convert_block!($src => $dst, $SrcType => $DstType, 8);
            crate::src::utils::memcopy::convert_block!($src.add(last) => $dst.add(last), $SrcType => $DstType, 8);
        } else if $count >= 4 {
            let last = $count.wrapping_sub(4);
            $copy_4($dst, $src);
            $copy_4($dst.add(last), $src.add(last));
        } else if $count > 0 {
            // For one or two characters some of these are the same.
            let (middle, last) = ($count / 2, $count.wrapping_sub(1));
            *$dst = *$src as $DstType;
            *$dst.add(middle) = *$src.add(middle) as $DstType;
            *$dst.add(last) = *$src.add(last) as $DstType;
        }
    };
}
pub(crate) use copy_all;

#[inline(always)]
unsafe fn widen_4(dst: *mut u16, src: *const u8) {
    rt::x86::_mm_storel_epi64(
        dst.cast(),
        rt::x86::_mm_cvtepu8_epi16(rt::x86::_mm_cvtsi32_si128(src.cast::<i32>().read_unaligned())),
    );
}

#[inline(always)]
unsafe fn narrow_4(dst: *mut u8, src: *const u16) {
    let bytes = rt::vector::convert::<u8, u16, 8>(rt::bit_cast(rt::x86::_mm_loadl_epi64(src.cast())));
    dst.cast::<u32>().write_unaligned(rt::bit_cast::<_, u64>(bytes) as u32);
}

unsafe fn widen(dst: *mut u16, src: *const u8, count: usize) {
    copy_all!(src => dst, count, u8 => u16, widen_4);
}

unsafe fn narrow(dst: *mut u8, src: *const u16, count: usize) {
    copy_all!(src => dst, count, u16 => u8, narrow_4);
}
