// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/embedded/embedded-file-writer-interface.h

use std::ptr;
use crate::lib::string::string;
use crate::src::builtins::builtins::Builtins;
use rt::{Place as _, Ptr, Text as _};

pub static DEFAULT_EMBEDDED_VARIANT: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"Default"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LabelInfo {
    pub offset: i32,
    pub name: string,
}

impl LabelInfo {
    #[inline]
    pub unsafe fn destroy(&self) { self.name.destroy(); }
}

/// Detailed source-code information about builtins can only be obtained by
/// registration on the isolate during compilation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbeddedFileWriterInterface {
    pub vptr: Ptr<rt::Table>,
}

impl EmbeddedFileWriterInterface {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(EMBEDDED_FILE_WRITER_INTERFACE_VTABLE)) } }

    /// We maintain a database of filenames to synthetic IDs.
    #[inline(always)]
    pub unsafe fn lookup_or_add_externally_compiled_filename(&self, filename: Ptr<i8>) -> i32 {
        ((*self.p().cast::<Ptr<EmbeddedFileWriterInterfaceVtable>>()).lookup_or_add_externally_compiled_filename)(
            self.p().raw(),
            filename.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn get_externally_compiled_filename(&self, index: i32) -> Ptr<i8> {
        Ptr::new(((*self.p().cast::<Ptr<EmbeddedFileWriterInterfaceVtable>>()).get_externally_compiled_filename)(
            self.p().raw(),
            index,
        ))
    }

    #[inline(always)]
    pub unsafe fn get_externally_compiled_filename_count(&self) -> i32 {
        ((*self.p().cast::<Ptr<EmbeddedFileWriterInterfaceVtable>>()).get_externally_compiled_filename_count)(
            self.p().raw(),
        )
    }

    /// The isolate will call the method below just prior to replacing the
    /// compiled builtin InstructionStream objects with trampolines.
    #[inline(always)]
    pub unsafe fn prepare_builtin_source_position_map(&self, builtins: Ptr<Builtins>) {
        ((*self.p().cast::<Ptr<EmbeddedFileWriterInterfaceVtable>>()).prepare_builtin_source_position_map)(
            self.p().raw(),
            builtins.raw(),
        )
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
        type_info: ptr::null(),
        slots: EmbeddedFileWriterInterfaceVtable {
            lookup_or_add_externally_compiled_filename: |p0, p1| rt::pure_virtual(),
            get_externally_compiled_filename: |p0, p1| rt::pure_virtual(),
            get_externally_compiled_filename_count: |p0| rt::pure_virtual(),
            prepare_builtin_source_position_map: |p0, p1| rt::pure_virtual(),
        },
    },));
