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
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::MAX_INT};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutputStreamWriter {
    pub stream: Ptr<OutputStream>,
    pub chunk_size: i32,
    pub chunk: UniqueArray<i8>,
    pub chunk_pos: i32,
    pub aborted: bool,
}

impl OutputStreamWriter {
    #[inline]
    pub unsafe fn destroy(&self) { self.chunk.destroy(); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(stream: Ptr<OutputStream>) -> Self {
        let mut this = Self {
            stream,
            chunk_size: stream.dyn_get_chunk_size(),
            chunk: rt::room!(UniqueArray<i8>),
            chunk_pos: 0,
            aborted: false,
        };
        UniqueArray::new_for_overwrite(this.chunk.p(), this.chunk_size as usize);
        this.chunk_pos = 0;
        this.aborted = false;
        rt::dcheck!(this.chunk_size > 0);
        this
    }

    #[inline]
    pub unsafe fn aborted(&self) -> bool { self.aborted }

    #[inline]
    pub unsafe fn add_character(&self, c: i8) {
        rt::dcheck!(c != 0);
        rt::dcheck!(self.chunk_pos < self.chunk_size);
        *self
            .chunk
            .index({
                let v = self.chunk_pos;
                self.m().chunk_pos = v.wrapping_add(1);
                v
            } as usize)
            .m() = c;
        self.maybe_write_chunk();
    }

    #[inline]
    pub unsafe fn add_string(&self, mut s: Ptr<i8>) {
        let len: usize = rt::strlen(s);
        rt::dcheck!(MAX_INT as usize >= len);
        let s_end = s.add(len);
        while s < s_end {
            let s_chunk_size = self.chunk_size.wrapping_sub(self.chunk_pos).min(rt::ptr_diff(s_end, s) as i32);
            rt::dcheck!(s_chunk_size > 0);
            mem_copy(self.chunk.begin().offset(self.chunk_pos as isize).cast(), s.cast(), s_chunk_size as usize);
            s = s.offset(s_chunk_size as isize);
            self.m().chunk_pos = self.chunk_pos.wrapping_add(s_chunk_size);
            self.maybe_write_chunk();
        }
    }

    #[inline]
    pub unsafe fn add_number<T: Copy>(&self, n: T)
    where
        Ptr<i8>: ToChars<T>,
    {
        let result =
            <Ptr<i8> as ToChars<T>>::to_chars(self.chunk.begin().offset(self.chunk_pos as isize), self.chunk.end(), n);
        if result.ec == 0 {
            self.m().chunk_pos = rt::ptr_diff(result.ptr, self.chunk.begin()) as i32;
            self.maybe_write_chunk();
        } else {
            // Expected to be the only possible reason for `to_chars` to fail.
            check!(result.ec == errc_::VALUE_TOO_LARGE, c"result.ec == std::errc::value_too_large");
            // Write the current chunk and try again if we haven't already.
            check_with_msg!(self.chunk_pos > 0, c"Chunk size insufficient to serialize number");
            self.write_chunk();
            self.add_number(n);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn finalize(&self) {
        if self.aborted {
            return;
        }
        rt::dcheck!(self.chunk_pos < self.chunk_size);
        if self.chunk_pos != 0 {
            self.write_chunk();
        }
        // Writing the final chunk above may itself have been aborted by the
        // stream. v8::OutputStream guarantees that end_of_stream() is not called
        // once writing was aborted.
        if !self.aborted {
            self.stream.end_of_stream();
        }
    }

    #[inline]
    pub unsafe fn maybe_write_chunk(&self) {
        rt::dcheck!(self.chunk_pos <= self.chunk_size);
        if self.chunk_pos == self.chunk_size {
            self.write_chunk();
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn write_chunk(&self) {
        if self.aborted {
            return;
        }
        if matches!(self.stream.write_ascii_chunk(self.chunk.begin(), self.chunk_pos), WriteResult::Abort) {
            self.m().aborted = true;
        }
        self.m().chunk_pos = 0;
    }
}

impl rt::Destroy for OutputStreamWriter {
    #[inline(always)]
    unsafe fn destroy(this: *mut OutputStreamWriter) { OutputStreamWriter::destroy(&*this) }
}

pub trait ToChars<_Tp>: Sized {
    unsafe fn to_chars(__first: Ptr<i8>, __last: Ptr<i8>, __value: _Tp) -> to_chars_result;
}

pub unsafe fn write_u_char(w: Ptr<OutputStreamWriter>, u: u32) {
    w.add_string(c"\\u".p());
    w.add_character(*HEX_CHARS.p().cast::<i8>().offset(((u >> 12) & 0xF) as isize));
    w.add_character(*HEX_CHARS.p().cast::<i8>().offset(((u >> 8) & 0xF) as isize));
    w.add_character(*HEX_CHARS.p().cast::<i8>().offset(((u >> 4) & 0xF) as isize));
    w.add_character(*HEX_CHARS.p().cast::<i8>().offset((u & 0xF) as isize));
}

pub static HEX_CHARS: rt::Const<[i8; 17]> = rt::Const::new(rt::chars(b"0123456789ABCDEF"));

impl OutputStreamWriter {
    pub unsafe fn add_json_escaped_string(&self, mut s: Ptr<u8>) {
        self.add_character(b'"' as i8);
        while *s != 0 {
            match *s {
                8 => {
                    self.add_string(c"\\b".p());
                }
                12 => {
                    self.add_string(c"\\f".p());
                }
                b'\n' => {
                    self.add_string(c"\\n".p());
                }
                b'\r' => {
                    self.add_string(c"\\r".p());
                }
                b'\t' => {
                    self.add_string(c"\\t".p());
                }
                b'"' | b'\\' => {
                    self.add_character(92);
                    self.add_character(*s as i8);
                }
                _ => {
                    if *s > 31 && *s < 128 {
                        self.add_character(*s as i8);
                    } else if *s <= 31 {
                        // Special character with no dedicated literal.
                        write_u_char(self.p(), *s as u32);
                    } else {
                        // Convert UTF-8 into \u UTF-16 literal.
                        let mut length: usize = 1;
                        let mut cursor: usize = 0;
                        while length <= 4 && *s.add(length) != 0 {
                            length += 1;
                        }
                        let c = Utf8::calculate_value(s, length, cursor.p());
                        if c != Utf8::BAD_CHAR {
                            write_u_char(self.p(), c);
                            rt::dcheck!(cursor != 0);
                            s = s.add(cursor.wrapping_sub(1));
                        } else {
                            self.add_character(b'?' as i8);
                        }
                    }
                }
            }
            s = s.add(1);
        }
        self.add_character(b'"' as i8);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/profiler/output_stream_writer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
