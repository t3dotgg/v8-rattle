// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/embedded/platform-embedded-file-writer-aix.cc, src/snapshot/embedded/platform-embedded-file-writer-aix.h

use std::ptr;
use crate::lib::memory::{ConstructWithTargetArch, Delete};
use crate::src::base::logging::unreachable;
use crate::src::common::globals::CODE_ALIGNMENT_BITS;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::snapshot::embedded::platform_embedded_file_writer_base::{
    DataDirective, EmbeddedTargetArch, EmbeddedTargetOs, PlatformEmbeddedFileWriterBase,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformEmbeddedFileWriterAIX {
    pub base: PlatformEmbeddedFileWriterBase,
    pub target_arch: EmbeddedTargetArch,
    pub target_os: EmbeddedTargetOs,
}

impl PlatformEmbeddedFileWriterAIX {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const PlatformEmbeddedFileWriterAIXVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        PlatformEmbeddedFileWriterBase::destroy(this as *mut PlatformEmbeddedFileWriterBase);
    }
}

rt::forward!(PlatformEmbeddedFileWriterAIX as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl PlatformEmbeddedFileWriterAIX {
    #[inline]
    pub unsafe fn construct(this: *mut Self, target_arch: EmbeddedTargetArch, target_os: EmbeddedTargetOs) {
        *(this as *mut PlatformEmbeddedFileWriterBase) = PlatformEmbeddedFileWriterBase::new();
        (*this).base.vptr = rt::table!(PLATFORM_EMBEDDED_FILE_WRITER_AIX_VTABLE);
        (*this).target_arch = target_arch;
        (*this).target_os = target_os;
        rt::dcheck!(matches!((*this).target_os, EmbeddedTargetOs::AIX));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformEmbeddedFileWriterAIXVtable {
    pub destroy: unsafe fn(*mut PlatformEmbeddedFileWriterAIX),
    pub delete: unsafe fn(*mut PlatformEmbeddedFileWriterAIX),
    pub section_text: unsafe fn(*mut PlatformEmbeddedFileWriterAIX),
    pub section_ro_data: unsafe fn(*mut PlatformEmbeddedFileWriterAIX),
    pub align_to_code_alignment: unsafe fn(*mut PlatformEmbeddedFileWriterAIX),
    pub align_to_page_size_if_needed: unsafe fn(*mut PlatformEmbeddedFileWriterAIX),
    pub align_to_data_alignment: unsafe fn(*mut PlatformEmbeddedFileWriterAIX),
    pub declare_uint32: unsafe fn(*mut PlatformEmbeddedFileWriterAIX, *const i8, u32),
    pub declare_symbol_global: unsafe fn(*mut PlatformEmbeddedFileWriterAIX, *const i8),
    pub declare_label: unsafe fn(*mut PlatformEmbeddedFileWriterAIX, *const i8),
    pub declare_label_prolog: unsafe fn(*mut PlatformEmbeddedFileWriterAIX, *const i8),
    pub declare_label_epilogue: unsafe fn(*mut PlatformEmbeddedFileWriterAIX),
    pub source_info: unsafe fn(*mut PlatformEmbeddedFileWriterAIX, i32, *const i8, i32),
    pub declare_function_begin: unsafe fn(*mut PlatformEmbeddedFileWriterAIX, *const i8, u32),
    pub declare_function_end: unsafe fn(*mut PlatformEmbeddedFileWriterAIX, *const i8),
    pub hex_literal: unsafe fn(*mut PlatformEmbeddedFileWriterAIX, usize) -> i32,
    pub comment: unsafe fn(*mut PlatformEmbeddedFileWriterAIX, *const i8),
    pub newline: unsafe fn(*mut PlatformEmbeddedFileWriterAIX),
    pub file_prologue: unsafe fn(*mut PlatformEmbeddedFileWriterAIX),
    pub declare_external_filename: unsafe fn(*mut PlatformEmbeddedFileWriterAIX, i32, *const i8),
    pub file_epilogue: unsafe fn(*mut PlatformEmbeddedFileWriterAIX),
    pub indented_data_directive: unsafe fn(*mut PlatformEmbeddedFileWriterAIX, u32) -> i32,
    pub byte_chunk_data_directive: unsafe fn(*const PlatformEmbeddedFileWriterAIX) -> u32,
    pub write_byte_chunk: unsafe fn(*mut PlatformEmbeddedFileWriterAIX, *const u8) -> i32,
    pub maybe_emit_unwind_data:
        unsafe fn(*mut PlatformEmbeddedFileWriterAIX, *const i8, *const i8, *const EmbeddedData, *const rt::c_void),
}

pub static PLATFORM_EMBEDDED_FILE_WRITER_AIX_VTABLE: rt::Const<(rt::VTable<PlatformEmbeddedFileWriterAIXVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PlatformEmbeddedFileWriterAIXVtable {
            destroy: PlatformEmbeddedFileWriterAIX::destroy,
            delete: |p0| unsafe {
                PlatformEmbeddedFileWriterAIX::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            section_text: PlatformEmbeddedFileWriterAIX::section_text,
            section_ro_data: PlatformEmbeddedFileWriterAIX::section_ro_data,
            align_to_code_alignment: PlatformEmbeddedFileWriterAIX::align_to_code_alignment,
            align_to_page_size_if_needed: |p0| unsafe {
                PlatformEmbeddedFileWriterBase::align_to_page_size_if_needed(p0 as *mut PlatformEmbeddedFileWriterBase)
            },
            align_to_data_alignment: PlatformEmbeddedFileWriterAIX::align_to_data_alignment,
            declare_uint32: PlatformEmbeddedFileWriterAIX::declare_uint32,
            declare_symbol_global: PlatformEmbeddedFileWriterAIX::declare_symbol_global,
            declare_label: PlatformEmbeddedFileWriterAIX::declare_label,
            declare_label_prolog: |p0, p1| unsafe {
                PlatformEmbeddedFileWriterBase::declare_label_prolog(p0 as *mut PlatformEmbeddedFileWriterBase, p1)
            },
            declare_label_epilogue: |p0| unsafe {
                PlatformEmbeddedFileWriterBase::declare_label_epilogue(p0 as *mut PlatformEmbeddedFileWriterBase)
            },
            source_info: PlatformEmbeddedFileWriterAIX::source_info,
            declare_function_begin: PlatformEmbeddedFileWriterAIX::declare_function_begin,
            declare_function_end: PlatformEmbeddedFileWriterAIX::declare_function_end,
            hex_literal: |p0, p1| unsafe {
                PlatformEmbeddedFileWriterBase::hex_literal(p0 as *mut PlatformEmbeddedFileWriterBase, p1)
            },
            comment: PlatformEmbeddedFileWriterAIX::comment,
            newline: |p0| unsafe { PlatformEmbeddedFileWriterBase::newline(p0 as *mut PlatformEmbeddedFileWriterBase) },
            file_prologue: PlatformEmbeddedFileWriterAIX::file_prologue,
            declare_external_filename: PlatformEmbeddedFileWriterAIX::declare_external_filename,
            file_epilogue: PlatformEmbeddedFileWriterAIX::file_epilogue,
            indented_data_directive: |p0, p1| unsafe {
                PlatformEmbeddedFileWriterAIX::indented_data_directive(p0, DataDirective::from_raw(p1))
            },
            byte_chunk_data_directive: |p0| unsafe {
                PlatformEmbeddedFileWriterAIX::byte_chunk_data_directive(p0) as u32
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

rt::forward!(PlatformEmbeddedFileWriterAIX as ConstructWithTargetArch: construct(this: *mut Self, target_arch: EmbeddedTargetArch, target_os: EmbeddedTargetOs) = Self::construct);

pub unsafe fn directive_as_string(directive: DataDirective) -> *const i8 {
    match directive {
        DataDirective::Byte => c".byte".as_ptr(),
        DataDirective::Long => c".long".as_ptr(),
        DataDirective::Quad => c".llong".as_ptr(),
        _ => unreachable!(),
    }
}

impl PlatformEmbeddedFileWriterAIX {
    pub unsafe fn section_text(this: *mut Self) {
        rt::fprintf((*this).base.fp, c".csect [GL], 6\n".as_ptr(), rt::va!());
    }

    pub unsafe fn section_ro_data(this: *mut Self) {
        rt::fprintf((*this).base.fp, c".csect[RO]\n".as_ptr(), rt::va!());
    }

    pub unsafe fn declare_uint32(this: *mut Self, name: *const i8, value: u32) {
        Self::declare_symbol_global(this, name);
        rt::fprintf((*this).base.fp, c".align 2\n".as_ptr(), rt::va!());
        rt::fprintf((*this).base.fp, c"%s:\n".as_ptr(), rt::va!(name));
        Self::indented_data_directive(this, DataDirective::Long);
        rt::fprintf((*this).base.fp, c"%d\n".as_ptr(), rt::va!(value));
        PlatformEmbeddedFileWriterBase::newline(this as *mut PlatformEmbeddedFileWriterBase);
    }

    pub unsafe fn declare_symbol_global(this: *mut Self, name: *const i8) {
        // These symbols are not visible outside of the final binary, this allows for
        // reduced binary size, and less work for the dynamic linker.
        rt::fprintf((*this).base.fp, c".globl %s, hidden\n".as_ptr(), rt::va!(name));
    }

    pub unsafe fn align_to_code_alignment(this: *mut Self) {
        rt::fprintf((*this).base.fp, c".align %d\n".as_ptr(), rt::va!(CODE_ALIGNMENT_BITS));
    }

    pub unsafe fn align_to_data_alignment(this: *mut Self) {
        const { assert!(1 << 3 >= InstructionStream::METADATA_ALIGNMENT) };
        rt::fprintf((*this).base.fp, c".align 3\n".as_ptr(), rt::va!());
    }

    pub unsafe fn comment(this: *mut Self, string: *const i8) {
        rt::fprintf((*this).base.fp, c"// %s\n".as_ptr(), rt::va!(string));
    }

    pub unsafe fn declare_label(this: *mut Self, name: *const i8) {
        // .global is required on AIX, if the label is used/referenced in another file
        // later to be linked.
        rt::fprintf((*this).base.fp, c".globl %s\n".as_ptr(), rt::va!(name));
        rt::fprintf((*this).base.fp, c"%s:\n".as_ptr(), rt::va!(name));
    }

    pub unsafe fn source_info(this: *mut Self, fileid: i32, filename: *const i8, line: i32) {
        rt::fprintf((*this).base.fp, c".xline %d, \"%s\"\n".as_ptr(), rt::va!(line, filename));
    }

    /// TODO(mmarchini): investigate emitting size annotations for AIX
    pub unsafe fn declare_function_begin(this: *mut Self, name: *const i8, size: u32) {
        PlatformEmbeddedFileWriterBase::newline(this as *mut PlatformEmbeddedFileWriterBase);
        rt::fprintf((*this).base.fp, c".csect %s[DS]\n".as_ptr(), rt::va!(name)); // function descriptor
        rt::fprintf((*this).base.fp, c"%s:\n".as_ptr(), rt::va!(name));
        rt::fprintf((*this).base.fp, c".llong .%s, 0, 0\n".as_ptr(), rt::va!(name));
        Self::section_text(this);
        rt::fprintf((*this).base.fp, c".%s:\n".as_ptr(), rt::va!(name));
    }

    pub unsafe fn declare_function_end(this: *mut Self, name: *const i8) {}

    pub unsafe fn file_prologue(this: *mut Self) {}

    pub unsafe fn declare_external_filename(this: *mut Self, fileid: i32, filename: *const i8) {
        // File name cannot be declared with an identifier on AIX.
        // We use the source_info method to emit debug info in
        // .xline <line-number> <file-name> format.
    }

    pub unsafe fn file_epilogue(this: *mut Self) {}

    pub unsafe fn indented_data_directive(this: *mut Self, directive: DataDirective) -> i32 {
        rt::fprintf((*this).base.fp, c"  %s ".as_ptr(), rt::va!(directive_as_string(directive)))
    }

    pub unsafe fn byte_chunk_data_directive(this: *const Self) -> DataDirective {
        // PPC uses a fixed 4 byte instruction set, using .long
        // to prevent any unnecessary padding.
        DataDirective::Long
    }
}
