// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/output-stream.cc, src/utils/output-stream.h
// What libv8.so has in another form than src/utils/output_stream.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FileOutputStreamVtable {
    pub destroy: unsafe extern "C" fn(*mut FileOutputStream),
    pub delete: unsafe extern "C" fn(*mut FileOutputStream),
    pub end_of_stream: unsafe extern "C" fn(*mut FileOutputStream),
    pub get_chunk_size: unsafe extern "C" fn(*mut FileOutputStream) -> i32,
    pub write_ascii_chunk: unsafe extern "C" fn(*mut FileOutputStream, *mut i8, i32) -> u32,
    pub write_heap_stats_chunk: unsafe extern "C" fn(*mut FileOutputStream, *mut HeapStatsUpdate, i32) -> u32,
}

unsafe extern "C" fn file_output_stream_vtable_destroy(p0: *mut FileOutputStream) { FileOutputStream::destroy(p0) }

unsafe extern "C" fn file_output_stream_vtable_delete(p0: *mut FileOutputStream) {
    FileOutputStream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn file_output_stream_vtable_end_of_stream(p0: *mut FileOutputStream) {
    FileOutputStream::end_of_stream(p0)
}

unsafe extern "C" fn file_output_stream_vtable_get_chunk_size(p0: *mut FileOutputStream) -> i32 {
    OutputStream::get_chunk_size(p0 as *mut OutputStream)
}

unsafe extern "C" fn file_output_stream_vtable_write_ascii_chunk(
    p0: *mut FileOutputStream,
    p1: *mut i8,
    p2: i32,
) -> u32 {
    FileOutputStream::write_ascii_chunk(p0, p1, p2) as u32
}

unsafe extern "C" fn file_output_stream_vtable_write_heap_stats_chunk(
    p0: *mut FileOutputStream,
    p1: *mut HeapStatsUpdate,
    p2: i32,
) -> u32 {
    OutputStream::write_heap_stats_chunk(p0 as *mut OutputStream, p1, p2) as u32
}

pub static FILE_OUTPUT_STREAM_VTABLE: rt::Const<(rt::VTable<FileOutputStreamVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FileOutputStreamVtable {
        destroy: file_output_stream_vtable_destroy,
        delete: file_output_stream_vtable_delete,
        end_of_stream: file_output_stream_vtable_end_of_stream,
        get_chunk_size: file_output_stream_vtable_get_chunk_size,
        write_ascii_chunk: file_output_stream_vtable_write_ascii_chunk,
        write_heap_stats_chunk: file_output_stream_vtable_write_heap_stats_chunk,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringOutputStreamVtable {
    pub destroy: unsafe extern "C" fn(*mut StringOutputStream),
    pub delete: unsafe extern "C" fn(*mut StringOutputStream),
    pub end_of_stream: unsafe extern "C" fn(*mut StringOutputStream),
    pub get_chunk_size: unsafe extern "C" fn(*mut StringOutputStream) -> i32,
    pub write_ascii_chunk: unsafe extern "C" fn(*mut StringOutputStream, *mut i8, i32) -> u32,
    pub write_heap_stats_chunk: unsafe extern "C" fn(*mut StringOutputStream, *mut HeapStatsUpdate, i32) -> u32,
}

unsafe extern "C" fn string_output_stream_vtable_destroy(p0: *mut StringOutputStream) {
    StringOutputStream::destroy(p0)
}

unsafe extern "C" fn string_output_stream_vtable_delete(p0: *mut StringOutputStream) {
    StringOutputStream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn string_output_stream_vtable_end_of_stream(p0: *mut StringOutputStream) {
    StringOutputStream::end_of_stream(p0)
}

unsafe extern "C" fn string_output_stream_vtable_get_chunk_size(p0: *mut StringOutputStream) -> i32 {
    OutputStream::get_chunk_size(p0 as *mut OutputStream)
}

unsafe extern "C" fn string_output_stream_vtable_write_ascii_chunk(
    p0: *mut StringOutputStream,
    p1: *mut i8,
    p2: i32,
) -> u32 {
    StringOutputStream::write_ascii_chunk(p0, p1, p2) as u32
}

unsafe extern "C" fn string_output_stream_vtable_write_heap_stats_chunk(
    p0: *mut StringOutputStream,
    p1: *mut HeapStatsUpdate,
    p2: i32,
) -> u32 {
    OutputStream::write_heap_stats_chunk(p0 as *mut OutputStream, p1, p2) as u32
}

pub static STRING_OUTPUT_STREAM_VTABLE: rt::Const<(rt::VTable<StringOutputStreamVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringOutputStreamVtable {
            destroy: string_output_stream_vtable_destroy,
            delete: string_output_stream_vtable_delete,
            end_of_stream: string_output_stream_vtable_end_of_stream,
            get_chunk_size: string_output_stream_vtable_get_chunk_size,
            write_ascii_chunk: string_output_stream_vtable_write_ascii_chunk,
            write_heap_stats_chunk: string_output_stream_vtable_write_heap_stats_chunk,
        },
    },));
