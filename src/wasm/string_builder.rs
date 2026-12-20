// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/string-builder.h

use crate::include::v8_internal::MB;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_i8_ptr;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;

/// Similar to std::ostringstream, but about 4x faster.
/// This base class works best for small-ish strings (up to kChunkSize); for
/// producing large amounts of text, you probably want a subclass like
/// MultiLineStringBuilder.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuilder {
    pub stack_buffer_: [i8; StringBuilder::kStackSize],
    /// A very simple Zone, essentially.
    pub chunks_: vector_i8_ptr,
    pub start_: *mut i8,
    pub cursor_: *mut i8,
    pub remaining_bytes_: usize,
    pub on_growth_: StringBuilder_OnGrowth,
}

impl rt::Destroy for StringBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringBuilder) { StringBuilder::dtor(this) }
}

impl StringBuilder {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).chunks_ = vector_i8_ptr::new();
        (*this).start_ = &raw mut (*this).stack_buffer_ as *mut i8;
        (*this).cursor_ = &raw mut (*this).stack_buffer_ as *mut i8;
        (*this).remaining_bytes_ = Self::kStackSize;
        (*this).on_growth_ = Self::kReplacePreviousChunk;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        for chunk in rt::values(
            vector_i8_ptr::begin(&raw mut (*this).chunks_).__i_,
            vector_i8_ptr::end(&raw mut (*this).chunks_).__i_,
        ) {
            if !chunk.is_null() {
                rt::operator_delete(chunk as *mut rt::c_void);
            }
        }
        if (*this).on_growth_ == Self::kReplacePreviousChunk
            && (*this).start_ != &raw mut (*this).stack_buffer_ as *mut i8
        {
            if !(*this).start_.is_null() {
                rt::operator_delete((*this).start_ as *mut rt::c_void);
            }
        }
        vector_i8_ptr::__Cr_dtor_6810b(&raw mut (*this).chunks_);
    }

    /// Reserves space for {n} characters and returns a pointer to its beginning.
    /// Clients *must* write all {n} characters after calling this!
    /// Don't call this directly, use operator<< overloads instead.
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut i8 {
        if (*this).remaining_bytes_ < n {
            Self::Grow(this, n);
        }
        let result = (*this).cursor_;
        (*this).cursor_ = (*this).cursor_.add(n);
        (*this).remaining_bytes_ = (*this).remaining_bytes_.wrapping_sub(n);
        result
    }

    /// Convenience wrappers.
    #[inline]
    pub unsafe fn write_u8_ptr(this: *mut Self, data: *const u8, n: usize) {
        let ptr = Self::allocate(this, n);
        rt::memcpy(ptr as *mut rt::c_void, data as *const rt::c_void, n);
    }

    #[inline]
    pub unsafe fn write(this: *mut Self, data: *const i8, n: usize) {
        let ptr = Self::allocate(this, n);
        rt::memcpy(ptr as *mut rt::c_void, data as *const rt::c_void, n);
    }

    #[inline]
    pub unsafe fn start(this: *const Self) -> *const i8 { (*this).start_ }

    #[inline]
    pub unsafe fn cursor(this: *const Self) -> *const i8 { (*this).cursor_ }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { rt::ptr_diff((*this).cursor_, (*this).start_) as usize }

    #[inline]
    pub unsafe fn rewind_to_start(this: *mut Self) {
        (*this).remaining_bytes_ = (*this).remaining_bytes_.wrapping_add(Self::length(this));
        (*this).cursor_ = (*this).start_;
    }

    /// Erases the last character that was written. Calling this repeatedly
    /// isn't safe due to internal chunking of the backing store.
    #[inline]
    pub unsafe fn backspace(this: *mut Self) {
        (*this).cursor_ = (*this).cursor_.sub(1);
        (*this).remaining_bytes_ = (*this).remaining_bytes_.wrapping_add(1);
    }
}

pub type StringBuilder_OnGrowth = bool;
impl StringBuilder {
    pub const kKeepOldChunks: StringBuilder_OnGrowth = false;
    pub const kReplacePreviousChunk: StringBuilder_OnGrowth = true;

    /// Useful for subclasses that divide the text into ranges, e.g. lines.
    #[inline]
    pub unsafe fn ctor_OnGrowth(this: *mut Self, on_growth: StringBuilder_OnGrowth) {
        (*this).chunks_ = vector_i8_ptr::new();
        (*this).start_ = &raw mut (*this).stack_buffer_ as *mut i8;
        (*this).cursor_ = &raw mut (*this).stack_buffer_ as *mut i8;
        (*this).remaining_bytes_ = Self::kStackSize;
        (*this).on_growth_ = on_growth;
    }

