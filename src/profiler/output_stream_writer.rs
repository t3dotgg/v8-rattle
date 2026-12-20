// Copyright 2022 the V8 project authors. All rights reserved.
// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/output-stream-writer.cc, src/profiler/output-stream-writer.h

use crate::include::v8_profiler::{OutputStream, WriteResult};
use crate::lib::charconv::to_chars_result;
use crate::lib::system_error::errc_;
use crate::src::base::logging::{check, check_with_msg};
use crate::src::base::unique_array::UniqueArray;
use crate::src::strings::unicode::Utf8;
use crate::src::utils::memcopy::mem_copy;
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::MAX_INT};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutputStreamWriter {
    pub stream: *mut OutputStream,
    pub chunk_size: i32,
    pub chunk: UniqueArray<i8>,
    pub chunk_pos: i32,
    pub aborted: bool,
}

impl OutputStreamWriter {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UniqueArray::destroy(&raw mut (*this).chunk); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(stream: *mut OutputStream) -> Self {
        let mut this = Self {
            stream,
            chunk_size: OutputStream::dyn_get_chunk_size(stream),
            chunk: rt::room!(UniqueArray<i8>),
            chunk_pos: 0,
            aborted: false,
        };
        UniqueArray::new_for_overwrite(&raw mut this.chunk, this.chunk_size as usize);
        this.chunk_pos = 0;
        this.aborted = false;
        rt::dcheck!(this.chunk_size > 0);
        this
    }

    #[inline]
    pub unsafe fn aborted(this: *mut Self) -> bool { (*this).aborted }

    #[inline]
    pub unsafe fn add_character(this: *mut Self, c: i8) {
        rt::dcheck!(c != 0);
        rt::dcheck!((*this).chunk_pos < (*this).chunk_size);
        let v = (*this).chunk_pos;
        (*this).chunk_pos = v.wrapping_add(1);
        *UniqueArray::index(&raw const (*this).chunk, v as usize) = c;
        Self::maybe_write_chunk(this);
    }

    #[inline]
    pub unsafe fn add_string(this: *mut Self, mut s: *const i8) {
        let len: usize = rt::strlen(s);
        rt::dcheck!(MAX_INT as usize >= len);
        let s_end = s.add(len);
        while s < s_end {
            let s_chunk_size = (*this).chunk_size.wrapping_sub((*this).chunk_pos).min(rt::ptr_diff(s_end, s) as i32);
            rt::dcheck!(s_chunk_size > 0);
            mem_copy(
                <UniqueArray<i8>>::begin_i8(&raw const (*this).chunk).offset((*this).chunk_pos as isize)
                    as *mut rt::c_void,
                s as *const rt::c_void,
                s_chunk_size as usize,
            );
            s = s.offset(s_chunk_size as isize);
            (*this).chunk_pos = (*this).chunk_pos.wrapping_add(s_chunk_size);
            Self::maybe_write_chunk(this);
        }
    }

