// Copyright 2022 the V8 project authors. All rights reserved.
// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/output-stream-writer.cc, src/profiler/output-stream-writer.h

use crate::include::v8_profiler::{OutputStream, OutputStream_vtable};
use crate::lib::__system_error::errc::errc_;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::unique_array::UniqueArray;
use crate::src::copies::lib::__charconv::to_chars_integral::{
    to_chars_i32_0, to_chars_isize_0, to_chars_u32_0, to_chars_u8_0, to_chars_usize_0,
};
use crate::src::strings::unicode::Utf8;
use crate::src::utils::memcopy::MemCopy;

pub unsafe fn WriteUChar(w: *mut OutputStreamWriter, u: u32) {
    OutputStreamWriter::AddString(w, c"\\u".as_ptr());
    OutputStreamWriter::AddCharacter(w, *(WriteUChar_hex_chars.p() as *const i8).offset(((u >> 12) & 0xF) as isize));
    OutputStreamWriter::AddCharacter(w, *(WriteUChar_hex_chars.p() as *const i8).offset(((u >> 8) & 0xF) as isize));
    OutputStreamWriter::AddCharacter(w, *(WriteUChar_hex_chars.p() as *const i8).offset(((u >> 4) & 0xF) as isize));
    OutputStreamWriter::AddCharacter(w, *(WriteUChar_hex_chars.p() as *const i8).offset((u & 0xF) as isize));
}

pub static WriteUChar_hex_chars: rt::Const<[i8; 17]> = rt::Const::new(rt::chars(b"0123456789ABCDEF"));

impl OutputStreamWriter {
    pub unsafe fn AddJsonEscapedString(this: *mut Self, mut s: *const u8) {
        Self::AddCharacter(this, b'"' as i8);
        while *s != 0 {
            match *s {
                8 => {
                    Self::AddString(this, c"\\b".as_ptr());
                }
                12 => {
                    Self::AddString(this, c"\\f".as_ptr());
                }
                b'\n' => {
                    Self::AddString(this, c"\\n".as_ptr());
                }
                b'\r' => {
                    Self::AddString(this, c"\\r".as_ptr());
                }
                b'\t' => {
                    Self::AddString(this, c"\\t".as_ptr());
                }
                b'"' | b'\\' => {
                    Self::AddCharacter(this, 92);
                    Self::AddCharacter(this, *s as i8);
                }
                _ => {
                    if *s > 31 && *s < 128 {
                        Self::AddCharacter(this, *s as i8);
                    } else if *s <= 31 {
                        // Special character with no dedicated literal.
                        WriteUChar(this, *s as u32);
                    } else {
                        // Convert UTF-8 into \u UTF-16 literal.
                        let mut length: usize = 1;
                        let mut cursor: usize = 0;
                        while length <= 4 && *s.add(length) != 0 {
                            length = length.wrapping_add(1);
                        }
                        let c = Utf8::CalculateValue(s, length, &raw mut cursor);
                        if c != Utf8::kBadChar {
                            WriteUChar(this, c);
                            s = s.add(cursor.wrapping_sub(1));
                        } else {
                            Self::AddCharacter(this, b'?' as i8);
                        }
                    }
                }
            }
            s = s.add(1);
        }
        Self::AddCharacter(this, b'"' as i8);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutputStreamWriter {
    pub stream_: *mut OutputStream,
    pub chunk_size_: i32,
    pub chunk_: UniqueArray<i8, *mut i8>,
    pub chunk_pos_: i32,
    pub aborted_: bool,
}

impl rt::Destroy for OutputStreamWriter {
    #[inline(always)]
    unsafe fn destroy(this: *mut OutputStreamWriter) { OutputStreamWriter::dtor(this) }
}

impl OutputStreamWriter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UniqueArray::<i8, *mut i8>::base_dtor_4cf7b(&raw mut (*this).chunk_); }

    #[inline]
    pub unsafe fn new(stream: *mut OutputStream) -> Self {
        let mut this = Self {
            stream_: stream,
            chunk_size_: ((**(stream as *const *const OutputStream_vtable)).GetChunkSize)(stream),
            chunk_: rt::room!(UniqueArray<i8, *mut i8>),
            chunk_pos_: 0,
            aborted_: false,
        };
        UniqueArray::<i8, *mut i8>::base_NewForOverwrite_usize_e4919(&raw mut this.chunk_, this.chunk_size_ as usize);
        this.chunk_pos_ = 0;
        this.aborted_ = false;
        this
    }

