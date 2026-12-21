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
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FileOutputStream {
    pub base: OutputStream,
    pub os: ofstream,
}

rt::derives!(FileOutputStream, base: OutputStream);

impl FileOutputStream {
    #[inline]
    pub unsafe fn construct(&self, filename: Ptr<i8>) {
        *self.p().cast::<OutputStream>().m() = OutputStream::new();
        self.m().vptr = Ptr::new(rt::table!(FILE_OUTPUT_STREAM_VTABLE));
        self.os.construct_with_c_str(filename, ios_base::OUT);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FILE_OUTPUT_STREAM_VTABLE));
        self.os.close();
        self.os.destroy();
        OutputStream::destroy(self);
    }

    #[inline]
    pub unsafe fn is_open(&self) -> bool { self.os.is_open() }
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
    unsafe fn destroy(this: *mut FileOutputStream) { FileOutputStream::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
pub static FILE_OUTPUT_STREAM_VTABLE: rt::Const<(rt::VTable<FileOutputStreamVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FileOutputStreamVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        end_of_stream: |p0| unsafe { (*p0).end_of_stream() },
        get_chunk_size: |p0| unsafe { Ptr::new(p0 as *mut OutputStream).get_chunk_size() },
        write_ascii_chunk: |p0, p1, p2| unsafe { (*p0).write_ascii_chunk(Ptr::new(p1), p2) as u32 },
        write_heap_stats_chunk: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut OutputStream).write_heap_stats_chunk(Ptr::new(p1), p2) as u32
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringOutputStream {
    pub base: OutputStream,
    pub os: stringstream,
}

rt::derives!(StringOutputStream, base: OutputStream);

impl StringOutputStream {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<OutputStream>().m() = OutputStream::new();
        self.m().vptr = Ptr::new(rt::table!(STRING_OUTPUT_STREAM_VTABLE));
        self.os.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(STRING_OUTPUT_STREAM_VTABLE));
        self.os.destroy();
        OutputStream::destroy(self);
    }

    #[inline]
    pub unsafe fn end_of_stream(&self) {}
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
    unsafe fn destroy(this: *mut StringOutputStream) { StringOutputStream::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
pub static STRING_OUTPUT_STREAM_VTABLE: rt::Const<(rt::VTable<StringOutputStreamVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StringOutputStreamVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            end_of_stream: |p0| unsafe { (*p0).end_of_stream() },
            get_chunk_size: |p0| unsafe { Ptr::new(p0 as *mut OutputStream).get_chunk_size() },
            write_ascii_chunk: |p0, p1, p2| unsafe { (*p0).write_ascii_chunk(Ptr::new(p1), p2) as u32 },
            write_heap_stats_chunk: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut OutputStream).write_heap_stats_chunk(Ptr::new(p1), p2) as u32
            },
        },
    },));

impl FileOutputStream {
    pub unsafe fn write_ascii_chunk(&self, data: Ptr<i8>, size: i32) -> WriteResult {
        self.os.p().cast::<ostream>().write(data, size as isize);
        WriteResult::Continue
    }

    pub unsafe fn end_of_stream(&self) { self.os.close(); }
}

impl StringOutputStream {
    pub unsafe fn write_ascii_chunk(&self, data: Ptr<i8>, size: i32) -> WriteResult {
        self.os.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().write(data, size as isize);
        WriteResult::Continue
    }

    pub unsafe fn str(&self, ret: Ptr<string>) { self.os.str(ret); }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/utils/output_stream.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
