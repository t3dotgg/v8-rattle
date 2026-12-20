// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/memcopy.h, src/utils/memcopy.rs

#[inline]
pub unsafe fn MemMove(dest: *mut rt::c_void, src: *const rt::c_void, size: usize) {
    crate::src::base::memcopy::MemMove(dest, src, size);
}

#[inline]
pub unsafe fn MemCopy(dest: *mut rt::c_void, src: *const rt::c_void, size: usize) {
    crate::src::base::memcopy::MemCopy(dest, src, size);
}

// Copies words from |src| to |dst|. The data spans must not overlap.
// |src| and |dst| must be TWord-size aligned.
#[inline]
pub unsafe fn CopyImpl_i8_usize(dst_ptr: *mut i8, src_ptr: *const i8, count: usize) {
    let kTWordSize: usize = size_of::<i8>();
    // Preserve the domain of `count`. This ensures that e.g. `uint32_t` counts
    // stay within `uint32_t` byte range for security reasons.
    let byte_size: usize = count.wrapping_mul(kTWordSize);
    MemCopy(dst_ptr as *mut rt::c_void, src_ptr as *const rt::c_void, byte_size);
}

#[inline]
pub unsafe fn CopyImpl_u8_usize(dst_ptr: *mut u8, src_ptr: *const u8, count: usize) {
    let kTWordSize: usize = size_of::<u8>();
    // Preserve the domain of `count`. This ensures that e.g. `uint32_t` counts
    // stay within `uint32_t` byte range for security reasons.
    let byte_size: usize = count.wrapping_mul(kTWordSize);
    MemCopy(dst_ptr as *mut rt::c_void, src_ptr as *const rt::c_void, byte_size);
}

#[inline]
pub unsafe fn CopyImpl_u32_u32(dst_ptr: *mut u32, src_ptr: *const u32, count: u32) {
    let kTWordSize = size_of::<u32>() as u32;
    // Preserve the domain of `count`. This ensures that e.g. `uint32_t` counts
    // stay within `uint32_t` byte range for security reasons.
    let byte_size: u32 = count.wrapping_mul(kTWordSize);
    MemCopy(dst_ptr as *mut rt::c_void, src_ptr as *const rt::c_void, byte_size as usize);
}

// Copies `count` tagged words from `src` to `dst`.  The data spans must not
// overlap. `src` and `dst` must be kTaggedSize-aligned. The size is passed as
// `uint32_t` as tagged copies are only used for on-heap objects which never
// exceed the 32-bit range.
#[inline]
pub unsafe fn CopyTagged(dst: usize, src: usize, count: u32) {
    CopyImpl_u32_u32(dst as *mut u32, src as *const u32, count);
}

// Copies `count` bytes from `src` to `dst`.  The data spans must not overlap.
#[inline]
pub unsafe fn CopyBytes_i8(dst: *mut i8, src: *const i8, count: usize) { CopyImpl_i8_usize(dst, src, count); }

#[inline]
pub unsafe fn CopyBytes_u8(dst: *mut u8, src: *const u8, count: usize) { CopyImpl_u8_usize(dst, src, count); }

// Copy from 8bit/16bit chars to 8bit/16bit chars. Values are zero-extended if
// needed. Ranges are not allowed to overlap.
#[inline]
pub unsafe fn CopyChars_i8_u8(dst: *mut u8, src: *const i8, count: usize) {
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
pub unsafe fn CopyChars_i8_u16(dst: *mut u16, src: *const i8, count: usize) {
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
pub unsafe fn internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_aef68(dst: *mut u16, src: *const u8, count: usize) {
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
pub unsafe fn CopyChars_u8_u8(dst: *mut u8, src: *const u8, count: usize) {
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
pub unsafe fn internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(dst: *mut u16, src: *const u8, count: usize) {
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
pub unsafe fn CopyChars_u32_u16(dst: *mut u16, src: *const u32, count: usize) {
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
pub unsafe fn CopyChars_u16_u8(dst: *mut u8, src: *const u16, count: usize) {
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
pub unsafe fn CopyChars_u16_u16(dst: *mut u16, src: *const u16, count: usize) {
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

// Fills `destination` with `count` `value`s.
#[inline]
pub unsafe fn Relaxed_Memset_u32(destination: *mut u32, value: u32, count: usize) {
    crate::src::base::memcopy::Relaxed_Memset_u32(destination, value, count);
}

/// Copies `$n` characters, each cut to its low byte or extended with zeros.
macro_rules! copy_block {
    ($src:expr => $dst:expr, $SrcType:ident => $DstType:ident, $n:literal) => {
        $dst.cast::<rt::Vector<$DstType, $n>>().write_unaligned(rt::vector::convert::<$DstType, $SrcType, $n>(
            $src.cast::<rt::Vector<$SrcType, $n>>().read_unaligned(),
        ))
    };
}
pub(crate) use copy_block;

/// Characters of one width to those of the other. The last block of a size may write some characters a second time, so that none is left for a smaller one.
macro_rules! copy_all {
    ($src:ident => $dst:ident, $count:ident, $SrcType:ident => $DstType:ident, $copy_4:ident) => {
        if $count >= 16 {
            let mut done = 0;
            while $count.wrapping_sub(done) >= 32 {
                crate::src::utils::memcopy::copy_block!($src.add(done) => $dst.add(done), $SrcType => $DstType, 32);
                done = done.wrapping_add(32);
            }
            if $count.wrapping_sub(done) > 16 {
                crate::src::utils::memcopy::copy_block!($src.add(done) => $dst.add(done), $SrcType => $DstType, 16);
            }
            let last = $count.wrapping_sub(16);
            crate::src::utils::memcopy::copy_block!($src.add(last) => $dst.add(last), $SrcType => $DstType, 16);
        } else if $count >= 8 {
            let last = $count.wrapping_sub(8);
            crate::src::utils::memcopy::copy_block!($src => $dst, $SrcType => $DstType, 8);
            crate::src::utils::memcopy::copy_block!($src.add(last) => $dst.add(last), $SrcType => $DstType, 8);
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
