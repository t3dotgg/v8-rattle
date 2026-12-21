// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/embedded/platform-embedded-file-writer-zos.cc, src/snapshot/embedded/platform-embedded-file-writer-zos.h

use std::ptr;
use crate::builtin::__va_list_tag;
use crate::imports::fwrite;
use crate::lib::x86_64_linux_gnu::bits::stdio2::vsnprintf;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::snapshot::embedded::platform_embedded_file_writer_base::{
    DataDirective, EmbeddedTargetArch, EmbeddedTargetOs, PlatformEmbeddedFileWriterBase,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformEmbeddedFileWriterZOS {
    pub base: PlatformEmbeddedFileWriterBase,
    pub target_arch: EmbeddedTargetArch,
    pub target_os: EmbeddedTargetOs,
}

rt::derives!(PlatformEmbeddedFileWriterZOS, base: PlatformEmbeddedFileWriterBase);

impl PlatformEmbeddedFileWriterZOS {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<PlatformEmbeddedFileWriterZOSVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { PlatformEmbeddedFileWriterBase::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, target_arch: EmbeddedTargetArch, target_os: EmbeddedTargetOs) {
        *self.p().cast::<PlatformEmbeddedFileWriterBase>().m() = PlatformEmbeddedFileWriterBase::new();
        self.m().vptr = Ptr::new(rt::table!(PLATFORM_EMBEDDED_FILE_WRITER_ZOS_VTABLE));
        self.m().target_arch = target_arch;
        self.m().target_os = target_os;
        rt::dcheck!(matches!(self.target_os, EmbeddedTargetOs::ZOS));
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
            declare_label_prolog: |p0, p1| unsafe { (*p0).declare_label_prolog(Ptr::new(p1)) },
            declare_label_epilogue: |p0| unsafe { (*p0).declare_label_epilogue() },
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
                Ptr::new(p0 as *mut PlatformEmbeddedFileWriterBase).maybe_emit_unwind_data(
                    Ptr::new(p1),
                    Ptr::new(p2),
                    Ptr::new(p3),
                    Ptr::new(p4),
                )
            },
        },
    },));

/// https://www.ibm.com/docs/en/zos/2.1.0?topic=conventions-continuation-lines
/// for length of HLASM statements and continuation.
pub const ASM_MAX_LINE_LEN: i32 = 71;

pub const ASM_CONT_INDENT_LEN: i32 = 15;

pub const ASM_CONT_MAX_LEN: i32 = ASM_MAX_LINE_LEN - ASM_CONT_INDENT_LEN;

pub unsafe fn hlasm_print_line(fp: Ptr<IOFILE>, fmt: Ptr<i8>, va_: rt::Varargs) -> i32 {
    rt::local!(buffer, [i8; 4096]);
    let mut offset: i32 = 0;
    let mut ap = rt::room!([__va_list_tag; 1]);
    rt::va_start(ap.p().cast::<rt::VaList>(), va_);
    let mut ret_ = vsnprintf(buffer.raw() as *mut i8, rt::len(buffer), fmt.raw(), ap.p().raw() as *mut __va_list_tag);
    if *HLASM_PRINT_LINE_INDENT.p().cast::<i8>() == 0 {
        rt::memset_inline(
            HLASM_PRINT_LINE_INDENT.p().cast::<rt::c_void>(),
            b' ' as i32,
            size_of::<[i8; ASM_CONT_INDENT_LEN as usize]>(),
        );
    }
    if ret_ > ASM_MAX_LINE_LEN && buffer[ASM_MAX_LINE_LEN as usize] as u8 != b'\n' {
        offset = offset.wrapping_add(fwrite(
            buffer.cast::<i8>().offset(offset as isize).raw() as *const rt::c_void,
            1,
            ASM_MAX_LINE_LEN as usize,
            fp.raw(),
        ) as i32);
        // Write continuation mark
        fwrite(c"-\n".as_ptr() as *const rt::c_void, 1, 2, fp.raw());
        ret_ -= ASM_MAX_LINE_LEN;
        while ret_ > ASM_CONT_MAX_LEN {
            // indent by ASM_CONT_INDENT_LEN
            fwrite(HLASM_PRINT_LINE_INDENT.p().raw() as *const rt::c_void, 1, ASM_CONT_INDENT_LEN as usize, fp.raw());
            offset = offset.wrapping_add(fwrite(
                buffer.cast::<i8>().offset(offset as isize).raw() as *const rt::c_void,
                1,
                ASM_CONT_MAX_LEN as usize,
                fp.raw(),
            ) as i32);
            // write continuation mark
            fwrite(c"-\n".as_ptr() as *const rt::c_void, 1, 2, fp.raw());
            ret_ -= ASM_CONT_MAX_LEN;
        }
        if ret_ > 0 {
            // indent ASM_CONT_INDENT_LEN blanks
            fwrite(HLASM_PRINT_LINE_INDENT.p().raw() as *const rt::c_void, 1, ASM_CONT_INDENT_LEN as usize, fp.raw());
            offset = offset.wrapping_add(fwrite(
                buffer.cast::<i8>().offset(offset as isize).raw() as *const rt::c_void,
                1,
                ret_ as usize,
                fp.raw(),
            ) as i32);
        }
    } else {
        offset = offset.wrapping_add(fwrite(
            buffer.cast::<i8>().offset(offset as isize).raw() as *const rt::c_void,
            1,
            ret_ as usize,
            fp.raw(),
        ) as i32);
    }
    ret_
}

