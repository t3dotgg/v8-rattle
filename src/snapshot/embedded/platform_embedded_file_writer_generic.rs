// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/embedded/platform-embedded-file-writer-generic.cc, src/snapshot/embedded/platform-embedded-file-writer-generic.h

use std::ptr;
use crate::lib::algorithm::replace;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::snapshot::embedded::platform_embedded_file_writer_base::{
    DataDirective, EmbeddedTargetArch, EmbeddedTargetOs, PlatformEmbeddedFileWriterBase,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformEmbeddedFileWriterGeneric {
    pub base: PlatformEmbeddedFileWriterBase,
    pub target_arch: EmbeddedTargetArch,
    pub target_os: EmbeddedTargetOs,
}

rt::derives!(PlatformEmbeddedFileWriterGeneric, base: PlatformEmbeddedFileWriterBase);

impl PlatformEmbeddedFileWriterGeneric {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<PlatformEmbeddedFileWriterGenericVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { PlatformEmbeddedFileWriterBase::destroy(self); }

    #[inline]
    pub unsafe fn new(target_arch: EmbeddedTargetArch, target_os: EmbeddedTargetOs) -> Self {
        let mut this = Self { base: PlatformEmbeddedFileWriterBase::new(), target_arch, target_os };
        this.vptr = Ptr::new(rt::table!(PLATFORM_EMBEDDED_FILE_WRITER_GENERIC_VTABLE));
        rt::dcheck!(matches!(
            this.target_os,
            EmbeddedTargetOs::Android
                | EmbeddedTargetOs::ChromeOS
                | EmbeddedTargetOs::Fuchsia
                | EmbeddedTargetOs::Generic
        ));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformEmbeddedFileWriterGenericVtable {
    pub destroy: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric),
    pub delete: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric),
    pub section_text: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric),
    pub section_ro_data: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric),
    pub align_to_code_alignment: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric),
    pub align_to_page_size_if_needed: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric),
    pub align_to_data_alignment: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric),
    pub declare_uint32: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric, *const i8, u32),
    pub declare_symbol_global: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric, *const i8),
    pub declare_label: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric, *const i8),
    pub declare_label_prolog: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric, *const i8),
    pub declare_label_epilogue: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric),
    pub source_info: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric, i32, *const i8, i32),
    pub declare_function_begin: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric, *const i8, u32),
    pub declare_function_end: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric, *const i8),
    pub hex_literal: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric, usize) -> i32,
    pub comment: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric, *const i8),
    pub newline: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric),
    pub file_prologue: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric),
    pub declare_external_filename: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric, i32, *const i8),
    pub file_epilogue: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric),
    pub indented_data_directive: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric, u32) -> i32,
    pub byte_chunk_data_directive: unsafe fn(*const PlatformEmbeddedFileWriterGeneric) -> u32,
    pub write_byte_chunk: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric, *const u8) -> i32,
    pub maybe_emit_unwind_data:
        unsafe fn(*mut PlatformEmbeddedFileWriterGeneric, *const i8, *const i8, *const EmbeddedData, *const rt::c_void),
}

pub static PLATFORM_EMBEDDED_FILE_WRITER_GENERIC_VTABLE: rt::Const<(
    rt::VTable<PlatformEmbeddedFileWriterGenericVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PlatformEmbeddedFileWriterGenericVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        section_text: |p0| unsafe { (*p0).section_text() },
        section_ro_data: |p0| unsafe { (*p0).section_ro_data() },
        align_to_code_alignment: |p0| unsafe { (*p0).align_to_code_alignment() },
        align_to_page_size_if_needed: |p0| unsafe { (*p0).align_to_page_size_if_needed() },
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
        DataDirective::Quad => c".quad".p(),
        DataDirective::Octa => c".octa".p(),
    }
}

impl PlatformEmbeddedFileWriterGeneric {
    pub unsafe fn section_text(&self) {
        if matches!(self.target_os, EmbeddedTargetOs::ChromeOS) {
            rt::fprintf(self.fp, c".section .text.hot.embedded\n".p(), rt::va!());
        } else {
            rt::fprintf(self.fp, c".section .text\n".p(), rt::va!());
        }
    }

    pub unsafe fn section_ro_data(&self) { rt::fprintf(self.fp, c".section .rodata\n".p(), rt::va!()); }

