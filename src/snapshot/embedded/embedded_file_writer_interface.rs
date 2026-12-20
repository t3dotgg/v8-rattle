// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/embedded/embedded-file-writer-interface.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::lib::string::basic_string;
use crate::src::builtins::builtins::Builtins;

pub static DEFAULT_EMBEDDED_VARIANT: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"Default"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LabelInfo {
    pub offset: i32,
    pub name: basic_string<i8>,
}

impl LabelInfo {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).name); }
}

impl Destroy<(), (), (), 0, 0, 0> for LabelInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { LabelInfo::destroy(this) }
}

/// Detailed source-code information about builtins can only be obtained by
/// registration on the isolate during compilation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbeddedFileWriterInterface {
    pub vptr: *const rt::Table,
}

impl EmbeddedFileWriterInterface {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const EMBEDDED_FILE_WRITER_INTERFACE_VTABLE.0.0.slots as *const rt::Table }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbeddedFileWriterInterfaceVtable {
    pub lookup_or_add_externally_compiled_filename: unsafe fn(*mut EmbeddedFileWriterInterface, *const i8) -> i32,
    pub get_externally_compiled_filename: unsafe fn(*const EmbeddedFileWriterInterface, i32) -> *const i8,
    pub get_externally_compiled_filename_count: unsafe fn(*const EmbeddedFileWriterInterface) -> i32,
    pub prepare_builtin_source_position_map: unsafe fn(*mut EmbeddedFileWriterInterface, *mut Builtins),
}

pub static EMBEDDED_FILE_WRITER_INTERFACE_VTABLE: rt::Const<(rt::VTable<EmbeddedFileWriterInterfaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmbeddedFileWriterInterfaceVtable {
            lookup_or_add_externally_compiled_filename: |p0, p1| rt::pure_virtual(),
            get_externally_compiled_filename: |p0, p1| rt::pure_virtual(),
            get_externally_compiled_filename_count: |p0| rt::pure_virtual(),
            prepare_builtin_source_position_map: |p0, p1| rt::pure_virtual(),
        },
    },));
