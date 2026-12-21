// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/embedded/platform-embedded-file-writer-aix.cc, src/snapshot/embedded/platform-embedded-file-writer-aix.h

use std::ptr;
use crate::src::base::logging::unreachable;
use crate::src::common::globals::CODE_ALIGNMENT_BITS;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::snapshot::embedded::platform_embedded_file_writer_base::{
    DataDirective, EmbeddedTargetArch, EmbeddedTargetOs, PlatformEmbeddedFileWriterBase,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformEmbeddedFileWriterAIX {
    pub base: PlatformEmbeddedFileWriterBase,
    pub target_arch: EmbeddedTargetArch,
    pub target_os: EmbeddedTargetOs,
}

rt::derives!(PlatformEmbeddedFileWriterAIX, base: PlatformEmbeddedFileWriterBase);

impl PlatformEmbeddedFileWriterAIX {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<PlatformEmbeddedFileWriterAIXVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { PlatformEmbeddedFileWriterBase::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, target_arch: EmbeddedTargetArch, target_os: EmbeddedTargetOs) {
        *self.p().cast::<PlatformEmbeddedFileWriterBase>().m() = PlatformEmbeddedFileWriterBase::new();
        self.m().vptr = Ptr::new(rt::table!(PLATFORM_EMBEDDED_FILE_WRITER_AIX_VTABLE));
        self.m().target_arch = target_arch;
        self.m().target_os = target_os;
        rt::dcheck!(matches!(self.target_os, EmbeddedTargetOs::AIX));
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
            hex_literal: |p0, p1| unsafe { Ptr::new(p0 as *mut PlatformEmbeddedFileWriterBase).hex_literal(p1) },
            comment: |p0, p1| unsafe { (*p0).comment(Ptr::new(p1)) },
            newline: |p0| unsafe { Ptr::new(p0 as *mut PlatformEmbeddedFileWriterBase).newline() },
            file_prologue: |p0| unsafe { (*p0).file_prologue() },
            declare_external_filename: |p0, p1, p2| unsafe { (*p0).declare_external_filename(p1, Ptr::new(p2)) },
            file_epilogue: |p0| unsafe { (*p0).file_epilogue() },
            indented_data_directive: |p0, p1| unsafe { (*p0).indented_data_directive(DataDirective::from_raw(p1)) },
            byte_chunk_data_directive: |p0| unsafe { (*p0).byte_chunk_data_directive() as u32 },
            write_byte_chunk: |p0, p1| unsafe {
                Ptr::new(p0 as *mut PlatformEmbeddedFileWriterBase).write_byte_chunk(Ptr::new(p1))
            },
            maybe_emit_unwind_data: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut PlatformEmbeddedFileWriterBase).maybe_emit_unwind_data(
                    Ptr::new(p1),
                    Ptr::new(p2),
                    Ptr::new(p3),
                    Ptr::new(p4),
                )
            },
        },
    },));

pub unsafe fn directive_as_string(directive: DataDirective) -> Ptr<i8> {
    match directive {
        DataDirective::Byte => c".byte".p(),
        DataDirective::Long => c".long".p(),
        DataDirective::Quad => c".llong".p(),
        _ => unreachable!(),
    }
}

impl PlatformEmbeddedFileWriterAIX {
    pub unsafe fn section_text(&self) { rt::fprintf(self.fp, c".csect [GL], 6\n".p(), rt::va!()); }

    pub unsafe fn section_ro_data(&self) { rt::fprintf(self.fp, c".csect[RO]\n".p(), rt::va!()); }

    pub unsafe fn declare_uint32(&self, name: Ptr<i8>, value: u32) {
        self.declare_symbol_global(name);
        rt::fprintf(self.fp, c".align 2\n".p(), rt::va!());
        rt::fprintf(self.fp, c"%s:\n".p(), rt::va!(name));
        self.indented_data_directive(DataDirective::Long);
        rt::fprintf(self.fp, c"%d\n".p(), rt::va!(value));
        self.newline();
    }

    pub unsafe fn declare_symbol_global(&self, name: Ptr<i8>) {
        // These symbols are not visible outside of the final binary, this allows for
        // reduced binary size, and less work for the dynamic linker.
        rt::fprintf(self.fp, c".globl %s, hidden\n".p(), rt::va!(name));
    }

    pub unsafe fn align_to_code_alignment(&self) {
        rt::fprintf(self.fp, c".align %d\n".p(), rt::va!(CODE_ALIGNMENT_BITS));
    }

    pub unsafe fn align_to_data_alignment(&self) {
        const { assert!(1 << 3 >= InstructionStream::METADATA_ALIGNMENT) };
        rt::fprintf(self.fp, c".align 3\n".p(), rt::va!());
    }

    pub unsafe fn comment(&self, string: Ptr<i8>) { rt::fprintf(self.fp, c"// %s\n".p(), rt::va!(string)); }

    pub unsafe fn declare_label(&self, name: Ptr<i8>) {
        // .global is required on AIX, if the label is used/referenced in another file
        // later to be linked.
        rt::fprintf(self.fp, c".globl %s\n".p(), rt::va!(name));
        rt::fprintf(self.fp, c"%s:\n".p(), rt::va!(name));
    }

    pub unsafe fn source_info(&self, fileid: i32, filename: Ptr<i8>, line: i32) {
        rt::fprintf(self.fp, c".xline %d, \"%s\"\n".p(), rt::va!(line, filename));
    }

    /// TODO(mmarchini): investigate emitting size annotations for AIX
    pub unsafe fn declare_function_begin(&self, name: Ptr<i8>, size: u32) {
        self.newline();
        rt::fprintf(self.fp, c".csect %s[DS]\n".p(), rt::va!(name)); // function descriptor
        rt::fprintf(self.fp, c"%s:\n".p(), rt::va!(name));
        rt::fprintf(self.fp, c".llong .%s, 0, 0\n".p(), rt::va!(name));
        self.section_text();
        rt::fprintf(self.fp, c".%s:\n".p(), rt::va!(name));
    }

    pub unsafe fn declare_function_end(&self, name: Ptr<i8>) {}

    pub unsafe fn file_prologue(&self) {}

    pub unsafe fn declare_external_filename(&self, fileid: i32, filename: Ptr<i8>) {
        // File name cannot be declared with an identifier on AIX.
        // We use the source_info method to emit debug info in
        // .xline <line-number> <file-name> format.
    }

    pub unsafe fn file_epilogue(&self) {}

    pub unsafe fn indented_data_directive(&self, directive: DataDirective) -> i32 {
        rt::fprintf(self.fp, c"  %s ".p(), rt::va!(directive_as_string(directive)))
    }

    pub unsafe fn byte_chunk_data_directive(&self) -> DataDirective {
        // PPC uses a fixed 4 byte instruction set, using .long
        // to prevent any unnecessary padding.
        DataDirective::Long
    }
}