    #[inline]
    pub unsafe fn add_number<T: Copy>(this: *mut Self, n: T)
    where
        *mut i8: ToChars<T>,
    {
        let result = <*mut i8 as ToChars<T>>::to_chars(
            <UniqueArray<i8>>::begin_i8(&raw const (*this).chunk).offset((*this).chunk_pos as isize),
            <UniqueArray<i8>>::end(&raw const (*this).chunk),
            n,
        );
        if result.ec == 0 {
            (*this).chunk_pos = rt::ptr_diff(result.ptr, <UniqueArray<i8>>::begin_i8(&raw const (*this).chunk)) as i32;
            Self::maybe_write_chunk(this);
        } else {
            // Expected to be the only possible reason for `to_chars` to fail.
            check!(result.ec == errc_::VALUE_TOO_LARGE, c"result.ec == std::errc::value_too_large");
            // Write the current chunk and try again if we haven't already.
            check_with_msg!((*this).chunk_pos > 0, c"Chunk size insufficient to serialize number");
            Self::write_chunk(this);
            Self::add_number(this, n);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn finalize(this: *mut Self) {
        if (*this).aborted {
            return;
        }
        rt::dcheck!((*this).chunk_pos < (*this).chunk_size);
        if (*this).chunk_pos != 0 {
            Self::write_chunk(this);
        }
        // Writing the final chunk above may itself have been aborted by the
        // stream. v8::OutputStream guarantees that end_of_stream() is not called
        // once writing was aborted.
        if !(*this).aborted {
            OutputStream::end_of_stream((*this).stream);
        }
    }

    #[inline]
    pub unsafe fn maybe_write_chunk(this: *mut Self) {
        rt::dcheck!((*this).chunk_pos <= (*this).chunk_size);
        if (*this).chunk_pos == (*this).chunk_size {
            Self::write_chunk(this);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn write_chunk(this: *mut Self) {
        if (*this).aborted {
            return;
        }
        if matches!(
            OutputStream::write_ascii_chunk(
                (*this).stream,
                <UniqueArray<i8>>::begin_i8(&raw const (*this).chunk),
                (*this).chunk_pos
            ),
            WriteResult::Abort
        ) {
            (*this).aborted = true;
        }
        (*this).chunk_pos = 0;
    }
}

impl rt::Destroy for OutputStreamWriter {
    #[inline(always)]
    unsafe fn destroy(this: *mut OutputStreamWriter) { OutputStreamWriter::destroy(this) }
}

pub trait ToChars<_Tp>: Sized {
    unsafe fn to_chars(__first: *mut i8, __last: *mut i8, __value: _Tp) -> to_chars_result;
}

pub unsafe fn write_u_char(w: *mut OutputStreamWriter, u: u32) {
    OutputStreamWriter::add_string(w, c"\\u".as_ptr());
    OutputStreamWriter::add_character(w, *(HEX_CHARS.p() as *const i8).offset(((u >> 12) & 0xF) as isize));
    OutputStreamWriter::add_character(w, *(HEX_CHARS.p() as *const i8).offset(((u >> 8) & 0xF) as isize));
    OutputStreamWriter::add_character(w, *(HEX_CHARS.p() as *const i8).offset(((u >> 4) & 0xF) as isize));
    OutputStreamWriter::add_character(w, *(HEX_CHARS.p() as *const i8).offset((u & 0xF) as isize));
}

pub static HEX_CHARS: rt::Const<[i8; 17]> = rt::Const::new(rt::chars(b"0123456789ABCDEF"));

impl OutputStreamWriter {
    pub unsafe fn add_json_escaped_string(this: *mut Self, mut s: *const u8) {
        Self::add_character(this, b'"' as i8);
        while *s != 0 {
            match *s {
                8 => {
                    Self::add_string(this, c"\\b".as_ptr());
                }
                12 => {
                    Self::add_string(this, c"\\f".as_ptr());
                }
                b'\n' => {
                    Self::add_string(this, c"\\n".as_ptr());
                }
                b'\r' => {
                    Self::add_string(this, c"\\r".as_ptr());
                }
                b'\t' => {
                    Self::add_string(this, c"\\t".as_ptr());
                }
                b'"' | b'\\' => {
                    Self::add_character(this, 92);
                    Self::add_character(this, *s as i8);
                }
                _ => {
                    if *s > 31 && *s < 128 {
                        Self::add_character(this, *s as i8);
                    } else if *s <= 31 {
                        // Special character with no dedicated literal.
                        write_u_char(this, *s as u32);
                    } else {
                        // Convert UTF-8 into \u UTF-16 literal.
                        let mut length: usize = 1;
                        let mut cursor: usize = 0;
                        while length <= 4 && *s.add(length) != 0 {
                            length += 1;
                        }
                        let c = Utf8::calculate_value(s, length, &raw mut cursor);
                        if c != Utf8::BAD_CHAR {
                            write_u_char(this, c);
                            rt::dcheck!(cursor != 0);
                            s = s.add(cursor.wrapping_sub(1));
                        } else {
                            Self::add_character(this, b'?' as i8);
                        }
                    }
                }
            }
            s = s.add(1);
        }
        Self::add_character(this, b'"' as i8);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/profiler/output_stream_writer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
