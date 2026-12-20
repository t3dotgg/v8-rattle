// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/string-builder.h

use crate::include::v8_internal::MB;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;

/// Similar to std::ostringstream, but about 4x faster.
/// This base class works best for small-ish strings (up to CHUNK_SIZE); for
/// producing large amounts of text, you probably want a subclass like
/// MultiLineStringBuilder.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuilder {
    pub stack_buffer: [i8; StringBuilder::STACK_SIZE],
    /// A very simple Zone, essentially.
    pub chunks: vector<*mut i8, allocator<*mut i8>>,
    pub start: *mut i8,
    pub cursor: *mut i8,
    pub remaining_bytes: usize,
    pub on_growth: OnGrowth,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OnGrowth {
    KeepOldChunks,
    ReplacePreviousChunk,
}

impl StringBuilder {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).chunks = vector::<*mut i8, allocator<*mut i8>>::new();
        (*this).start = &raw mut (*this).stack_buffer as *mut i8;
        (*this).cursor = &raw mut (*this).stack_buffer as *mut i8;
        (*this).remaining_bytes = Self::STACK_SIZE;
        (*this).on_growth = OnGrowth::ReplacePreviousChunk;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        for chunk in rt::values(
            vector::<*mut i8, allocator<*mut i8>>::begin_mut(&raw mut (*this).chunks).__i,
            vector::<*mut i8, allocator<*mut i8>>::end_mut(&raw mut (*this).chunks).__i,
        ) {
            if !chunk.is_null() {
                rt::operator_delete_array(chunk as *mut rt::c_void);
            }
        }
        if matches!((*this).on_growth, OnGrowth::ReplacePreviousChunk)
            && (*this).start != &raw mut (*this).stack_buffer as *mut i8
        {
            if !(*this).start.is_null() {
                rt::operator_delete_array((*this).start as *mut rt::c_void);
            }
        }
        vector::<*mut i8, allocator<*mut i8>>::destroy(&raw mut (*this).chunks);
    }

    /// Reserves space for {n} characters and returns a pointer to its beginning.
    /// Clients *must* write all {n} characters after calling this!
    /// Don't call this directly, use operator<< overloads instead.
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut i8 {
        if (*this).remaining_bytes < n {
            Self::grow(this, n);
        }
        let result = (*this).cursor;
        (*this).cursor = (*this).cursor.add(n);
        (*this).remaining_bytes = (*this).remaining_bytes.wrapping_sub(n);
        result
    }

    /// Convenience wrappers.
    #[inline]
    pub unsafe fn write(this: *mut Self, data: *const u8, n: usize) {
        let ptr = Self::allocate(this, n);
        rt::memcpy(ptr as *mut rt::c_void, data as *const rt::c_void, n);
    }

    #[inline]
    pub unsafe fn write_2(this: *mut Self, data: *const i8, n: usize) {
        let ptr = Self::allocate(this, n);
        rt::memcpy(ptr as *mut rt::c_void, data as *const rt::c_void, n);
    }

    #[inline]
    pub unsafe fn start(this: *const Self) -> *const i8 { (*this).start }

    #[inline]
    pub unsafe fn cursor(this: *const Self) -> *const i8 { (*this).cursor }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { rt::ptr_diff((*this).cursor, (*this).start) as usize }

    #[inline]
    pub unsafe fn rewind_to_start(this: *mut Self) {
        (*this).remaining_bytes = (*this).remaining_bytes.wrapping_add(Self::length(this));
        (*this).cursor = (*this).start;
    }

    /// Erases the last character that was written. Calling this repeatedly
    /// isn't safe due to internal chunking of the backing store.
    #[inline]
    pub unsafe fn backspace(this: *mut Self) {
        (*this).cursor = (*this).cursor.sub(1);
        (*this).remaining_bytes = (*this).remaining_bytes.wrapping_add(1);
    }

    /// Useful for subclasses that divide the text into ranges, e.g. lines.
    #[inline]
    pub unsafe fn construct_with_on_growth(this: *mut Self, on_growth: OnGrowth) {
        (*this).chunks = vector::<*mut i8, allocator<*mut i8>>::new();
        (*this).start = &raw mut (*this).stack_buffer as *mut i8;
        (*this).cursor = &raw mut (*this).stack_buffer as *mut i8;
        (*this).remaining_bytes = Self::STACK_SIZE;
        (*this).on_growth = on_growth;
    }

    #[inline]
    pub unsafe fn start_here(this: *mut Self) { (*this).start = (*this).cursor; }

    #[inline]
    pub unsafe fn approximate_size_mb(this: *mut Self) -> usize {
        const { assert!(Self::CHUNK_SIZE == MB as usize) };
        vector::<*mut i8, allocator<*mut i8>>::size(&raw const (*this).chunks)
    }

    #[inline]
    pub unsafe fn grow(this: *mut Self, requested: usize) {
        let used = Self::length(this);
        let required = used.wrapping_add(requested);
        let chunk_size: usize = if matches!((*this).on_growth, OnGrowth::KeepOldChunks) {
            // Usually grow by CHUNK_SIZE, unless super-long lines need even more.
            if required < Self::CHUNK_SIZE { Self::CHUNK_SIZE } else { required.wrapping_mul(2) }
        } else {
            // When we only have one chunk, always (at least) double its size
            // when it grows, to minimize both wasted memory and growth effort.
            required.wrapping_mul(2)
        };
        let new_chunk = rt::operator_new_array(rt::array_size::<i8>(chunk_size, 0)) as *mut i8;
        rt::memcpy(new_chunk as *mut rt::c_void, (*this).start as *const rt::c_void, used);
        if matches!((*this).on_growth, OnGrowth::KeepOldChunks) {
            vector::<*mut i8, allocator<*mut i8>>::push_back_copy(&raw mut (*this).chunks, new_chunk);
        } else if (*this).start != &raw mut (*this).stack_buffer as *mut i8 {
            if !(*this).start.is_null() {
                rt::operator_delete_array((*this).start as *mut rt::c_void);
            }
        }
        (*this).start = new_chunk;
        (*this).cursor = new_chunk.add(used);
        (*this).remaining_bytes = chunk_size.wrapping_sub(used);
    }

    /// Start small, to be cheap for the common case.
    pub const STACK_SIZE: usize = 256;

    /// If we have to grow, grow in big steps.
    pub const CHUNK_SIZE: usize = 1024 * 1024;
}