    #[inline]
    pub unsafe fn start_here(this: *mut Self) { (*this).start_ = (*this).cursor_; }

    #[inline]
    pub unsafe fn approximate_size_mb(this: *mut Self) -> usize {
        const { assert!(Self::kChunkSize == MB as usize) };
        vector_i8_ptr::size(&raw const (*this).chunks_)
    }

    #[inline]
    pub unsafe fn Grow(this: *mut Self, requested: usize) {
        let used = Self::length(this);
        let required = used.wrapping_add(requested);
        let chunk_size: usize = if (*this).on_growth_ == Self::kKeepOldChunks {
            // Usually grow by kChunkSize, unless super-long lines need even more.
            if required < Self::kChunkSize { Self::kChunkSize } else { required.wrapping_mul(2) }
        } else {
            // When we only have one chunk, always (at least) double its size
            // when it grows, to minimize both wasted memory and growth effort.
            required.wrapping_mul(2)
        };
        let new_chunk = rt::operator_new(rt::array_size::<i8>(chunk_size, 0)) as *mut i8;
        rt::memcpy(new_chunk as *mut rt::c_void, (*this).start_ as *const rt::c_void, used);
        if (*this).on_growth_ == Self::kKeepOldChunks {
            vector_i8_ptr::__Cr_push_back_T_7444b(&raw mut (*this).chunks_, new_chunk);
        } else if (*this).start_ != &raw mut (*this).stack_buffer_ as *mut i8 {
            if !(*this).start_.is_null() {
                rt::operator_delete((*this).start_ as *mut rt::c_void);
            }
        }
        (*this).start_ = new_chunk;
        (*this).cursor_ = new_chunk.add(used);
        (*this).remaining_bytes_ = chunk_size.wrapping_sub(used);
    }

    /// Start small, to be cheap for the common case.
    pub const kStackSize: usize = 256;

    /// If we have to grow, grow in big steps.
    pub const kChunkSize: usize = 1024 * 1024;
}

#[inline]
pub unsafe fn op_shl_i8_ptr(sb: *mut StringBuilder, str_: *const i8) -> *mut StringBuilder {
    let len: usize = rt::strlen(str_);
    let ptr = StringBuilder::allocate(sb, len);
    rt::memcpy(ptr as *mut rt::c_void, str_ as *const rt::c_void, len);
    sb
}

#[inline]
pub unsafe fn op_shl(sb: *mut StringBuilder, c: i8) -> *mut StringBuilder {
    *StringBuilder::allocate(sb, 1) = c;
    sb
}

#[inline]
pub unsafe fn op_shl_string_ref(sb: *mut StringBuilder, s: *const basic_string<i8>) -> *mut StringBuilder {
    StringBuilder::write(
        sb,
        <basic_string<i8>>::__Cr_data_const_40dc9(s),
        <basic_string<i8>>::__Cr_length_const_f9999(s),
    );
    sb
}

#[inline]
pub unsafe fn op_shl_string_view(
    sb: *mut StringBuilder,
    s: basic_string_view<i8, char_traits_i8>,
) -> *mut StringBuilder {
    StringBuilder::write(sb, s.data(), s.length());
    sb
}

#[inline]
pub unsafe fn op_shl_u32(sb: *mut StringBuilder, mut n: u32) -> *mut StringBuilder {
    if n == 0 {
        *StringBuilder::allocate(sb, 1) = b'0' as i8;
        return sb;
    }
    rt::local!(buffer, [i8; 10]);
    let end = (buffer as *mut i8).add(op_shl_kBufferSize);
    let mut out = end;
    while n != 0 {
        out = out.sub(1);
        *out = (b'0' as u32).wrapping_add(n % 10) as i8;
        n = n / 10;
    }
    StringBuilder::write(sb, out, rt::ptr_diff(end, out) as usize);
    sb
}

/// Just enough for a uint32.
pub const op_shl_kBufferSize: usize = 10;

#[inline]
pub unsafe fn op_shl_i32(sb: *mut StringBuilder, value: i32) -> *mut StringBuilder {
    if value >= 0 {
        op_shl_u32(sb, value as u32);
    } else {
        op_shl_u32(op_shl_i8_ptr(sb, c"-".as_ptr()), (!(value as u32)).wrapping_add(1));
    }
    sb
}
