// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/output-stream.cc, src/utils/output-stream.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::include::v8_profiler::{HeapStatsUpdate, OutputStream, OutputStream_WriteResult};
use crate::lib::fstream::ofstream;
use crate::lib::ios::ios_base;
use crate::lib::sstream::stringstream;
use crate::lib::string::basic_string;
use rt::offset_of;

impl FileOutputStream {
    pub unsafe fn WriteAsciiChunk(this: *mut Self, data: *mut i8, size: i32) -> OutputStream_WriteResult {
        ostream::write(&raw mut (*this).os_ as *mut ostream, data, size as isize);
        OutputStream::kContinue
    }

    pub unsafe fn EndOfStream(this: *mut Self) { ofstream::close(&raw mut (*this).os_); }
}

impl StringOutputStream {
    pub unsafe fn WriteAsciiChunk(this: *mut Self, data: *mut i8, size: i32) -> OutputStream_WriteResult {
        ostream::write(
            (&raw mut (*this).os_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            data,
            size as isize,
        );
        OutputStream::kContinue
    }

    pub unsafe fn str_(ret: *mut basic_string<i8>, this: *mut Self) {
        stringstream::str__const(ret, &raw const (*this).os_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FileOutputStream {
    pub base: OutputStream,
    pub os_: ofstream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FileOutputStream_vtable {
    pub destroy: unsafe fn(*mut FileOutputStream),
    pub delete: unsafe fn(*mut FileOutputStream),
    pub EndOfStream: unsafe fn(*mut FileOutputStream),
    pub GetChunkSize: unsafe fn(*mut FileOutputStream) -> i32,
    pub WriteAsciiChunk: unsafe fn(*mut FileOutputStream, *mut i8, i32) -> OutputStream_WriteResult,
    pub WriteHeapStatsChunk: unsafe fn(*mut FileOutputStream, *mut HeapStatsUpdate, i32) -> OutputStream_WriteResult,
}

impl rt::Destroy for FileOutputStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut FileOutputStream) { FileOutputStream::dtor(this) }
}

pub static FileOutputStream_VTABLE: rt::Const<(rt::VTable<FileOutputStream_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FileOutputStream_vtable {
        destroy: FileOutputStream::dtor,
        delete: |p0| unsafe {
            FileOutputStream::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        EndOfStream: FileOutputStream::EndOfStream,
        GetChunkSize: |p0| unsafe { OutputStream::GetChunkSize(p0 as *mut OutputStream) },
        WriteAsciiChunk: FileOutputStream::WriteAsciiChunk,
        WriteHeapStatsChunk: |p0, p1, p2| unsafe { OutputStream::WriteHeapStatsChunk(p0 as *mut OutputStream, p1, p2) },
    },
},));

impl FileOutputStream {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, filename: *const i8) {
        *(this as *mut OutputStream) = OutputStream::new();
        (*this).base.vptr = &raw const FileOutputStream_VTABLE.0.0.slots as *const rt::Table;
        ofstream::ctor_i8_ptr(&raw mut (*this).os_, filename, ios_base::out);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const FileOutputStream_VTABLE.0.0.slots as *const rt::Table;
        ofstream::close(&raw mut (*this).os_);
        ofstream::dtor(&raw mut (*this).os_);
        OutputStream::dtor(this as *mut OutputStream);
    }

    #[inline]
    pub unsafe fn IsOpen(this: *const Self) -> bool { ofstream::is_open(&raw const (*this).os_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringOutputStream {
    pub base: OutputStream,
    pub os_: stringstream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringOutputStream_vtable {
    pub destroy: unsafe fn(*mut StringOutputStream),
    pub delete: unsafe fn(*mut StringOutputStream),
    pub EndOfStream: unsafe fn(*mut StringOutputStream),
    pub GetChunkSize: unsafe fn(*mut StringOutputStream) -> i32,
    pub WriteAsciiChunk: unsafe fn(*mut StringOutputStream, *mut i8, i32) -> OutputStream_WriteResult,
    pub WriteHeapStatsChunk: unsafe fn(*mut StringOutputStream, *mut HeapStatsUpdate, i32) -> OutputStream_WriteResult,
}

impl rt::Destroy for StringOutputStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringOutputStream) { StringOutputStream::dtor(this) }
}

pub static StringOutputStream_VTABLE: rt::Const<(rt::VTable<StringOutputStream_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringOutputStream_vtable {
            destroy: StringOutputStream::dtor,
            delete: |p0| unsafe {
                StringOutputStream::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            EndOfStream: StringOutputStream::EndOfStream,
            GetChunkSize: |p0| unsafe { OutputStream::GetChunkSize(p0 as *mut OutputStream) },
            WriteAsciiChunk: StringOutputStream::WriteAsciiChunk,
            WriteHeapStatsChunk: |p0, p1, p2| unsafe {
                OutputStream::WriteHeapStatsChunk(p0 as *mut OutputStream, p1, p2)
            },
        },
    },));

impl StringOutputStream {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut OutputStream) = OutputStream::new();
        (*this).base.vptr = &raw const StringOutputStream_VTABLE.0.0.slots as *const rt::Table;
        stringstream::ctor(&raw mut (*this).os_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const StringOutputStream_VTABLE.0.0.slots as *const rt::Table;
        stringstream::dtor(&raw mut (*this).os_);
        OutputStream::dtor(this as *mut OutputStream);
    }

    #[inline]
    pub unsafe fn EndOfStream(this: *mut Self) {}
}