impl rt::Destroy for StringBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringBuilder) { StringBuilder::destroy(this) }
}

#[inline]
pub unsafe fn shl(sb: *mut StringBuilder, str_: *const i8) -> *mut StringBuilder {
    let len: usize = rt::strlen(str_);
    let ptr = StringBuilder::allocate(sb, len);
    rt::memcpy(ptr as *mut rt::c_void, str_ as *const rt::c_void, len);
    sb
}

#[inline]
pub unsafe fn shl_i8(sb: *mut StringBuilder, c: i8) -> *mut StringBuilder {
    *StringBuilder::allocate(sb, 1) = c;
    sb
}

#[inline]
pub unsafe fn shl_string(sb: *mut StringBuilder, s: *const string) -> *mut StringBuilder {
    StringBuilder::write_2(sb, string::data(s), string::length(s));
    sb
}

#[inline]
pub unsafe fn shl_string_view(sb: *mut StringBuilder, s: string_view) -> *mut StringBuilder {
    StringBuilder::write_2(sb, s.data(), s.length());
    sb
}

#[inline]
pub unsafe fn shl_u32(sb: *mut StringBuilder, mut n: u32) -> *mut StringBuilder {
    if n == 0 {
        *StringBuilder::allocate(sb, 1) = b'0' as i8;
        return sb;
    }
    rt::local!(buffer, [i8; 10]);
    let end = (buffer as *mut i8).add(BUFFER_SIZE);
    let mut out = end;
    while n != 0 {
        out = out.sub(1);
        *out = (b'0' as u32 + n % 10) as i8;
        n /= 10;
    }
    StringBuilder::write_2(sb, out, rt::ptr_diff(end, out) as usize);
    sb
}

/// Just enough for a uint32.
pub const BUFFER_SIZE: usize = 10;

#[inline]
pub unsafe fn shl_i32(sb: *mut StringBuilder, value: i32) -> *mut StringBuilder {
    if value >= 0 {
        shl_u32(sb, value as u32);
    } else {
        shl_u32(shl(sb, c"-".as_ptr()), (!(value as u32)).wrapping_add(1));
    }
    sb
}
