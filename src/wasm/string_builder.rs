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
use rt::{Place as _, Ptr, Text as _};

/// Similar to std::ostringstream, but about 4x faster.
/// This base class works best for small-ish strings (up to CHUNK_SIZE); for
/// producing large amounts of text, you probably want a subclass like
/// MultiLineStringBuilder.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuilder {
    pub stack_buffer: [i8; StringBuilder::STACK_SIZE],
    /// A very simple Zone, essentially.
    pub chunks: vector<Ptr<i8>, allocator<Ptr<i8>>>,
    pub start: Ptr<i8>,
    pub cursor: Ptr<i8>,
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
    pub unsafe fn construct(&self) {
        self.m().chunks = vector::<Ptr<i8>, allocator<Ptr<i8>>>::new();
        self.m().start = self.stack_buffer.p().cast();
        self.m().cursor = self.stack_buffer.p().cast();
        self.m().remaining_bytes = Self::STACK_SIZE;
        self.m().on_growth = OnGrowth::ReplacePreviousChunk;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        for chunk in rt::values(self.chunks.begin_mut().__i, self.chunks.end_mut().__i) {
            if !chunk.is_null() {
                rt::operator_delete_array(chunk.cast::<rt::c_void>());
            }
        }
        if matches!(self.on_growth, OnGrowth::ReplacePreviousChunk) && self.start != self.stack_buffer.p().cast() {
            if !self.start.is_null() {
                rt::operator_delete_array(self.start.cast::<rt::c_void>());
            }
        }
        self.chunks.destroy();
    }

    /// Reserves space for {n} characters and returns a pointer to its beginning.
    /// Clients *must* write all {n} characters after calling this!
    /// Don't call this directly, use operator<< overloads instead.
    #[inline]
    pub unsafe fn allocate(&self, n: usize) -> Ptr<i8> {
        if self.remaining_bytes < n {
            self.grow(n);
        }
        let result = self.cursor;
        self.m().cursor = self.cursor.add(n);
        self.m().remaining_bytes = self.remaining_bytes.wrapping_sub(n);
        result
    }

    /// Convenience wrappers.
    #[inline]
    pub unsafe fn write(&self, data: Ptr<u8>, n: usize) {
        let ptr = self.allocate(n);
        rt::memcpy(ptr.cast::<rt::c_void>(), data.cast::<rt::c_void>(), n);
    }

    #[inline]
    pub unsafe fn write_2(&self, data: Ptr<i8>, n: usize) {
        let ptr = self.allocate(n);
        rt::memcpy(ptr.cast::<rt::c_void>(), data.cast::<rt::c_void>(), n);
    }

    #[inline]
    pub unsafe fn start(&self) -> Ptr<i8> { self.start }

    #[inline]
    pub unsafe fn cursor(&self) -> Ptr<i8> { self.cursor }

    #[inline]
    pub unsafe fn length(&self) -> usize { rt::ptr_diff(self.cursor, self.start) as usize }

    #[inline]
    pub unsafe fn rewind_to_start(&self) {
        self.m().remaining_bytes = self.remaining_bytes.wrapping_add(self.length());
        self.m().cursor = self.start;
    }

    /// Erases the last character that was written. Calling this repeatedly
    /// isn't safe due to internal chunking of the backing store.
    #[inline]
    pub unsafe fn backspace(&self) {
        rt::dcheck!(self.cursor > self.start);
        self.m().cursor = self.cursor.sub(1);
        self.m().remaining_bytes = self.remaining_bytes.wrapping_add(1);
    }

    /// Useful for subclasses that divide the text into ranges, e.g. lines.
    #[inline]
    pub unsafe fn construct_with_on_growth(&self, on_growth: OnGrowth) {
        self.m().chunks = vector::<Ptr<i8>, allocator<Ptr<i8>>>::new();
        self.m().start = self.stack_buffer.p().cast();
        self.m().cursor = self.stack_buffer.p().cast();
        self.m().remaining_bytes = Self::STACK_SIZE;
        self.m().on_growth = on_growth;
    }

    #[inline]
    pub unsafe fn start_here(&self) { self.m().start = self.cursor; }

    #[inline]
    pub unsafe fn approximate_size_mb(&self) -> usize {
        const { assert!(Self::CHUNK_SIZE == MB as usize) };
        self.chunks.size()
    }

    #[inline]
    pub unsafe fn grow(&self, requested: usize) {
        let used = self.length();
        let required = used.wrapping_add(requested);
        let chunk_size: usize = if matches!(self.on_growth, OnGrowth::KeepOldChunks) {
            // Usually grow by CHUNK_SIZE, unless super-long lines need even more.
            if required < Self::CHUNK_SIZE { Self::CHUNK_SIZE } else { required.wrapping_mul(2) }
        } else {
            // When we only have one chunk, always (at least) double its size
            // when it grows, to minimize both wasted memory and growth effort.
            required.wrapping_mul(2)
        };
        let new_chunk = rt::operator_new_array(rt::array_size::<i8>(chunk_size, 0)).cast::<i8>();
        rt::memcpy(new_chunk.cast::<rt::c_void>(), self.start.cast::<rt::c_void>(), used);
        if matches!(self.on_growth, OnGrowth::KeepOldChunks) {
            self.chunks.push_back_copy(new_chunk);
        } else if self.start != self.stack_buffer.p().cast() {
            if !self.start.is_null() {
                rt::operator_delete_array(self.start.cast::<rt::c_void>());
            }
        }
        self.m().start = new_chunk;
        self.m().cursor = new_chunk.add(used);
        self.m().remaining_bytes = chunk_size.wrapping_sub(used);
    }

    /// Start small, to be cheap for the common case.
    pub const STACK_SIZE: usize = 256;

    /// If we have to grow, grow in big steps.
    pub const CHUNK_SIZE: usize = 1024 * 1024;
}

