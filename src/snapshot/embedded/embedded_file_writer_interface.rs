// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/embedded/embedded-file-writer-interface.h

use crate::lib::string::basic_string;
use crate::src::builtins::builtins::Builtins;

pub static kDefaultEmbeddedVariant: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"Default"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LabelInfo {
    pub offset: i32,
    pub name: basic_string<i8>,
}

impl LabelInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).name); }
}

/// Detailed source-code information about builtins can only be obtained by
/// registration on the isolate during compilation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbeddedFileWriterInterface_vtable {
    pub LookupOrAddExternallyCompiledFilename: unsafe fn(*mut EmbeddedFileWriterInterface, *const i8) -> i32,
    pub GetExternallyCompiledFilename: unsafe fn(*const EmbeddedFileWriterInterface, i32) -> *const i8,
    pub GetExternallyCompiledFilenameCount: unsafe fn(*const EmbeddedFileWriterInterface) -> i32,
    pub PrepareBuiltinSourcePositionMap: unsafe fn(*mut EmbeddedFileWriterInterface, *mut Builtins),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbeddedFileWriterInterface {
    pub vptr: *const rt::Table,
}

pub static EmbeddedFileWriterInterface_VTABLE: rt::Const<(rt::VTable<EmbeddedFileWriterInterface_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmbeddedFileWriterInterface_vtable {
            LookupOrAddExternallyCompiledFilename: |p0, p1| rt::pure_virtual(),
            GetExternallyCompiledFilename: |p0, p1| rt::pure_virtual(),
            GetExternallyCompiledFilenameCount: |p0| rt::pure_virtual(),
            PrepareBuiltinSourcePositionMap: |p0, p1| rt::pure_virtual(),
        },
    },));

impl EmbeddedFileWriterInterface {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const EmbeddedFileWriterInterface_VTABLE.0.0.slots as *const rt::Table }
    }
}