    #[inline]
    pub unsafe fn aborted(this: *mut Self) -> bool { (*this).aborted_ }

    #[inline]
    pub unsafe fn AddCharacter(this: *mut Self, c: i8) {
        let v_1 = (*this).chunk_pos_;
        (*this).chunk_pos_ = v_1.wrapping_add(1);
        *UniqueArray::<i8, *mut i8>::base_op_index_usize_const_9276d(&raw const (*this).chunk_, v_1 as usize) = c;
        Self::MaybeWriteChunk(this);
    }

    #[inline]
    pub unsafe fn AddString(this: *mut Self, mut s: *const i8) {
        let len: usize = rt::strlen(s);
        let s_end = s.add(len);
        while s < s_end {
            let s_chunk_size = (*this).chunk_size_.wrapping_sub((*this).chunk_pos_).min(rt::ptr_diff(s_end, s) as i32);
            MemCopy(
                UniqueArray::<i8, *mut i8>::begin(&raw const (*this).chunk_).offset((*this).chunk_pos_ as isize)
                    as *mut rt::c_void,
                s as *const rt::c_void,
                s_chunk_size as usize,
            );
            s = s.offset(s_chunk_size as isize);
            (*this).chunk_pos_ = (*this).chunk_pos_.wrapping_add(s_chunk_size);
            Self::MaybeWriteChunk(this);
        }
    }

    #[inline]
    pub unsafe fn AddNumber_i32(this: *mut Self, n: i32) {
        let result = to_chars_i32_0(
            UniqueArray::<i8, *mut i8>::begin(&raw const (*this).chunk_).offset((*this).chunk_pos_ as isize),
            UniqueArray::<i8, *mut i8>::base_end_const_b725b(&raw const (*this).chunk_),
            n,
        );
        if result.ec == 0 {
            (*this).chunk_pos_ =
                rt::ptr_diff(result.ptr, UniqueArray::<i8, *mut i8>::begin(&raw const (*this).chunk_)) as i32;
            Self::MaybeWriteChunk(this);
        } else {
            // Expected to be the only possible reason for `to_chars` to fail.
            rt::check!(result.ec == errc_::value_too_large, V8_Fatal, c"result.ec == std::errc::value_too_large");
            // Write the current chunk and try again if we haven't already.
            rt::check!((*this).chunk_pos_ > 0, V8_Fatal, c"Chunk size insufficient to serialize number");
            Self::WriteChunk(this);
            Self::AddNumber_i32(this, n);
        }
    }

    #[inline]
    pub unsafe fn AddNumber_isize(this: *mut Self, n: isize) {
        let result = to_chars_isize_0(
            UniqueArray::<i8, *mut i8>::begin(&raw const (*this).chunk_).offset((*this).chunk_pos_ as isize),
            UniqueArray::<i8, *mut i8>::base_end_const_b725b(&raw const (*this).chunk_),
            n,
        );
        if result.ec == 0 {
            (*this).chunk_pos_ =
                rt::ptr_diff(result.ptr, UniqueArray::<i8, *mut i8>::begin(&raw const (*this).chunk_)) as i32;
            Self::MaybeWriteChunk(this);
        } else {
            // Expected to be the only possible reason for `to_chars` to fail.
            rt::check!(result.ec == errc_::value_too_large, V8_Fatal, c"result.ec == std::errc::value_too_large");
            // Write the current chunk and try again if we haven't already.
            rt::check!((*this).chunk_pos_ > 0, V8_Fatal, c"Chunk size insufficient to serialize number");
            Self::WriteChunk(this);
            Self::AddNumber_isize(this, n);
        }
    }

