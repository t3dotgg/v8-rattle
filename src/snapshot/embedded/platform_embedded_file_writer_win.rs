// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/embedded/platform-embedded-file-writer-win.cc, src/snapshot/embedded/platform-embedded-file-writer-win.h

use std::ptr;
use crate::src::common::globals::CODE_ALIGNMENT;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::snapshot::embedded::platform_embedded_file_writer_base::{
    DataDirective, EmbeddedTargetArch, EmbeddedTargetOs, PlatformEmbeddedFileWriterBase,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformEmbeddedFileWriterWin {
    pub base: PlatformEmbeddedFileWriterBase,
    pub target_arch: EmbeddedTargetArch,
    pub target_os: EmbeddedTargetOs,
}

rt::derives!(PlatformEmbeddedFileWriterWin, base: PlatformEmbeddedFileWriterBase);

impl PlatformEmbeddedFileWriterWin {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<PlatformEmbeddedFileWriterWinVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { PlatformEmbeddedFileWriterBase::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, target_arch: EmbeddedTargetArch, target_os: EmbeddedTargetOs) {
        *self.p().cast::<PlatformEmbeddedFileWriterBase>().m() = PlatformEmbeddedFileWriterBase::new();
        self.m().vptr = Ptr::new(rt::table!(PLATFORM_EMBEDDED_FILE_WRITER_WIN_VTABLE));
        self.m().target_arch = target_arch;
        self.m().target_os = target_os;
        rt::dcheck!(matches!(self.target_os, EmbeddedTargetOs::Win));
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
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            section_text: |p0| unsafe { (*p0).section_text() },
            section_ro_data: |p0| unsafe { (*p0).section_ro_data() },
            align_to_code_alignment: |p0| unsafe { (*p0).align_to_code_alignment() },
            align_to_page_size_if_needed: |p0| unsafe {
                Ptr::new(p0 as *mut PlatformEmbeddedFileWriterBase).align_to_page_size_if_needed()
            },
            align_to_data_alignment: |p0| unsafe { (*p0).align_to_data_alignment() },
            declare_uint32: |p0, p1, p2| unsafe { (*p0).declare_uint32(Ptr::new(p1), p2) },
            declare_symbol_global: |p0, p1| unsafe { (*p0).declare_symbol_global(Ptr::new(p1)) },
            declare_label: |p0, p1| unsafe { (*p0).declare_label(Ptr::new(p1)) },
            declare_label_prolog: |p0, p1| unsafe {
                Ptr::new(p0 as *mut PlatformEmbeddedFileWriterBase).declare_label_prolog(Ptr::new(p1))
            },
            declare_label_epilogue: |p0| unsafe {
                Ptr::new(p0 as *mut PlatformEmbeddedFileWriterBase).declare_label_epilogue()
            },
            source_info: |p0, p1, p2, p3| unsafe { (*p0).source_info(p1, Ptr::new(p2), p3) },
            declare_function_begin: |p0, p1, p2| unsafe { (*p0).declare_function_begin(Ptr::new(p1), p2) },
            declare_function_end: |p0, p1| unsafe { (*p0).declare_function_end(Ptr::new(p1)) },
            hex_literal: |p0, p1| unsafe { (*p0).hex_literal(p1) },
            comment: |p0, p1| unsafe { (*p0).comment(Ptr::new(p1)) },
            newline: |p0| unsafe { Ptr::new(p0 as *mut PlatformEmbeddedFileWriterBase).newline() },
            file_prologue: |p0| unsafe { (*p0).file_prologue() },
            declare_external_filename: |p0, p1, p2| unsafe { (*p0).declare_external_filename(p1, Ptr::new(p2)) },
            file_epilogue: |p0| unsafe { (*p0).file_epilogue() },
            indented_data_directive: |p0, p1| unsafe { (*p0).indented_data_directive(DataDirective::from_raw(p1)) },
            byte_chunk_data_directive: |p0| unsafe { (*p0).byte_chunk_data_directive() as u32 },
            write_byte_chunk: |p0, p1| unsafe { (*p0).write_byte_chunk(Ptr::new(p1)) },
            maybe_emit_unwind_data: |p0, p1, p2, p3, p4| unsafe {
                (*p0).maybe_emit_unwind_data(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4))
            },
        },
    },));

impl PlatformEmbeddedFileWriterWin {
    pub unsafe fn directive_as_string(&self, directive: DataDirective) -> Ptr<i8> {
        match directive {
            DataDirective::Byte => c".byte".p(),
            DataDirective::Long => c".long".p(),
            DataDirective::Quad => c".quad".p(),
            DataDirective::Octa => c".octa".p(),
        }
    }

