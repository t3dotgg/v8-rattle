// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/output-stream.cc, src/utils/output-stream.h

use std::ptr;
use crate::include::v8_profiler::{HeapStatsUpdate, OutputStream, WriteResult};
use crate::lib::fstream::ofstream;
use crate::lib::ios::ios_base;
use crate::lib::ostream::ostream;
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FileOutputStream {
    pub base: OutputStream,
    pub os: ofstream,
}

impl FileOutputStream {
    #[inline]
    pub unsafe fn construct(this: *mut Self, filename: *const i8) {
        *(this as *mut OutputStream) = OutputStream::new();
        (*this).base.vptr = rt::table!(FILE_OUTPUT_STREAM_VTABLE);
        ofstream::construct_with_c_str(&raw mut (*this).os, filename, ios_base::OUT);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(FILE_OUTPUT_STREAM_VTABLE);
        ofstream::close(&raw mut (*this).os);
        ofstream::destroy(&raw mut (*this).os);
        OutputStream::destroy(this as *mut OutputStream);
    }

    #[inline]
    pub unsafe fn is_open(this: *const Self) -> bool { ofstream::is_open(&raw const (*this).os) }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FileOutputStreamVtable {
    pub destroy: unsafe fn(*mut FileOutputStream),
    pub delete: unsafe fn(*mut FileOutputStream),
    pub end_of_stream: unsafe fn(*mut FileOutputStream),
    pub get_chunk_size: unsafe fn(*mut FileOutputStream) -> i32,
    pub write_ascii_chunk: unsafe fn(*mut FileOutputStream, *mut i8, i32) -> u32,
    pub write_heap_stats_chunk: unsafe fn(*mut FileOutputStream, *mut HeapStatsUpdate, i32) -> u32,
}

impl rt::Destroy for FileOutputStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut FileOutputStream) { FileOutputStream::destroy(this) }
}

#[cfg(not(feature = "libv8.so"))]
pub static FILE_OUTPUT_STREAM_VTABLE: rt::Const<(rt::VTable<FileOutputStreamVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FileOutputStreamVtable {
        destroy: FileOutputStream::destroy,
        delete: |p0| unsafe {
            FileOutputStream::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        end_of_stream: FileOutputStream::end_of_stream,
        get_chunk_size: |p0| unsafe { OutputStream::get_chunk_size(p0 as *mut OutputStream) },
        write_ascii_chunk: |p0, p1, p2| unsafe { FileOutputStream::write_ascii_chunk(p0, p1, p2) as u32 },
        write_heap_stats_chunk: |p0, p1, p2| unsafe {
            OutputStream::write_heap_stats_chunk(p0 as *mut OutputStream, p1, p2) as u32
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringOutputStream {
    pub base: OutputStream,
    pub os: stringstream,
}

impl StringOutputStream {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut OutputStream) = OutputStream::new();
        (*this).base.vptr = rt::table!(STRING_OUTPUT_STREAM_VTABLE);
        stringstream::construct(&raw mut (*this).os);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(STRING_OUTPUT_STREAM_VTABLE);
        stringstream::destroy(&raw mut (*this).os);
        OutputStream::destroy(this as *mut OutputStream);
    }

    #[inline]
    pub unsafe fn end_of_stream(this: *mut Self) {}
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringOutputStreamVtable {
    pub destroy: unsafe fn(*mut StringOutputStream),
    pub delete: unsafe fn(*mut StringOutputStream),
    pub end_of_stream: unsafe fn(*mut StringOutputStream),
    pub get_chunk_size: unsafe fn(*mut StringOutputStream) -> i32,
    pub write_ascii_chunk: unsafe fn(*mut StringOutputStream, *mut i8, i32) -> u32,
    pub write_heap_stats_chunk: unsafe fn(*mut StringOutputStream, *mut HeapStatsUpdate, i32) -> u32,
}

impl rt::Destroy for StringOutputStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringOutputStream) { StringOutputStream::destroy(this) }
}

#[cfg(not(feature = "libv8.so"))]
pub static STRING_OUTPUT_STREAM_VTABLE: rt::Const<(rt::VTable<StringOutputStreamVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StringOutputStreamVtable {
            destroy: StringOutputStream::destroy,
            delete: |p0| unsafe {
                StringOutputStream::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            end_of_stream: StringOutputStream::end_of_stream,
            get_chunk_size: |p0| unsafe { OutputStream::get_chunk_size(p0 as *mut OutputStream) },
            write_ascii_chunk: |p0, p1, p2| unsafe { StringOutputStream::write_ascii_chunk(p0, p1, p2) as u32 },
            write_heap_stats_chunk: |p0, p1, p2| unsafe {
                OutputStream::write_heap_stats_chunk(p0 as *mut OutputStream, p1, p2) as u32
            },
        },
    },));

impl FileOutputStream {
    pub unsafe fn write_ascii_chunk(this: *mut Self, data: *mut i8, size: i32) -> WriteResult {
        ostream::write(&raw mut (*this).os as *mut ostream, data, size as isize);
        WriteResult::Continue
    }

    pub unsafe fn end_of_stream(this: *mut Self) { ofstream::close(&raw mut (*this).os); }
}

impl StringOutputStream {
    pub unsafe fn write_ascii_chunk(this: *mut Self, data: *mut i8, size: i32) -> WriteResult {
        ostream::write(
            (&raw mut (*this).os as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            data,
            size as isize,
        );
        WriteResult::Continue
    }

    pub unsafe fn str(ret: *mut string, this: *mut Self) { stringstream::str(ret, &raw const (*this).os); }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/utils/output_stream.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