    #[inline]
    pub unsafe fn AddNumber_u8(this: *mut Self, n: u8) {
        let result = to_chars_u8_0(
            UniqueArray::<i8, *mut i8>::begin(&raw const (*this).chunk_).offset((*this).chunk_pos_ as isize),
            UniqueArray::<i8, *mut i8>::base_end_const_b725b(&raw const (*this).chunk_),
            n,
        );
        if result.ec == 0 {
            (*this).chunk_pos_ =
                rt::ptr_diff(result.ptr, UniqueArray::<i8, *mut i8>::begin(&raw const (*this).chunk_)) as i32;
            Self::MaybeWriteChunk(this);
        } else {
            // Expected to be the only possible reason for `to_chars` to fail.
            rt::check!(result.ec == errc_::value_too_large, V8_Fatal, c"result.ec == std::errc::value_too_large");
            // Write the current chunk and try again if we haven't already.
            rt::check!((*this).chunk_pos_ > 0, V8_Fatal, c"Chunk size insufficient to serialize number");
            Self::WriteChunk(this);
            Self::AddNumber_u8(this, n);
        }
    }

    #[inline]
    pub unsafe fn AddNumber_u32(this: *mut Self, n: u32) {
        let result = to_chars_u32_0(
            UniqueArray::<i8, *mut i8>::begin(&raw const (*this).chunk_).offset((*this).chunk_pos_ as isize),
            UniqueArray::<i8, *mut i8>::base_end_const_b725b(&raw const (*this).chunk_),
            n,
        );
        if result.ec == 0 {
            (*this).chunk_pos_ =
                rt::ptr_diff(result.ptr, UniqueArray::<i8, *mut i8>::begin(&raw const (*this).chunk_)) as i32;
            Self::MaybeWriteChunk(this);
        } else {
            // Expected to be the only possible reason for `to_chars` to fail.
            rt::check!(result.ec == errc_::value_too_large, V8_Fatal, c"result.ec == std::errc::value_too_large");
            // Write the current chunk and try again if we haven't already.
            rt::check!((*this).chunk_pos_ > 0, V8_Fatal, c"Chunk size insufficient to serialize number");
            Self::WriteChunk(this);
            Self::AddNumber_u32(this, n);
        }
    }

    #[inline]
    pub unsafe fn AddNumber_usize(this: *mut Self, n: usize) {
        let result = to_chars_usize_0(
            UniqueArray::<i8, *mut i8>::begin(&raw const (*this).chunk_).offset((*this).chunk_pos_ as isize),
            UniqueArray::<i8, *mut i8>::base_end_const_b725b(&raw const (*this).chunk_),
            n,
        );
        if result.ec == 0 {
            (*this).chunk_pos_ =
                rt::ptr_diff(result.ptr, UniqueArray::<i8, *mut i8>::begin(&raw const (*this).chunk_)) as i32;
            Self::MaybeWriteChunk(this);
        } else {
            // Expected to be the only possible reason for `to_chars` to fail.
            rt::check!(result.ec == errc_::value_too_large, V8_Fatal, c"result.ec == std::errc::value_too_large");
            // Write the current chunk and try again if we haven't already.
            rt::check!((*this).chunk_pos_ > 0, V8_Fatal, c"Chunk size insufficient to serialize number");
            Self::WriteChunk(this);
            Self::AddNumber_usize(this, n);
        }
    }

    #[inline]
    pub unsafe fn Finalize(this: *mut Self) {
        if (*this).aborted_ {
            return;
        }
        if (*this).chunk_pos_ != 0 {
            Self::WriteChunk(this);
        }
        // Writing the final chunk above may itself have been aborted by the
        // stream. v8::OutputStream guarantees that EndOfStream() is not called
        // once writing was aborted.
        if !(*this).aborted_ {
            ((**((*this).stream_ as *const *const OutputStream_vtable)).EndOfStream)((*this).stream_);
        }
    }

    #[inline]
    pub unsafe fn MaybeWriteChunk(this: *mut Self) {
        if (*this).chunk_pos_ == (*this).chunk_size_ {
            Self::WriteChunk(this);
        }
    }

    #[inline]
    pub unsafe fn WriteChunk(this: *mut Self) {
        if (*this).aborted_ {
            return;
        }
        if ((**((*this).stream_ as *const *const OutputStream_vtable)).WriteAsciiChunk)(
            (*this).stream_,
            UniqueArray::<i8, *mut i8>::begin(&raw const (*this).chunk_),
            (*this).chunk_pos_,
        ) == OutputStream::kAbort
        {
            (*this).aborted_ = true;
        }
        (*this).chunk_pos_ = 0;
    }
}