    pub unsafe fn declare_uint32(&self, name: Ptr<i8>, value: u32) {
        self.declare_symbol_global(name);
        self.declare_label(name);
        self.indented_data_directive(DataDirective::Long);
        rt::fprintf(self.fp, c"%d".p(), rt::va!(value));
        self.newline();
    }

    pub unsafe fn declare_symbol_global(&self, name: Ptr<i8>) {
        rt::fprintf(self.fp, c".global %s%s\n".p(), rt::va!(Ptr::new(rt::EMPTY.as_ptr()), name));
        // These symbols are not visible outside of the final binary, this allows for
        // reduced binary size, and less work for the dynamic linker.
        rt::fprintf(self.fp, c".hidden %s\n".p(), rt::va!(name));
    }

    pub unsafe fn align_to_code_alignment(&self) { rt::fprintf(self.fp, c".balign 4096\n".p(), rt::va!()); }

    pub unsafe fn align_to_page_size_if_needed(&self) { rt::fprintf(self.fp, c".balign 4096\n".p(), rt::va!()); }

    pub unsafe fn align_to_data_alignment(&self) {
        // On Windows ARM64, s390, PPC and possibly more platforms, aligned load
        // instructions are used to retrieve v8_Default_embedded_blob_ and/or
        // v8_Default_embedded_blob_size_. The generated instructions require the
        // load target to be aligned at 8 bytes (2^3).
        const { assert!(8 >= InstructionStream::METADATA_ALIGNMENT) };
        rt::fprintf(self.fp, c".balign 8\n".p(), rt::va!());
    }

    pub unsafe fn comment(&self, string: Ptr<i8>) { rt::fprintf(self.fp, c"// %s\n".p(), rt::va!(string)); }

    pub unsafe fn declare_label(&self, name: Ptr<i8>) {
        rt::fprintf(self.fp, c"%s%s:\n".p(), rt::va!(Ptr::new(rt::EMPTY.as_ptr()), name));
    }

    pub unsafe fn source_info(&self, fileid: i32, filename: Ptr<i8>, line: i32) {
        rt::fprintf(self.fp, c".loc %d %d\n".p(), rt::va!(fileid, line));
    }

    pub unsafe fn declare_function_begin(&self, name: Ptr<i8>, size: u32) {
        self.declare_symbol_global(name);
        self.declare_label(name);
        if matches!(self.target_arch, EmbeddedTargetArch::Arm | EmbeddedTargetArch::Arm64) {
            // ELF format binaries on ARM use ".type <function name>, %function"
            // to create a DWARF subprogram entry.
            rt::fprintf(self.fp, c".type %s, %%function\n".p(), rt::va!(name));
        } else {
            // Other ELF Format binaries use ".type <function name>, @function"
            // to create a DWARF subprogram entry.
            rt::fprintf(self.fp, c".type %s, @function\n".p(), rt::va!(name));
        }
        rt::fprintf(self.fp, c".size %s, %u\n".p(), rt::va!(name, size));
    }

    pub unsafe fn declare_function_end(&self, name: Ptr<i8>) {}

    pub unsafe fn file_prologue(&self) {}

    pub unsafe fn declare_external_filename(&self, fileid: i32, filename: Ptr<i8>) {
        // Replace any Windows style paths (backslashes) with forward
        // slashes.
        rt::scoped!(string, fixed_filename = string::with_value(filename, rt::zeroed!(allocator<i8>)));
        replace(fixed_filename.begin_mut(), fixed_filename.end_mut(), Ptr::to(&mut 92), Ptr::to(&mut (b'/' as i8)));
        rt::fprintf(self.fp, c".file %d \"%s\"\n".p(), rt::va!(fileid, fixed_filename.c_str()));
    }

    pub unsafe fn file_epilogue(&self) {
        // Omitting this section can imply an executable stack, which is usually
        // a linker warning/error. C++ compilers add these automatically, but
        // compiling assembly requires the .note.GNU-stack section to be inserted
        // manually.
        // Additional documentation:
        // https://wiki.gentoo.org/wiki/Hardened/GNU_stack_quickstart
        rt::fprintf(self.fp, c".section .note.GNU-stack,\"\",%%progbits\n".p(), rt::va!());
    }

    pub unsafe fn indented_data_directive(&self, directive: DataDirective) -> i32 {
        rt::fprintf(self.fp, c"  %s ".p(), rt::va!(directive_as_string(directive)))
    }

    pub unsafe fn byte_chunk_data_directive(&self) -> DataDirective {
        // Other ISAs just listen to the base
        PlatformEmbeddedFileWriterBase::byte_chunk_data_directive(self)
    }
}
