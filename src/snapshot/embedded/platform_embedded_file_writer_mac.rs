// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/embedded/platform-embedded-file-writer-mac.cc, src/snapshot/embedded/platform-embedded-file-writer-mac.h

use std::ptr;
use crate::lib::memory::{ConstructWithTargetArch, Delete};
use crate::src::common::globals::CODE_ALIGNMENT;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::snapshot::embedded::platform_embedded_file_writer_base::{
    DataDirective, EmbeddedTargetArch, EmbeddedTargetOs, PlatformEmbeddedFileWriterBase,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformEmbeddedFileWriterMac {
    pub base: PlatformEmbeddedFileWriterBase,
    pub target_arch: EmbeddedTargetArch,
    pub target_os: EmbeddedTargetOs,
}

impl PlatformEmbeddedFileWriterMac {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const PlatformEmbeddedFileWriterMacVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        PlatformEmbeddedFileWriterBase::destroy(this as *mut PlatformEmbeddedFileWriterBase);
    }
}

rt::forward!(PlatformEmbeddedFileWriterMac as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl PlatformEmbeddedFileWriterMac {
    #[inline]
    pub unsafe fn construct(this: *mut Self, target_arch: EmbeddedTargetArch, target_os: EmbeddedTargetOs) {
        *(this as *mut PlatformEmbeddedFileWriterBase) = PlatformEmbeddedFileWriterBase::new();
        (*this).base.vptr = rt::table!(PLATFORM_EMBEDDED_FILE_WRITER_MAC_VTABLE);
        (*this).target_arch = target_arch;
        (*this).target_os = target_os;
        rt::dcheck!(matches!((*this).target_os, EmbeddedTargetOs::Mac));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformEmbeddedFileWriterMacVtable {
    pub destroy: unsafe fn(*mut PlatformEmbeddedFileWriterMac),
    pub delete: unsafe fn(*mut PlatformEmbeddedFileWriterMac),
    pub section_text: unsafe fn(*mut PlatformEmbeddedFileWriterMac),
    pub section_ro_data: unsafe fn(*mut PlatformEmbeddedFileWriterMac),
    pub align_to_code_alignment: unsafe fn(*mut PlatformEmbeddedFileWriterMac),
    pub align_to_page_size_if_needed: unsafe fn(*mut PlatformEmbeddedFileWriterMac),
    pub align_to_data_alignment: unsafe fn(*mut PlatformEmbeddedFileWriterMac),
    pub declare_uint32: unsafe fn(*mut PlatformEmbeddedFileWriterMac, *const i8, u32),
    pub declare_symbol_global: unsafe fn(*mut PlatformEmbeddedFileWriterMac, *const i8),
    pub declare_label: unsafe fn(*mut PlatformEmbeddedFileWriterMac, *const i8),
    pub declare_label_prolog: unsafe fn(*mut PlatformEmbeddedFileWriterMac, *const i8),
    pub declare_label_epilogue: unsafe fn(*mut PlatformEmbeddedFileWriterMac),
    pub source_info: unsafe fn(*mut PlatformEmbeddedFileWriterMac, i32, *const i8, i32),
    pub declare_function_begin: unsafe fn(*mut PlatformEmbeddedFileWriterMac, *const i8, u32),
    pub declare_function_end: unsafe fn(*mut PlatformEmbeddedFileWriterMac, *const i8),
    pub hex_literal: unsafe fn(*mut PlatformEmbeddedFileWriterMac, usize) -> i32,
    pub comment: unsafe fn(*mut PlatformEmbeddedFileWriterMac, *const i8),
    pub newline: unsafe fn(*mut PlatformEmbeddedFileWriterMac),
    pub file_prologue: unsafe fn(*mut PlatformEmbeddedFileWriterMac),
    pub declare_external_filename: unsafe fn(*mut PlatformEmbeddedFileWriterMac, i32, *const i8),
    pub file_epilogue: unsafe fn(*mut PlatformEmbeddedFileWriterMac),
    pub indented_data_directive: unsafe fn(*mut PlatformEmbeddedFileWriterMac, u32) -> i32,
    pub byte_chunk_data_directive: unsafe fn(*const PlatformEmbeddedFileWriterMac) -> u32,
    pub write_byte_chunk: unsafe fn(*mut PlatformEmbeddedFileWriterMac, *const u8) -> i32,
    pub maybe_emit_unwind_data:
        unsafe fn(*mut PlatformEmbeddedFileWriterMac, *const i8, *const i8, *const EmbeddedData, *const rt::c_void),
}

pub static PLATFORM_EMBEDDED_FILE_WRITER_MAC_VTABLE: rt::Const<(rt::VTable<PlatformEmbeddedFileWriterMacVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PlatformEmbeddedFileWriterMacVtable {
            destroy: PlatformEmbeddedFileWriterMac::destroy,
            delete: |p0| unsafe {
                PlatformEmbeddedFileWriterMac::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            section_text: PlatformEmbeddedFileWriterMac::section_text,
            section_ro_data: PlatformEmbeddedFileWriterMac::section_ro_data,
            align_to_code_alignment: PlatformEmbeddedFileWriterMac::align_to_code_alignment,
            align_to_page_size_if_needed: PlatformEmbeddedFileWriterMac::align_to_page_size_if_needed,
            align_to_data_alignment: PlatformEmbeddedFileWriterMac::align_to_data_alignment,
            declare_uint32: PlatformEmbeddedFileWriterMac::declare_uint32,
            declare_symbol_global: PlatformEmbeddedFileWriterMac::declare_symbol_global,
            declare_label: PlatformEmbeddedFileWriterMac::declare_label,
            declare_label_prolog: |p0, p1| unsafe {
                PlatformEmbeddedFileWriterBase::declare_label_prolog(p0 as *mut PlatformEmbeddedFileWriterBase, p1)
            },
            declare_label_epilogue: |p0| unsafe {
                PlatformEmbeddedFileWriterBase::declare_label_epilogue(p0 as *mut PlatformEmbeddedFileWriterBase)
            },
            source_info: PlatformEmbeddedFileWriterMac::source_info,
            declare_function_begin: PlatformEmbeddedFileWriterMac::declare_function_begin,
            declare_function_end: PlatformEmbeddedFileWriterMac::declare_function_end,
            hex_literal: |p0, p1| unsafe {
                PlatformEmbeddedFileWriterBase::hex_literal(p0 as *mut PlatformEmbeddedFileWriterBase, p1)
            },
            comment: PlatformEmbeddedFileWriterMac::comment,
            newline: |p0| unsafe { PlatformEmbeddedFileWriterBase::newline(p0 as *mut PlatformEmbeddedFileWriterBase) },
            file_prologue: PlatformEmbeddedFileWriterMac::file_prologue,
            declare_external_filename: PlatformEmbeddedFileWriterMac::declare_external_filename,
            file_epilogue: PlatformEmbeddedFileWriterMac::file_epilogue,
            indented_data_directive: |p0, p1| unsafe {
                PlatformEmbeddedFileWriterMac::indented_data_directive(p0, DataDirective::from_raw(p1))
            },
            byte_chunk_data_directive: |p0| unsafe {
                PlatformEmbeddedFileWriterBase::byte_chunk_data_directive(p0 as *const PlatformEmbeddedFileWriterBase)
                    as u32
            },
            write_byte_chunk: |p0, p1| unsafe {
                PlatformEmbeddedFileWriterBase::write_byte_chunk(p0 as *mut PlatformEmbeddedFileWriterBase, p1)
            },
            maybe_emit_unwind_data: |p0, p1, p2, p3, p4| unsafe {
                PlatformEmbeddedFileWriterBase::maybe_emit_unwind_data(
                    p0 as *mut PlatformEmbeddedFileWriterBase,
                    p1,
                    p2,
                    p3,
                    p4,
                )
            },
        },
    },));

rt::forward!(PlatformEmbeddedFileWriterMac as ConstructWithTargetArch: construct(this: *mut Self, target_arch: EmbeddedTargetArch, target_os: EmbeddedTargetOs) = Self::construct);

pub unsafe fn directive_as_string(directive: DataDirective) -> *const i8 {
    match directive {
        DataDirective::Byte => c".byte".as_ptr(),
        DataDirective::Long => c".long".as_ptr(),
        DataDirective::Quad => c".quad".as_ptr(),
        DataDirective::Octa => c".octa".as_ptr(),
    }
}

impl PlatformEmbeddedFileWriterMac {
    pub unsafe fn section_text(this: *mut Self) { rt::fprintf((*this).base.fp, c".text\n".as_ptr(), rt::va!()); }

    pub unsafe fn section_ro_data(this: *mut Self) {
        rt::fprintf((*this).base.fp, c".const_data\n".as_ptr(), rt::va!());
    }

    pub unsafe fn declare_uint32(this: *mut Self, name: *const i8, value: u32) {
        Self::declare_symbol_global(this, name);
        Self::declare_label(this, name);
        Self::indented_data_directive(this, DataDirective::Long);
        rt::fprintf((*this).base.fp, c"%d".as_ptr(), rt::va!(value));
        PlatformEmbeddedFileWriterBase::newline(this as *mut PlatformEmbeddedFileWriterBase);
    }

    pub unsafe fn declare_symbol_global(this: *mut Self, name: *const i8) {
        // TODO(jgruber): Investigate switching to .globl. Using .private_extern
        // prevents something along the compilation chain from messing with the
        // embedded blob. Using .global here causes embedded blob hash verification
        // failures at runtime.
        rt::fprintf((*this).base.fp, c".private_extern _%s\n".as_ptr(), rt::va!(name));
    }

    pub unsafe fn align_to_code_alignment(this: *mut Self) {
        rt::fprintf((*this).base.fp, c".balign %d\n".as_ptr(), rt::va!(CODE_ALIGNMENT as i32));
    }

    pub unsafe fn align_to_page_size_if_needed(this: *mut Self) {}

    pub unsafe fn align_to_data_alignment(this: *mut Self) {
        const { assert!(8 >= InstructionStream::METADATA_ALIGNMENT) };
        rt::fprintf((*this).base.fp, c".balign 8\n".as_ptr(), rt::va!());
    }

    pub unsafe fn comment(this: *mut Self, string: *const i8) {
        rt::fprintf((*this).base.fp, c"// %s\n".as_ptr(), rt::va!(string));
    }

    pub unsafe fn declare_label(this: *mut Self, name: *const i8) {
        rt::fprintf((*this).base.fp, c"_%s:\n".as_ptr(), rt::va!(name));
    }

    pub unsafe fn source_info(this: *mut Self, fileid: i32, filename: *const i8, line: i32) {
        rt::fprintf((*this).base.fp, c".loc %d %d\n".as_ptr(), rt::va!(fileid, line));
    }

    /// TODO(mmarchini): investigate emitting size annotations for OS X
    pub unsafe fn declare_function_begin(this: *mut Self, name: *const i8, size: u32) {
        Self::declare_label(this, name);
        // TODO(mvstanton): Investigate the proper incantations to mark the label as
        // a function on OSX.
    }

    pub unsafe fn declare_function_end(this: *mut Self, name: *const i8) {}

    pub unsafe fn file_prologue(this: *mut Self) {}

    pub unsafe fn declare_external_filename(this: *mut Self, fileid: i32, filename: *const i8) {
        rt::fprintf((*this).base.fp, c".file %d \"%s\"\n".as_ptr(), rt::va!(fileid, filename));
    }

    pub unsafe fn file_epilogue(this: *mut Self) {}

    pub unsafe fn indented_data_directive(this: *mut Self, directive: DataDirective) -> i32 {
        rt::fprintf((*this).base.fp, c"  %s ".as_ptr(), rt::va!(directive_as_string(directive)))
    }
}
