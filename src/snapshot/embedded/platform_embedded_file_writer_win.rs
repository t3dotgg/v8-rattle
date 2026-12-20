// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/embedded/platform-embedded-file-writer-win.cc, src/snapshot/embedded/platform-embedded-file-writer-win.h

use std::ptr;
use crate::lib::memory::{ConstructWithTargetArch, Delete};
use crate::src::common::globals::CODE_ALIGNMENT;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::snapshot::embedded::platform_embedded_file_writer_base::{
    DataDirective, EmbeddedTargetArch, EmbeddedTargetOs, PlatformEmbeddedFileWriterBase,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformEmbeddedFileWriterWin {
    pub base: PlatformEmbeddedFileWriterBase,
    pub target_arch: EmbeddedTargetArch,
    pub target_os: EmbeddedTargetOs,
}

impl PlatformEmbeddedFileWriterWin {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const PlatformEmbeddedFileWriterWinVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        PlatformEmbeddedFileWriterBase::destroy(this as *mut PlatformEmbeddedFileWriterBase);
    }
}

rt::forward!(PlatformEmbeddedFileWriterWin as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl PlatformEmbeddedFileWriterWin {
    #[inline]
    pub unsafe fn construct(this: *mut Self, target_arch: EmbeddedTargetArch, target_os: EmbeddedTargetOs) {
        *(this as *mut PlatformEmbeddedFileWriterBase) = PlatformEmbeddedFileWriterBase::new();
        (*this).base.vptr = rt::table!(PLATFORM_EMBEDDED_FILE_WRITER_WIN_VTABLE);
        (*this).target_arch = target_arch;
        (*this).target_os = target_os;
        rt::dcheck!(matches!((*this).target_os, EmbeddedTargetOs::Win));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformEmbeddedFileWriterWinVtable {
    pub destroy: unsafe fn(*mut PlatformEmbeddedFileWriterWin),
    pub delete: unsafe fn(*mut PlatformEmbeddedFileWriterWin),
    pub section_text: unsafe fn(*mut PlatformEmbeddedFileWriterWin),
    pub section_ro_data: unsafe fn(*mut PlatformEmbeddedFileWriterWin),
    pub align_to_code_alignment: unsafe fn(*mut PlatformEmbeddedFileWriterWin),
    pub align_to_page_size_if_needed: unsafe fn(*mut PlatformEmbeddedFileWriterWin),
    pub align_to_data_alignment: unsafe fn(*mut PlatformEmbeddedFileWriterWin),
    pub declare_uint32: unsafe fn(*mut PlatformEmbeddedFileWriterWin, *const i8, u32),
    pub declare_symbol_global: unsafe fn(*mut PlatformEmbeddedFileWriterWin, *const i8),
    pub declare_label: unsafe fn(*mut PlatformEmbeddedFileWriterWin, *const i8),
    pub declare_label_prolog: unsafe fn(*mut PlatformEmbeddedFileWriterWin, *const i8),
    pub declare_label_epilogue: unsafe fn(*mut PlatformEmbeddedFileWriterWin),
    pub source_info: unsafe fn(*mut PlatformEmbeddedFileWriterWin, i32, *const i8, i32),
    pub declare_function_begin: unsafe fn(*mut PlatformEmbeddedFileWriterWin, *const i8, u32),
    pub declare_function_end: unsafe fn(*mut PlatformEmbeddedFileWriterWin, *const i8),
    pub hex_literal: unsafe fn(*mut PlatformEmbeddedFileWriterWin, usize) -> i32,
    pub comment: unsafe fn(*mut PlatformEmbeddedFileWriterWin, *const i8),
    pub newline: unsafe fn(*mut PlatformEmbeddedFileWriterWin),
    pub file_prologue: unsafe fn(*mut PlatformEmbeddedFileWriterWin),
    pub declare_external_filename: unsafe fn(*mut PlatformEmbeddedFileWriterWin, i32, *const i8),
    pub file_epilogue: unsafe fn(*mut PlatformEmbeddedFileWriterWin),
    pub indented_data_directive: unsafe fn(*mut PlatformEmbeddedFileWriterWin, u32) -> i32,
    pub byte_chunk_data_directive: unsafe fn(*const PlatformEmbeddedFileWriterWin) -> u32,
    pub write_byte_chunk: unsafe fn(*mut PlatformEmbeddedFileWriterWin, *const u8) -> i32,
    pub maybe_emit_unwind_data:
        unsafe fn(*mut PlatformEmbeddedFileWriterWin, *const i8, *const i8, *const EmbeddedData, *const rt::c_void),
}

pub static PLATFORM_EMBEDDED_FILE_WRITER_WIN_VTABLE: rt::Const<(rt::VTable<PlatformEmbeddedFileWriterWinVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PlatformEmbeddedFileWriterWinVtable {
            destroy: PlatformEmbeddedFileWriterWin::destroy,
            delete: |p0| unsafe {
                PlatformEmbeddedFileWriterWin::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            section_text: PlatformEmbeddedFileWriterWin::section_text,
            section_ro_data: PlatformEmbeddedFileWriterWin::section_ro_data,
            align_to_code_alignment: PlatformEmbeddedFileWriterWin::align_to_code_alignment,
            align_to_page_size_if_needed: |p0| unsafe {
                PlatformEmbeddedFileWriterBase::align_to_page_size_if_needed(p0 as *mut PlatformEmbeddedFileWriterBase)
            },
            align_to_data_alignment: PlatformEmbeddedFileWriterWin::align_to_data_alignment,
            declare_uint32: PlatformEmbeddedFileWriterWin::declare_uint32,
            declare_symbol_global: PlatformEmbeddedFileWriterWin::declare_symbol_global,
            declare_label: PlatformEmbeddedFileWriterWin::declare_label,
            declare_label_prolog: |p0, p1| unsafe {
                PlatformEmbeddedFileWriterBase::declare_label_prolog(p0 as *mut PlatformEmbeddedFileWriterBase, p1)
            },
            declare_label_epilogue: |p0| unsafe {
                PlatformEmbeddedFileWriterBase::declare_label_epilogue(p0 as *mut PlatformEmbeddedFileWriterBase)
            },
            source_info: PlatformEmbeddedFileWriterWin::source_info,
            declare_function_begin: PlatformEmbeddedFileWriterWin::declare_function_begin,
            declare_function_end: PlatformEmbeddedFileWriterWin::declare_function_end,
            hex_literal: PlatformEmbeddedFileWriterWin::hex_literal,
            comment: PlatformEmbeddedFileWriterWin::comment,
            newline: |p0| unsafe { PlatformEmbeddedFileWriterBase::newline(p0 as *mut PlatformEmbeddedFileWriterBase) },
            file_prologue: PlatformEmbeddedFileWriterWin::file_prologue,
            declare_external_filename: PlatformEmbeddedFileWriterWin::declare_external_filename,
            file_epilogue: PlatformEmbeddedFileWriterWin::file_epilogue,
            indented_data_directive: |p0, p1| unsafe {
                PlatformEmbeddedFileWriterWin::indented_data_directive(p0, DataDirective::from_raw(p1))
            },
            byte_chunk_data_directive: |p0| unsafe {
                PlatformEmbeddedFileWriterWin::byte_chunk_data_directive(p0) as u32
            },
            write_byte_chunk: PlatformEmbeddedFileWriterWin::write_byte_chunk,
            maybe_emit_unwind_data: PlatformEmbeddedFileWriterWin::maybe_emit_unwind_data,
        },
    },));

rt::forward!(PlatformEmbeddedFileWriterWin as ConstructWithTargetArch: construct(this: *mut Self, target_arch: EmbeddedTargetArch, target_os: EmbeddedTargetOs) = Self::construct);

impl PlatformEmbeddedFileWriterWin {
    pub unsafe fn directive_as_string(this: *mut Self, directive: DataDirective) -> *const i8 {
        match directive {
            DataDirective::Byte => c".byte".as_ptr(),
            DataDirective::Long => c".long".as_ptr(),
            DataDirective::Quad => c".quad".as_ptr(),
            DataDirective::Octa => c".octa".as_ptr(),
        }
    }

    pub unsafe fn maybe_emit_unwind_data(
        this: *mut Self,
        unwind_info_symbol: *const i8,
        embedded_blob_data_symbol: *const i8,
        blob: *const EmbeddedData,
        unwind_infos: *const rt::c_void,
    ) {
    }

    // All Windows builds without MSVC.
    // -----------------------------------------------------------------------------

    /// The directives for text section prefix come from the COFF
    /// (Common Object File Format) standards:
    /// https://llvm.org/docs/Extensions.html
    ///
    /// .text$hot means this section contains hot code.
    /// x means executable section.
    /// r means read-only section.
    pub unsafe fn section_text(this: *mut Self) {
        rt::fprintf((*this).base.fp, c".section .text$hot,\"xr\"\n".as_ptr(), rt::va!());
    }

    pub unsafe fn section_ro_data(this: *mut Self) {
        rt::fprintf((*this).base.fp, c".section .rdata\n".as_ptr(), rt::va!());
    }

    pub unsafe fn declare_uint32(this: *mut Self, name: *const i8, value: u32) {
        Self::declare_symbol_global(this, name);
        Self::declare_label(this, name);
        Self::indented_data_directive(this, DataDirective::Long);
        rt::fprintf((*this).base.fp, c"%d".as_ptr(), rt::va!(value));
        PlatformEmbeddedFileWriterBase::newline(this as *mut PlatformEmbeddedFileWriterBase);
    }

    pub unsafe fn start_pdata_section(this: *mut Self) {
        rt::fprintf((*this).base.fp, c".section .pdata\n".as_ptr(), rt::va!());
    }

    pub unsafe fn end_pdata_section(this: *mut Self) {}

    pub unsafe fn start_xdata_section(this: *mut Self) {
        rt::fprintf((*this).base.fp, c".section .xdata\n".as_ptr(), rt::va!());
    }

    pub unsafe fn end_xdata_section(this: *mut Self) {}

    pub unsafe fn declare_external_function(this: *mut Self, name: *const i8) {}

    /// Emits an RVA (address relative to the module load address) specified as an
    /// offset from a given symbol.
    pub unsafe fn declare_rva_to_symbol(this: *mut Self, name: *const i8, offset: usize) {
        if offset > 0 {
            rt::fprintf((*this).base.fp, c".rva %s + %lu\n".as_ptr(), rt::va!(name, offset));
        } else {
            rt::fprintf((*this).base.fp, c".rva %s\n".as_ptr(), rt::va!(name));
        }
    }

    pub unsafe fn declare_symbol_global(this: *mut Self, name: *const i8) {
        rt::fprintf((*this).base.fp, c".global %s%s\n".as_ptr(), rt::va!(rt::EMPTY.as_ptr(), name));
    }

    pub unsafe fn align_to_code_alignment(this: *mut Self) {
        rt::fprintf((*this).base.fp, c".balign %d\n".as_ptr(), rt::va!(CODE_ALIGNMENT as i32));
    }

    pub unsafe fn align_to_data_alignment(this: *mut Self) {
        // On Windows ARM64, s390, PPC and possibly more platforms, aligned load
        // instructions are used to retrieve v8_Default_embedded_blob_ and/or
        // v8_Default_embedded_blob_size_. The generated instructions require the
        // load target to be aligned at 8 bytes (2^3).
        rt::fprintf((*this).base.fp, c".balign 8\n".as_ptr(), rt::va!());
    }

    pub unsafe fn comment(this: *mut Self, string: *const i8) {
        rt::fprintf((*this).base.fp, c"// %s\n".as_ptr(), rt::va!(string));
    }

    pub unsafe fn declare_label(this: *mut Self, name: *const i8) {
        rt::fprintf((*this).base.fp, c"%s%s:\n".as_ptr(), rt::va!(rt::EMPTY.as_ptr(), name));
    }

    pub unsafe fn source_info(this: *mut Self, fileid: i32, filename: *const i8, line: i32) {
        // BUG(9944): Use .cv_loc to ensure CodeView information is used on
        // Windows.
    }

    /// TODO(mmarchini): investigate emitting size annotations for Windows
    pub unsafe fn declare_function_begin(this: *mut Self, name: *const i8, size: u32) {
        Self::declare_label(this, name);
        // V8_ENABLE_DRUMBRAKE
        if matches!((*this).target_arch, EmbeddedTargetArch::Arm64) {
            // Windows ARM64 assembly is in GAS syntax, but ".type" is invalid directive
            // in PE/COFF for Windows.
            Self::declare_symbol_global(this, name);
        } else {
            // The directives for inserting debugging information on Windows come
            // from the PE (Portable Executable) and COFF (Common Object File Format)
            // standards. Documented here:
            // https://docs.microsoft.com/en-us/windows/desktop/debug/pe-format
            //
            // .scl 2 means StorageClass external.
            // .type 32 means Type Representation Function.
            rt::fprintf(
                (*this).base.fp,
                c".def %s%s; .scl 2; .type 32; .endef;\n".as_ptr(),
                rt::va!(rt::EMPTY.as_ptr(), name),
            );
        }
    }

    pub unsafe fn declare_function_end(this: *mut Self, name: *const i8) {}

    pub unsafe fn hex_literal(this: *mut Self, value: usize) -> i32 {
        rt::fprintf((*this).base.fp, c"0x%lx".as_ptr(), rt::va!(value))
    }

    pub unsafe fn file_prologue(this: *mut Self) {}

    pub unsafe fn declare_external_filename(this: *mut Self, fileid: i32, filename: *const i8) {
        // BUG(9944): Use .cv_filename to ensure CodeView information is used on
        // Windows.
    }

    pub unsafe fn file_epilogue(this: *mut Self) {}

    pub unsafe fn indented_data_directive(this: *mut Self, directive: DataDirective) -> i32 {
        rt::fprintf((*this).base.fp, c"  %s ".as_ptr(), rt::va!(Self::directive_as_string(this, directive)))
    }

    pub unsafe fn byte_chunk_data_directive(this: *const Self) -> DataDirective {
        PlatformEmbeddedFileWriterBase::byte_chunk_data_directive(this as *const PlatformEmbeddedFileWriterBase)
    }

    pub unsafe fn write_byte_chunk(this: *mut Self, data: *const u8) -> i32 {
        PlatformEmbeddedFileWriterBase::write_byte_chunk(this as *mut PlatformEmbeddedFileWriterBase, data)
    }
}