impl rt::Destroy for StringBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringBuilder) { StringBuilder::destroy(&*this) }
}

#[inline]
pub unsafe fn shl(sb: Ptr<StringBuilder>, str_: Ptr<i8>) -> Ptr<StringBuilder> {
    let len: usize = rt::strlen(str_);
    let ptr = sb.allocate(len);
    rt::memcpy(ptr.cast::<rt::c_void>(), str_.cast::<rt::c_void>(), len);
    sb
}

#[inline]
pub unsafe fn shl_i8(sb: Ptr<StringBuilder>, c: i8) -> Ptr<StringBuilder> {
    *sb.allocate(1).m() = c;
    sb
}

#[inline]
pub unsafe fn shl_string(sb: Ptr<StringBuilder>, s: Ptr<string>) -> Ptr<StringBuilder> {
    sb.write_2(s.data(), s.length());
    sb
}

#[inline]
pub unsafe fn shl_string_view(sb: Ptr<StringBuilder>, s: string_view) -> Ptr<StringBuilder> {
    sb.write_2(s.data(), s.length());
    sb
}

#[inline]
pub unsafe fn shl_u32(sb: Ptr<StringBuilder>, mut n: u32) -> Ptr<StringBuilder> {
    if n == 0 {
        *sb.allocate(1).m() = b'0' as i8;
        return sb;
    }
    rt::local!(buffer, [i8; 10]);
    let end = buffer.cast::<i8>().add(BUFFER_SIZE);
    let mut out = end;
    while n != 0 {
        out = out.sub(1);
        *out.m() = (b'0' as u32 + n % 10) as i8;
        n /= 10;
    }
    sb.write_2(out, rt::ptr_diff(end, out) as usize);
    sb
}

/// Just enough for a uint32.
pub const BUFFER_SIZE: usize = 10;

#[inline]
pub unsafe fn shl_i32(sb: Ptr<StringBuilder>, value: i32) -> Ptr<StringBuilder> {
    if value >= 0 {
        shl_u32(sb, value as u32);
    } else {
        shl_u32(shl(sb, c"-".p()), (!(value as u32)).wrapping_add(1));
    }
    sb
}