    pub unsafe fn maybe_emit_unwind_data(
        &self,
        unwind_info_symbol: Ptr<i8>,
        embedded_blob_data_symbol: Ptr<i8>,
        blob: Ptr<EmbeddedData>,
        unwind_infos: Ptr<rt::c_void>,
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
    pub unsafe fn section_text(&self) { rt::fprintf(self.fp, c".section .text$hot,\"xr\"\n".p(), rt::va!()); }

    pub unsafe fn section_ro_data(&self) { rt::fprintf(self.fp, c".section .rdata\n".p(), rt::va!()); }

    pub unsafe fn declare_uint32(&self, name: Ptr<i8>, value: u32) {
        self.declare_symbol_global(name);
        self.declare_label(name);
        self.indented_data_directive(DataDirective::Long);
        rt::fprintf(self.fp, c"%d".p(), rt::va!(value));
        self.newline();
    }

    pub unsafe fn start_pdata_section(&self) { rt::fprintf(self.fp, c".section .pdata\n".p(), rt::va!()); }

    pub unsafe fn end_pdata_section(&self) {}

    pub unsafe fn start_xdata_section(&self) { rt::fprintf(self.fp, c".section .xdata\n".p(), rt::va!()); }

    pub unsafe fn end_xdata_section(&self) {}

    pub unsafe fn declare_external_function(&self, name: Ptr<i8>) {}

    /// Emits an RVA (address relative to the module load address) specified as an
    /// offset from a given symbol.
    pub unsafe fn declare_rva_to_symbol(&self, name: Ptr<i8>, offset: usize) {
        if offset > 0 {
            rt::fprintf(self.fp, c".rva %s + %lu\n".p(), rt::va!(name, offset));
        } else {
            rt::fprintf(self.fp, c".rva %s\n".p(), rt::va!(name));
        }
    }

    pub unsafe fn declare_symbol_global(&self, name: Ptr<i8>) {
        rt::fprintf(self.fp, c".global %s%s\n".p(), rt::va!(Ptr::new(rt::EMPTY.as_ptr()), name));
    }

    pub unsafe fn align_to_code_alignment(&self) {
        rt::fprintf(self.fp, c".balign %d\n".p(), rt::va!(CODE_ALIGNMENT as i32));
    }

    pub unsafe fn align_to_data_alignment(&self) {
        // On Windows ARM64, s390, PPC and possibly more platforms, aligned load
        // instructions are used to retrieve v8_Default_embedded_blob_ and/or
        // v8_Default_embedded_blob_size_. The generated instructions require the
        // load target to be aligned at 8 bytes (2^3).
        rt::fprintf(self.fp, c".balign 8\n".p(), rt::va!());
    }

    pub unsafe fn comment(&self, string: Ptr<i8>) { rt::fprintf(self.fp, c"// %s\n".p(), rt::va!(string)); }

    pub unsafe fn declare_label(&self, name: Ptr<i8>) {
        rt::fprintf(self.fp, c"%s%s:\n".p(), rt::va!(Ptr::new(rt::EMPTY.as_ptr()), name));
    }

    pub unsafe fn source_info(&self, fileid: i32, filename: Ptr<i8>, line: i32) {
        // BUG(9944): Use .cv_loc to ensure CodeView information is used on
        // Windows.
    }

    /// TODO(mmarchini): investigate emitting size annotations for Windows
    pub unsafe fn declare_function_begin(&self, name: Ptr<i8>, size: u32) {
        self.declare_label(name);
        // V8_ENABLE_DRUMBRAKE
        if matches!(self.target_arch, EmbeddedTargetArch::Arm64) {
            // Windows ARM64 assembly is in GAS syntax, but ".type" is invalid directive
            // in PE/COFF for Windows.
            self.declare_symbol_global(name);
        } else {
            // The directives for inserting debugging information on Windows come
            // from the PE (Portable Executable) and COFF (Common Object File Format)
            // standards. Documented here:
            // https://docs.microsoft.com/en-us/windows/desktop/debug/pe-format
            //
            // .scl 2 means StorageClass external.
            // .type 32 means Type Representation Function.
            rt::fprintf(
                self.fp,
                c".def %s%s; .scl 2; .type 32; .endef;\n".p(),
                rt::va!(Ptr::new(rt::EMPTY.as_ptr()), name),
            );
        }
    }

    pub unsafe fn declare_function_end(&self, name: Ptr<i8>) {}

    pub unsafe fn hex_literal(&self, value: usize) -> i32 { rt::fprintf(self.fp, c"0x%lx".p(), rt::va!(value)) }

    pub unsafe fn file_prologue(&self) {}

    pub unsafe fn declare_external_filename(&self, fileid: i32, filename: Ptr<i8>) {
        // BUG(9944): Use .cv_filename to ensure CodeView information is used on
        // Windows.
    }

    pub unsafe fn file_epilogue(&self) {}

    pub unsafe fn indented_data_directive(&self, directive: DataDirective) -> i32 {
        rt::fprintf(self.fp, c"  %s ".p(), rt::va!(self.directive_as_string(directive)))
    }

    pub unsafe fn byte_chunk_data_directive(&self) -> DataDirective {
        PlatformEmbeddedFileWriterBase::byte_chunk_data_directive(self)
    }

    pub unsafe fn write_byte_chunk(&self, data: Ptr<u8>) -> i32 {
        PlatformEmbeddedFileWriterBase::write_byte_chunk(self, data)
    }
}
