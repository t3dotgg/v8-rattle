// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/embedded/platform-embedded-file-writer-zos.cc, src/snapshot/embedded/platform-embedded-file-writer-zos.h

use std::ptr;
use crate::builtin::__va_list_tag;
use crate::imports::fwrite;
use crate::lib::memory::{ConstructWithTargetArch, Delete};
use crate::lib::x86_64_linux_gnu::bits::stdio2::vsnprintf;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::snapshot::embedded::platform_embedded_file_writer_base::{
    DataDirective, EmbeddedTargetArch, EmbeddedTargetOs, PlatformEmbeddedFileWriterBase,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformEmbeddedFileWriterZOS {
    pub base: PlatformEmbeddedFileWriterBase,
    pub target_arch: EmbeddedTargetArch,
    pub target_os: EmbeddedTargetOs,
}

impl PlatformEmbeddedFileWriterZOS {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const PlatformEmbeddedFileWriterZOSVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        PlatformEmbeddedFileWriterBase::destroy(this as *mut PlatformEmbeddedFileWriterBase);
    }
}

rt::forward!(PlatformEmbeddedFileWriterZOS as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl PlatformEmbeddedFileWriterZOS {
    #[inline]
    pub unsafe fn construct(this: *mut Self, target_arch: EmbeddedTargetArch, target_os: EmbeddedTargetOs) {
        *(this as *mut PlatformEmbeddedFileWriterBase) = PlatformEmbeddedFileWriterBase::new();
        (*this).base.vptr = rt::table!(PLATFORM_EMBEDDED_FILE_WRITER_ZOS_VTABLE);
        (*this).target_arch = target_arch;
        (*this).target_os = target_os;
        rt::dcheck!(matches!((*this).target_os, EmbeddedTargetOs::ZOS));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformEmbeddedFileWriterZOSVtable {
    pub destroy: unsafe fn(*mut PlatformEmbeddedFileWriterZOS),
    pub delete: unsafe fn(*mut PlatformEmbeddedFileWriterZOS),
    pub section_text: unsafe fn(*mut PlatformEmbeddedFileWriterZOS),
    pub section_ro_data: unsafe fn(*mut PlatformEmbeddedFileWriterZOS),
    pub align_to_code_alignment: unsafe fn(*mut PlatformEmbeddedFileWriterZOS),
    pub align_to_page_size_if_needed: unsafe fn(*mut PlatformEmbeddedFileWriterZOS),
    pub align_to_data_alignment: unsafe fn(*mut PlatformEmbeddedFileWriterZOS),
    pub declare_uint32: unsafe fn(*mut PlatformEmbeddedFileWriterZOS, *const i8, u32),
    pub declare_symbol_global: unsafe fn(*mut PlatformEmbeddedFileWriterZOS, *const i8),
    pub declare_label: unsafe fn(*mut PlatformEmbeddedFileWriterZOS, *const i8),
    pub declare_label_prolog: unsafe fn(*mut PlatformEmbeddedFileWriterZOS, *const i8),
    pub declare_label_epilogue: unsafe fn(*mut PlatformEmbeddedFileWriterZOS),
    pub source_info: unsafe fn(*mut PlatformEmbeddedFileWriterZOS, i32, *const i8, i32),
    pub declare_function_begin: unsafe fn(*mut PlatformEmbeddedFileWriterZOS, *const i8, u32),
    pub declare_function_end: unsafe fn(*mut PlatformEmbeddedFileWriterZOS, *const i8),
    pub hex_literal: unsafe fn(*mut PlatformEmbeddedFileWriterZOS, usize) -> i32,
    pub comment: unsafe fn(*mut PlatformEmbeddedFileWriterZOS, *const i8),
    pub newline: unsafe fn(*mut PlatformEmbeddedFileWriterZOS),
    pub file_prologue: unsafe fn(*mut PlatformEmbeddedFileWriterZOS),
    pub declare_external_filename: unsafe fn(*mut PlatformEmbeddedFileWriterZOS, i32, *const i8),
    pub file_epilogue: unsafe fn(*mut PlatformEmbeddedFileWriterZOS),
    pub indented_data_directive: unsafe fn(*mut PlatformEmbeddedFileWriterZOS, u32) -> i32,
    pub byte_chunk_data_directive: unsafe fn(*const PlatformEmbeddedFileWriterZOS) -> u32,
    pub write_byte_chunk: unsafe fn(*mut PlatformEmbeddedFileWriterZOS, *const u8) -> i32,
    pub maybe_emit_unwind_data:
        unsafe fn(*mut PlatformEmbeddedFileWriterZOS, *const i8, *const i8, *const EmbeddedData, *const rt::c_void),
}

pub static PLATFORM_EMBEDDED_FILE_WRITER_ZOS_VTABLE: rt::Const<(rt::VTable<PlatformEmbeddedFileWriterZOSVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PlatformEmbeddedFileWriterZOSVtable {
            destroy: PlatformEmbeddedFileWriterZOS::destroy,
            delete: |p0| unsafe {
                PlatformEmbeddedFileWriterZOS::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            section_text: PlatformEmbeddedFileWriterZOS::section_text,
            section_ro_data: PlatformEmbeddedFileWriterZOS::section_ro_data,
            align_to_code_alignment: PlatformEmbeddedFileWriterZOS::align_to_code_alignment,
            align_to_page_size_if_needed: |p0| unsafe {
                PlatformEmbeddedFileWriterBase::align_to_page_size_if_needed(p0 as *mut PlatformEmbeddedFileWriterBase)
            },
            align_to_data_alignment: PlatformEmbeddedFileWriterZOS::align_to_data_alignment,
            declare_uint32: PlatformEmbeddedFileWriterZOS::declare_uint32,
            declare_symbol_global: PlatformEmbeddedFileWriterZOS::declare_symbol_global,
            declare_label: PlatformEmbeddedFileWriterZOS::declare_label,
            declare_label_prolog: PlatformEmbeddedFileWriterZOS::declare_label_prolog,
            declare_label_epilogue: PlatformEmbeddedFileWriterZOS::declare_label_epilogue,
            source_info: PlatformEmbeddedFileWriterZOS::source_info,
            declare_function_begin: PlatformEmbeddedFileWriterZOS::declare_function_begin,
            declare_function_end: PlatformEmbeddedFileWriterZOS::declare_function_end,
            hex_literal: PlatformEmbeddedFileWriterZOS::hex_literal,
            comment: PlatformEmbeddedFileWriterZOS::comment,
            newline: |p0| unsafe { PlatformEmbeddedFileWriterBase::newline(p0 as *mut PlatformEmbeddedFileWriterBase) },
            file_prologue: PlatformEmbeddedFileWriterZOS::file_prologue,
            declare_external_filename: PlatformEmbeddedFileWriterZOS::declare_external_filename,
            file_epilogue: PlatformEmbeddedFileWriterZOS::file_epilogue,
            indented_data_directive: |p0, p1| unsafe {
                PlatformEmbeddedFileWriterZOS::indented_data_directive(p0, DataDirective::from_raw(p1))
            },
            byte_chunk_data_directive: |p0| unsafe {
                PlatformEmbeddedFileWriterZOS::byte_chunk_data_directive(p0) as u32
            },
            write_byte_chunk: PlatformEmbeddedFileWriterZOS::write_byte_chunk,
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

rt::forward!(PlatformEmbeddedFileWriterZOS as ConstructWithTargetArch: construct(this: *mut Self, target_arch: EmbeddedTargetArch, target_os: EmbeddedTargetOs) = Self::construct);

/// https://www.ibm.com/docs/en/zos/2.1.0?topic=conventions-continuation-lines
/// for length of HLASM statements and continuation.
pub const ASM_MAX_LINE_LEN: i32 = 71;

pub const ASM_CONT_INDENT_LEN: i32 = 15;

pub const ASM_CONT_MAX_LEN: i32 = ASM_MAX_LINE_LEN - ASM_CONT_INDENT_LEN;

pub unsafe fn hlasm_print_line(fp: *mut IOFILE, fmt: *const i8, va_: rt::Varargs) -> i32 {
    rt::local!(buffer, [i8; 4096]);
    let mut offset: i32 = 0;
    let mut ap = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut ap as *mut rt::VaList, va_);
    let mut ret_ = vsnprintf(buffer as *mut i8, rt::len(buffer), fmt, &raw mut ap as *mut __va_list_tag);
    if *(HLASM_PRINT_LINE_INDENT.p() as *mut i8) == 0 {
        rt::memset_inline(
            HLASM_PRINT_LINE_INDENT.p() as *mut rt::c_void,
            b' ' as i32,
            size_of::<[i8; ASM_CONT_INDENT_LEN as usize]>(),
        );
    }
    if ret_ > ASM_MAX_LINE_LEN && (*buffer)[ASM_MAX_LINE_LEN as usize] as u8 != b'\n' {
        offset = offset.wrapping_add(fwrite(
            (buffer as *mut i8).offset(offset as isize) as *const rt::c_void,
            1,
            ASM_MAX_LINE_LEN as usize,
            fp,
        ) as i32);
        // Write continuation mark
        fwrite(c"-\n".as_ptr() as *const rt::c_void, 1, 2, fp);
        ret_ -= ASM_MAX_LINE_LEN;
        while ret_ > ASM_CONT_MAX_LEN {
            // indent by ASM_CONT_INDENT_LEN
            fwrite(HLASM_PRINT_LINE_INDENT.p() as *const rt::c_void, 1, ASM_CONT_INDENT_LEN as usize, fp);
            offset = offset.wrapping_add(fwrite(
                (buffer as *mut i8).offset(offset as isize) as *const rt::c_void,
                1,
                ASM_CONT_MAX_LEN as usize,
                fp,
            ) as i32);
            // write continuation mark
            fwrite(c"-\n".as_ptr() as *const rt::c_void, 1, 2, fp);
            ret_ -= ASM_CONT_MAX_LEN;
        }
        if ret_ > 0 {
            // indent ASM_CONT_INDENT_LEN blanks
            fwrite(HLASM_PRINT_LINE_INDENT.p() as *const rt::c_void, 1, ASM_CONT_INDENT_LEN as usize, fp);
            offset = offset.wrapping_add(fwrite(
                (buffer as *mut i8).offset(offset as isize) as *const rt::c_void,
                1,
                ret_ as usize,
                fp,
            ) as i32);
        }
    } else {
        offset = offset.wrapping_add(fwrite(
            (buffer as *mut i8).offset(offset as isize) as *const rt::c_void,
            1,
            ret_ as usize,
            fp,
        ) as i32);
    }
    ret_
}

pub static HLASM_PRINT_LINE_INDENT: rt::Global<[i8; ASM_CONT_INDENT_LEN as usize]> = rt::Global::zeroed();

impl PlatformEmbeddedFileWriterZOS {
    pub unsafe fn declare_label_prolog(this: *mut Self, name: *const i8) {
        rt::fprintf((*this).base.fp, c"&suffix SETA &suffix+1\nCEECWSA LOCTR\nAL&suffix ALIAS C'%s'\nC_WSA64 CATTR DEFLOAD,RMODE(64),PART(AL&suffix)\nAL&suffix XATTR REF(DATA),LINKAGE(XPLINK),SCOPE(EXPORT)\n".as_ptr(), rt::va!(name));
    }

    pub unsafe fn declare_label_epilogue(this: *mut Self) {
        rt::fprintf((*this).base.fp, c"C_WSA64 CATTR PART(PART1)\nLBL&suffix DC AD(AL&suffix)\n".as_ptr(), rt::va!());
    }

    pub unsafe fn declare_uint32(this: *mut Self, name: *const i8, value: u32) {
        Self::declare_symbol_global(this, name);
        rt::fprintf((*this).base.fp, c"&suffix SETA &suffix+1\nCEECWSA LOCTR\nAL&suffix ALIAS C'%s'\nC_WSA64 CATTR DEFLOAD,RMODE(64),PART(AL&suffix)\nAL&suffix XATTR REF(DATA),LINKAGE(XPLINK),SCOPE(EXPORT)\n DC F'%d'\nC_WSA64 CATTR PART(PART1)\nLBL&suffix DC AD(AL&suffix)\n".as_ptr(), rt::va!(name, value));
    }

    pub unsafe fn declare_symbol_global(this: *mut Self, name: *const i8) {
        hlasm_print_line((*this).base.fp, c"* Global Symbol %s\n".as_ptr(), rt::va!(name));
    }

    pub unsafe fn align_to_code_alignment(this: *mut Self) {
        // No code alignment required.
    }

    pub unsafe fn align_to_data_alignment(this: *mut Self) {
        // No data alignment required.
    }

    pub unsafe fn comment(this: *mut Self, string: *const i8) {
        hlasm_print_line((*this).base.fp, c"* %s\n".as_ptr(), rt::va!(string));
    }

    pub unsafe fn declare_label(this: *mut Self, name: *const i8) {
        hlasm_print_line((*this).base.fp, c"*--------------------------------------------\n".as_ptr(), rt::va!());
        hlasm_print_line((*this).base.fp, c"* Label %s\n".as_ptr(), rt::va!(name));
        hlasm_print_line((*this).base.fp, c"*--------------------------------------------\n".as_ptr(), rt::va!());
        hlasm_print_line((*this).base.fp, c"%s DS 0H\n".as_ptr(), rt::va!(name));
    }

    pub unsafe fn source_info(this: *mut Self, fileid: i32, filename: *const i8, line: i32) {
        hlasm_print_line((*this).base.fp, c"* line %d \"%s\"\n".as_ptr(), rt::va!(line, filename));
    }

    pub unsafe fn declare_function_begin(this: *mut Self, name: *const i8, size: u32) {
        hlasm_print_line((*this).base.fp, c"*--------------------------------------------\n".as_ptr(), rt::va!());
        hlasm_print_line((*this).base.fp, c"* Builtin %s\n".as_ptr(), rt::va!(name));
        hlasm_print_line((*this).base.fp, c"*--------------------------------------------\n".as_ptr(), rt::va!());
        hlasm_print_line((*this).base.fp, c"%s DS 0H\n".as_ptr(), rt::va!(name));
    }

    pub unsafe fn declare_function_end(this: *mut Self, name: *const i8) {
        // Not used.
    }

    pub unsafe fn hex_literal(this: *mut Self, value: usize) -> i32 {
        // The cast is because some platforms define uint64_t as unsigned long long,
        // while others (e.g. z/OS) define it as unsigned long.
        rt::fprintf((*this).base.fp, c"%.16lx".as_ptr(), rt::va!(value))
    }

    pub unsafe fn file_prologue(this: *mut Self) {
        rt::fprintf(
            (*this).base.fp,
            c"&C SETC 'embed'\n SYSSTATE AMODE64=YES\n&C csect\n&C amode 64\n&C rmode 64\n".as_ptr(),
            rt::va!(),
        );
    }

    pub unsafe fn declare_external_filename(this: *mut Self, fileid: i32, filename: *const i8) {
        // Not used.
    }

    pub unsafe fn file_epilogue(this: *mut Self) { rt::fprintf((*this).base.fp, c" end\n".as_ptr(), rt::va!()); }

    pub unsafe fn indented_data_directive(this: *mut Self, directive: DataDirective) -> i32 {
        // Not used.
        0
    }

    pub unsafe fn byte_chunk_data_directive(this: *const Self) -> DataDirective { DataDirective::Quad }

    pub unsafe fn write_byte_chunk(this: *mut Self, data: *const u8) -> i32 {
        rt::dcheck!(matches!(Self::byte_chunk_data_directive(this), DataDirective::Quad));
        let quad_ptr = data as *const usize;
        Self::hex_literal(this, *quad_ptr)
    }

    pub unsafe fn section_text(this: *mut Self) {
        // Not used.
    }

    pub unsafe fn section_ro_data(this: *mut Self) {
        // Not used.
    }
}
