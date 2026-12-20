// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/embedded/platform-embedded-file-writer-generic.cc, src/snapshot/embedded/platform-embedded-file-writer-generic.h

use std::ptr;
use crate::lib::algorithm::replace;
use crate::lib::memory::{Delete, allocator};
use crate::lib::string::string;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::snapshot::embedded::platform_embedded_file_writer_base::{
    DataDirective, EmbeddedTargetArch, EmbeddedTargetOs, PlatformEmbeddedFileWriterBase,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformEmbeddedFileWriterGeneric {
    pub base: PlatformEmbeddedFileWriterBase,
    pub target_arch: EmbeddedTargetArch,
    pub target_os: EmbeddedTargetOs,
}

impl PlatformEmbeddedFileWriterGeneric {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const PlatformEmbeddedFileWriterGenericVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        PlatformEmbeddedFileWriterBase::destroy(this as *mut PlatformEmbeddedFileWriterBase);
    }
}

rt::forward!(PlatformEmbeddedFileWriterGeneric as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl PlatformEmbeddedFileWriterGeneric {
    #[inline]
    pub unsafe fn new(target_arch: EmbeddedTargetArch, target_os: EmbeddedTargetOs) -> Self {
        let mut this = Self { base: PlatformEmbeddedFileWriterBase::new(), target_arch, target_os };
        this.base.vptr = rt::table!(PLATFORM_EMBEDDED_FILE_WRITER_GENERIC_VTABLE);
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
        destroy: PlatformEmbeddedFileWriterGeneric::destroy,
        delete: |p0| unsafe {
            PlatformEmbeddedFileWriterGeneric::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        section_text: PlatformEmbeddedFileWriterGeneric::section_text,
        section_ro_data: PlatformEmbeddedFileWriterGeneric::section_ro_data,
        align_to_code_alignment: PlatformEmbeddedFileWriterGeneric::align_to_code_alignment,
        align_to_page_size_if_needed: PlatformEmbeddedFileWriterGeneric::align_to_page_size_if_needed,
        align_to_data_alignment: PlatformEmbeddedFileWriterGeneric::align_to_data_alignment,
        declare_uint32: PlatformEmbeddedFileWriterGeneric::declare_uint32,
        declare_symbol_global: PlatformEmbeddedFileWriterGeneric::declare_symbol_global,
        declare_label: PlatformEmbeddedFileWriterGeneric::declare_label,
        declare_label_prolog: |p0, p1| unsafe {
            PlatformEmbeddedFileWriterBase::declare_label_prolog(p0 as *mut PlatformEmbeddedFileWriterBase, p1)
        },
        declare_label_epilogue: |p0| unsafe {
            PlatformEmbeddedFileWriterBase::declare_label_epilogue(p0 as *mut PlatformEmbeddedFileWriterBase)
        },
        source_info: PlatformEmbeddedFileWriterGeneric::source_info,
        declare_function_begin: PlatformEmbeddedFileWriterGeneric::declare_function_begin,
        declare_function_end: PlatformEmbeddedFileWriterGeneric::declare_function_end,
        hex_literal: |p0, p1| unsafe {
            PlatformEmbeddedFileWriterBase::hex_literal(p0 as *mut PlatformEmbeddedFileWriterBase, p1)
        },
        comment: PlatformEmbeddedFileWriterGeneric::comment,
        newline: |p0| unsafe { PlatformEmbeddedFileWriterBase::newline(p0 as *mut PlatformEmbeddedFileWriterBase) },
        file_prologue: PlatformEmbeddedFileWriterGeneric::file_prologue,
        declare_external_filename: PlatformEmbeddedFileWriterGeneric::declare_external_filename,
        file_epilogue: PlatformEmbeddedFileWriterGeneric::file_epilogue,
        indented_data_directive: |p0, p1| unsafe {
            PlatformEmbeddedFileWriterGeneric::indented_data_directive(p0, DataDirective::from_raw(p1))
        },
        byte_chunk_data_directive: |p0| unsafe {
            PlatformEmbeddedFileWriterGeneric::byte_chunk_data_directive(p0) as u32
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

pub unsafe fn directive_as_string(directive: DataDirective) -> *const i8 {
    match directive {
        DataDirective::Byte => c".byte".as_ptr(),
        DataDirective::Long => c".long".as_ptr(),
        DataDirective::Quad => c".quad".as_ptr(),
        DataDirective::Octa => c".octa".as_ptr(),
    }
}

impl PlatformEmbeddedFileWriterGeneric {
    pub unsafe fn section_text(this: *mut Self) {
        if matches!((*this).target_os, EmbeddedTargetOs::ChromeOS) {
            rt::fprintf((*this).base.fp, c".section .text.hot.embedded\n".as_ptr(), rt::va!());
        } else {
            rt::fprintf((*this).base.fp, c".section .text\n".as_ptr(), rt::va!());
        }
    }

    pub unsafe fn section_ro_data(this: *mut Self) {
        rt::fprintf((*this).base.fp, c".section .rodata\n".as_ptr(), rt::va!());
    }

    pub unsafe fn declare_uint32(this: *mut Self, name: *const i8, value: u32) {
        Self::declare_symbol_global(this, name);
        Self::declare_label(this, name);
        Self::indented_data_directive(this, DataDirective::Long);
        rt::fprintf((*this).base.fp, c"%d".as_ptr(), rt::va!(value));
        PlatformEmbeddedFileWriterBase::newline(this as *mut PlatformEmbeddedFileWriterBase);
    }

    pub unsafe fn declare_symbol_global(this: *mut Self, name: *const i8) {
        rt::fprintf((*this).base.fp, c".global %s%s\n".as_ptr(), rt::va!(rt::EMPTY.as_ptr(), name));
        // These symbols are not visible outside of the final binary, this allows for
        // reduced binary size, and less work for the dynamic linker.
        rt::fprintf((*this).base.fp, c".hidden %s\n".as_ptr(), rt::va!(name));
    }

    pub unsafe fn align_to_code_alignment(this: *mut Self) {
        rt::fprintf((*this).base.fp, c".balign 4096\n".as_ptr(), rt::va!());
    }

    pub unsafe fn align_to_page_size_if_needed(this: *mut Self) {
        rt::fprintf((*this).base.fp, c".balign 4096\n".as_ptr(), rt::va!());
    }

    pub unsafe fn align_to_data_alignment(this: *mut Self) {
        // On Windows ARM64, s390, PPC and possibly more platforms, aligned load
        // instructions are used to retrieve v8_Default_embedded_blob_ and/or
        // v8_Default_embedded_blob_size_. The generated instructions require the
        // load target to be aligned at 8 bytes (2^3).
        const { assert!(8 >= InstructionStream::METADATA_ALIGNMENT) };
        rt::fprintf((*this).base.fp, c".balign 8\n".as_ptr(), rt::va!());
    }

    pub unsafe fn comment(this: *mut Self, string: *const i8) {
        rt::fprintf((*this).base.fp, c"// %s\n".as_ptr(), rt::va!(string));
    }

    pub unsafe fn declare_label(this: *mut Self, name: *const i8) {
        rt::fprintf((*this).base.fp, c"%s%s:\n".as_ptr(), rt::va!(rt::EMPTY.as_ptr(), name));
    }

    pub unsafe fn source_info(this: *mut Self, fileid: i32, filename: *const i8, line: i32) {
        rt::fprintf((*this).base.fp, c".loc %d %d\n".as_ptr(), rt::va!(fileid, line));
    }

    pub unsafe fn declare_function_begin(this: *mut Self, name: *const i8, size: u32) {
        Self::declare_symbol_global(this, name);
        Self::declare_label(this, name);
        if matches!((*this).target_arch, EmbeddedTargetArch::Arm | EmbeddedTargetArch::Arm64) {
            // ELF format binaries on ARM use ".type <function name>, %function"
            // to create a DWARF subprogram entry.
            rt::fprintf((*this).base.fp, c".type %s, %%function\n".as_ptr(), rt::va!(name));
        } else {
            // Other ELF Format binaries use ".type <function name>, @function"
            // to create a DWARF subprogram entry.
            rt::fprintf((*this).base.fp, c".type %s, @function\n".as_ptr(), rt::va!(name));
        }
        rt::fprintf((*this).base.fp, c".size %s, %u\n".as_ptr(), rt::va!(name, size));
    }

    pub unsafe fn declare_function_end(this: *mut Self, name: *const i8) {}

    pub unsafe fn file_prologue(this: *mut Self) {}

    pub unsafe fn declare_external_filename(this: *mut Self, fileid: i32, filename: *const i8) {
        // Replace any Windows style paths (backslashes) with forward
        // slashes.
        rt::scoped!(string, fixed_filename = string::with_value(filename, rt::zeroed!(allocator<i8>)));
        replace(
            string::begin_mut(&raw mut fixed_filename),
            string::end_mut(&raw mut fixed_filename),
            &92,
            &(b'/' as i8),
        );
        rt::fprintf(
            (*this).base.fp,
            c".file %d \"%s\"\n".as_ptr(),
            rt::va!(fileid, string::c_str_i8(&raw const fixed_filename)),
        );
    }

    pub unsafe fn file_epilogue(this: *mut Self) {
        // Omitting this section can imply an executable stack, which is usually
        // a linker warning/error. C++ compilers add these automatically, but
        // compiling assembly requires the .note.GNU-stack section to be inserted
        // manually.
        // Additional documentation:
        // https://wiki.gentoo.org/wiki/Hardened/GNU_stack_quickstart
        rt::fprintf((*this).base.fp, c".section .note.GNU-stack,\"\",%%progbits\n".as_ptr(), rt::va!());
    }

    pub unsafe fn indented_data_directive(this: *mut Self, directive: DataDirective) -> i32 {
        rt::fprintf((*this).base.fp, c"  %s ".as_ptr(), rt::va!(directive_as_string(directive)))
    }

    pub unsafe fn byte_chunk_data_directive(this: *const Self) -> DataDirective {
        // Other ISAs just listen to the base
        PlatformEmbeddedFileWriterBase::byte_chunk_data_directive(this as *const PlatformEmbeddedFileWriterBase)
    }
}