pub static HLASM_PRINT_LINE_INDENT: rt::Global<[i8; ASM_CONT_INDENT_LEN as usize]> = rt::Global::zeroed();

impl PlatformEmbeddedFileWriterZOS {
    pub unsafe fn declare_label_prolog(&self, name: Ptr<i8>) {
        rt::fprintf(self.fp, c"&suffix SETA &suffix+1\nCEECWSA LOCTR\nAL&suffix ALIAS C'%s'\nC_WSA64 CATTR DEFLOAD,RMODE(64),PART(AL&suffix)\nAL&suffix XATTR REF(DATA),LINKAGE(XPLINK),SCOPE(EXPORT)\n".p(), rt::va!(name));
    }

    pub unsafe fn declare_label_epilogue(&self) {
        rt::fprintf(self.fp, c"C_WSA64 CATTR PART(PART1)\nLBL&suffix DC AD(AL&suffix)\n".p(), rt::va!());
    }

    pub unsafe fn declare_uint32(&self, name: Ptr<i8>, value: u32) {
        self.declare_symbol_global(name);
        rt::fprintf(self.fp, c"&suffix SETA &suffix+1\nCEECWSA LOCTR\nAL&suffix ALIAS C'%s'\nC_WSA64 CATTR DEFLOAD,RMODE(64),PART(AL&suffix)\nAL&suffix XATTR REF(DATA),LINKAGE(XPLINK),SCOPE(EXPORT)\n DC F'%d'\nC_WSA64 CATTR PART(PART1)\nLBL&suffix DC AD(AL&suffix)\n".p(), rt::va!(name, value));
    }

    pub unsafe fn declare_symbol_global(&self, name: Ptr<i8>) {
        hlasm_print_line(self.fp, c"* Global Symbol %s\n".p(), rt::va!(name));
    }

    pub unsafe fn align_to_code_alignment(&self) {
        // No code alignment required.
    }

    pub unsafe fn align_to_data_alignment(&self) {
        // No data alignment required.
    }

    pub unsafe fn comment(&self, string: Ptr<i8>) { hlasm_print_line(self.fp, c"* %s\n".p(), rt::va!(string)); }

    pub unsafe fn declare_label(&self, name: Ptr<i8>) {
        hlasm_print_line(self.fp, c"*--------------------------------------------\n".p(), rt::va!());
        hlasm_print_line(self.fp, c"* Label %s\n".p(), rt::va!(name));
        hlasm_print_line(self.fp, c"*--------------------------------------------\n".p(), rt::va!());
        hlasm_print_line(self.fp, c"%s DS 0H\n".p(), rt::va!(name));
    }

    pub unsafe fn source_info(&self, fileid: i32, filename: Ptr<i8>, line: i32) {
        hlasm_print_line(self.fp, c"* line %d \"%s\"\n".p(), rt::va!(line, filename));
    }

    pub unsafe fn declare_function_begin(&self, name: Ptr<i8>, size: u32) {
        hlasm_print_line(self.fp, c"*--------------------------------------------\n".p(), rt::va!());
        hlasm_print_line(self.fp, c"* Builtin %s\n".p(), rt::va!(name));
        hlasm_print_line(self.fp, c"*--------------------------------------------\n".p(), rt::va!());
        hlasm_print_line(self.fp, c"%s DS 0H\n".p(), rt::va!(name));
    }

    pub unsafe fn declare_function_end(&self, name: Ptr<i8>) {
        // Not used.
    }

    pub unsafe fn hex_literal(&self, value: usize) -> i32 {
        // The cast is because some platforms define uint64_t as unsigned long long,
        // while others (e.g. z/OS) define it as unsigned long.
        rt::fprintf(self.fp, c"%.16lx".p(), rt::va!(value))
    }

    pub unsafe fn file_prologue(&self) {
        rt::fprintf(
            self.fp,
            c"&C SETC 'embed'\n SYSSTATE AMODE64=YES\n&C csect\n&C amode 64\n&C rmode 64\n".p(),
            rt::va!(),
        );
    }

    pub unsafe fn declare_external_filename(&self, fileid: i32, filename: Ptr<i8>) {
        // Not used.
    }

    pub unsafe fn file_epilogue(&self) { rt::fprintf(self.fp, c" end\n".p(), rt::va!()); }

    pub unsafe fn indented_data_directive(&self, directive: DataDirective) -> i32 {
        // Not used.
        0
    }

    pub unsafe fn byte_chunk_data_directive(&self) -> DataDirective { DataDirective::Quad }

    pub unsafe fn write_byte_chunk(&self, data: Ptr<u8>) -> i32 {
        rt::dcheck!(matches!(self.byte_chunk_data_directive(), DataDirective::Quad));
        let quad_ptr = data.cast::<usize>();
        self.hex_literal(*quad_ptr)
    }

    pub unsafe fn section_text(&self) {
        // Not used.
    }

    pub unsafe fn section_ro_data(&self) {
        // Not used.
    }
}
