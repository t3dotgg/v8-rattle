// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/embedded/platform-embedded-file-writer-zos.cc, src/snapshot/embedded/platform-embedded-file-writer-zos.h

use crate::builtin::__va_list_tag;
use crate::imports::fwrite;
use crate::lib::x86_64_linux_gnu::bits::stdio2::vsnprintf;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::snapshot::embedded::platform_embedded_file_writer_base::{
    DataDirective, EmbeddedTargetArch, EmbeddedTargetOs, PlatformEmbeddedFileWriterBase, kQuad,
};

/// https://www.ibm.com/docs/en/zos/2.1.0?topic=conventions-continuation-lines
/// for length of HLASM statements and continuation.
pub const kAsmMaxLineLen: i32 = 71;

pub const kAsmContIndentLen: i32 = 15;

pub const kAsmContMaxLen: i32 = kAsmMaxLineLen - kAsmContIndentLen;

pub unsafe fn hlasmPrintLine(fp: *mut _IO_FILE, fmt: *const i8, va_: rt::Varargs) -> i32 {
    rt::local!(buffer, [i8; 4096]);
    let mut offset: i32 = 0;
    let mut ap = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut ap as *mut rt::VaList, va_);
    let mut ret_ = vsnprintf(buffer as *mut i8, size_of::<[i8; 4096]>(), fmt, &raw mut ap as *mut __va_list_tag);
    if *(hlasmPrintLine_indent.p() as *mut i8) == 0 {
        rt::memset_inline(
            hlasmPrintLine_indent.p() as *mut rt::c_void,
            b' ' as i32,
            size_of::<[i8; kAsmContIndentLen as usize]>(),
        );
    }
    if ret_ > kAsmMaxLineLen && (*buffer)[71] as u8 != b'\n' {
        offset = offset.wrapping_add(fwrite(
            (buffer as *mut i8).offset(offset as isize) as *const rt::c_void,
            1,
            kAsmMaxLineLen as usize,
            fp,
        ) as i32);
        // Write continuation mark
        fwrite(c"-\n".as_ptr() as *const rt::c_void, 1, 2, fp);
        ret_ = ret_.wrapping_sub(kAsmMaxLineLen);
        while ret_ > kAsmContMaxLen {
            // indent by kAsmContIndentLen
            fwrite(hlasmPrintLine_indent.p() as *const rt::c_void, 1, kAsmContIndentLen as usize, fp);
            offset = offset.wrapping_add(fwrite(
                (buffer as *mut i8).offset(offset as isize) as *const rt::c_void,
                1,
                kAsmContMaxLen as usize,
                fp,
            ) as i32);
            // write continuation mark
            fwrite(c"-\n".as_ptr() as *const rt::c_void, 1, 2, fp);
            ret_ = ret_.wrapping_sub(kAsmContMaxLen);
        }
        if ret_ > 0 {
            // indent kAsmContIndentLen blanks
            fwrite(hlasmPrintLine_indent.p() as *const rt::c_void, 1, kAsmContIndentLen as usize, fp);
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

pub static hlasmPrintLine_indent: rt::Global<[i8; kAsmContIndentLen as usize]> = rt::Global::zeroed();

impl PlatformEmbeddedFileWriterZOS {
    pub unsafe fn DeclareLabelProlog(this: *mut Self, name: *const i8) {
        rt::fprintf((*this).base.fp_, c"&suffix SETA &suffix+1\nCEECWSA LOCTR\nAL&suffix ALIAS C'%s'\nC_WSA64 CATTR DEFLOAD,RMODE(64),PART(AL&suffix)\nAL&suffix XATTR REF(DATA),LINKAGE(XPLINK),SCOPE(EXPORT)\n".as_ptr(), rt::va!(name));
    }

    pub unsafe fn DeclareLabelEpilogue(this: *mut Self) {
        rt::fprintf((*this).base.fp_, c"C_WSA64 CATTR PART(PART1)\nLBL&suffix DC AD(AL&suffix)\n".as_ptr(), rt::va!());
    }

    pub unsafe fn DeclareUint32(this: *mut Self, name: *const i8, value: u32) {
        Self::DeclareSymbolGlobal(this, name);
        rt::fprintf((*this).base.fp_, c"&suffix SETA &suffix+1\nCEECWSA LOCTR\nAL&suffix ALIAS C'%s'\nC_WSA64 CATTR DEFLOAD,RMODE(64),PART(AL&suffix)\nAL&suffix XATTR REF(DATA),LINKAGE(XPLINK),SCOPE(EXPORT)\n DC F'%d'\nC_WSA64 CATTR PART(PART1)\nLBL&suffix DC AD(AL&suffix)\n".as_ptr(), rt::va!(name, value));
    }

    pub unsafe fn DeclareSymbolGlobal(this: *mut Self, name: *const i8) {
        hlasmPrintLine((*this).base.fp_, c"* Global Symbol %s\n".as_ptr(), rt::va!(name));
    }

    pub unsafe fn AlignToCodeAlignment(this: *mut Self) {
        // No code alignment required.
    }

    pub unsafe fn AlignToDataAlignment(this: *mut Self) {
        // No data alignment required.
    }

    pub unsafe fn Comment(this: *mut Self, string: *const i8) {
        hlasmPrintLine((*this).base.fp_, c"* %s\n".as_ptr(), rt::va!(string));
    }

    pub unsafe fn DeclareLabel(this: *mut Self, name: *const i8) {
        hlasmPrintLine((*this).base.fp_, c"*--------------------------------------------\n".as_ptr(), rt::va!());
        hlasmPrintLine((*this).base.fp_, c"* Label %s\n".as_ptr(), rt::va!(name));
        hlasmPrintLine((*this).base.fp_, c"*--------------------------------------------\n".as_ptr(), rt::va!());
        hlasmPrintLine((*this).base.fp_, c"%s DS 0H\n".as_ptr(), rt::va!(name));
    }

    pub unsafe fn SourceInfo(this: *mut Self, fileid: i32, filename: *const i8, line: i32) {
        hlasmPrintLine((*this).base.fp_, c"* line %d \"%s\"\n".as_ptr(), rt::va!(line, filename));
    }

    pub unsafe fn DeclareFunctionBegin(this: *mut Self, name: *const i8, size: u32) {
        hlasmPrintLine((*this).base.fp_, c"*--------------------------------------------\n".as_ptr(), rt::va!());
        hlasmPrintLine((*this).base.fp_, c"* Builtin %s\n".as_ptr(), rt::va!(name));
        hlasmPrintLine((*this).base.fp_, c"*--------------------------------------------\n".as_ptr(), rt::va!());
        hlasmPrintLine((*this).base.fp_, c"%s DS 0H\n".as_ptr(), rt::va!(name));
    }

    pub unsafe fn DeclareFunctionEnd(this: *mut Self, name: *const i8) {
        // Not used.
    }

    pub unsafe fn HexLiteral(this: *mut Self, value: usize) -> i32 {
        // The cast is because some platforms define uint64_t as unsigned long long,
        // while others (e.g. z/OS) define it as unsigned long.
        rt::fprintf((*this).base.fp_, c"%.16lx".as_ptr(), rt::va!(value))
    }

    pub unsafe fn FilePrologue(this: *mut Self) {
        rt::fprintf(
            (*this).base.fp_,
            c"&C SETC 'embed'\n SYSSTATE AMODE64=YES\n&C csect\n&C amode 64\n&C rmode 64\n".as_ptr(),
            rt::va!(),
        );
    }

    pub unsafe fn DeclareExternalFilename(this: *mut Self, fileid: i32, filename: *const i8) {
        // Not used.
    }

    pub unsafe fn FileEpilogue(this: *mut Self) { rt::fprintf((*this).base.fp_, c" end\n".as_ptr(), rt::va!()); }

    pub unsafe fn IndentedDataDirective(this: *mut Self, directive: DataDirective) -> i32 {
        // Not used.
        0
    }

    pub unsafe fn ByteChunkDataDirective(this: *const Self) -> DataDirective { kQuad }

    pub unsafe fn WriteByteChunk(this: *mut Self, data: *const u8) -> i32 {
        let quad_ptr = data as *const usize;
        Self::HexLiteral(this, *quad_ptr)
    }

    pub unsafe fn SectionText(this: *mut Self) {
        // Not used.
    }

    pub unsafe fn SectionRoData(this: *mut Self) {
        // Not used.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformEmbeddedFileWriterZOS {
    pub base: PlatformEmbeddedFileWriterBase,
    pub target_arch_: EmbeddedTargetArch,
    pub target_os_: EmbeddedTargetOs,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformEmbeddedFileWriterZOS_vtable {
    pub destroy: unsafe fn(*mut PlatformEmbeddedFileWriterZOS),
    pub delete: unsafe fn(*mut PlatformEmbeddedFileWriterZOS),
    pub SectionText: unsafe fn(*mut PlatformEmbeddedFileWriterZOS),
    pub SectionRoData: unsafe fn(*mut PlatformEmbeddedFileWriterZOS),
    pub AlignToCodeAlignment: unsafe fn(*mut PlatformEmbeddedFileWriterZOS),
    pub AlignToPageSizeIfNeeded: unsafe fn(*mut PlatformEmbeddedFileWriterZOS),
    pub AlignToDataAlignment: unsafe fn(*mut PlatformEmbeddedFileWriterZOS),
    pub DeclareUint32: unsafe fn(*mut PlatformEmbeddedFileWriterZOS, *const i8, u32),
    pub DeclareSymbolGlobal: unsafe fn(*mut PlatformEmbeddedFileWriterZOS, *const i8),
    pub DeclareLabel: unsafe fn(*mut PlatformEmbeddedFileWriterZOS, *const i8),
    pub DeclareLabelProlog: unsafe fn(*mut PlatformEmbeddedFileWriterZOS, *const i8),
    pub DeclareLabelEpilogue: unsafe fn(*mut PlatformEmbeddedFileWriterZOS),
    pub SourceInfo: unsafe fn(*mut PlatformEmbeddedFileWriterZOS, i32, *const i8, i32),
    pub DeclareFunctionBegin: unsafe fn(*mut PlatformEmbeddedFileWriterZOS, *const i8, u32),
    pub DeclareFunctionEnd: unsafe fn(*mut PlatformEmbeddedFileWriterZOS, *const i8),
    pub HexLiteral: unsafe fn(*mut PlatformEmbeddedFileWriterZOS, usize) -> i32,
    pub Comment: unsafe fn(*mut PlatformEmbeddedFileWriterZOS, *const i8),
    pub Newline: unsafe fn(*mut PlatformEmbeddedFileWriterZOS),
    pub FilePrologue: unsafe fn(*mut PlatformEmbeddedFileWriterZOS),
    pub DeclareExternalFilename: unsafe fn(*mut PlatformEmbeddedFileWriterZOS, i32, *const i8),
    pub FileEpilogue: unsafe fn(*mut PlatformEmbeddedFileWriterZOS),
    pub IndentedDataDirective: unsafe fn(*mut PlatformEmbeddedFileWriterZOS, DataDirective) -> i32,
    pub ByteChunkDataDirective: unsafe fn(*const PlatformEmbeddedFileWriterZOS) -> DataDirective,
    pub WriteByteChunk: unsafe fn(*mut PlatformEmbeddedFileWriterZOS, *const u8) -> i32,
    pub MaybeEmitUnwindData:
        unsafe fn(*mut PlatformEmbeddedFileWriterZOS, *const i8, *const i8, *const EmbeddedData, *const rt::c_void),
}

pub static PlatformEmbeddedFileWriterZOS_VTABLE: rt::Const<(rt::VTable<PlatformEmbeddedFileWriterZOS_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PlatformEmbeddedFileWriterZOS_vtable {
            destroy: PlatformEmbeddedFileWriterZOS::dtor,
            delete: |p0| unsafe {
                PlatformEmbeddedFileWriterZOS::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SectionText: PlatformEmbeddedFileWriterZOS::SectionText,
            SectionRoData: PlatformEmbeddedFileWriterZOS::SectionRoData,
            AlignToCodeAlignment: PlatformEmbeddedFileWriterZOS::AlignToCodeAlignment,
            AlignToPageSizeIfNeeded: |p0| unsafe {
                PlatformEmbeddedFileWriterBase::AlignToPageSizeIfNeeded(p0 as *mut PlatformEmbeddedFileWriterBase)
            },
            AlignToDataAlignment: PlatformEmbeddedFileWriterZOS::AlignToDataAlignment,
            DeclareUint32: PlatformEmbeddedFileWriterZOS::DeclareUint32,
            DeclareSymbolGlobal: PlatformEmbeddedFileWriterZOS::DeclareSymbolGlobal,
            DeclareLabel: PlatformEmbeddedFileWriterZOS::DeclareLabel,
            DeclareLabelProlog: PlatformEmbeddedFileWriterZOS::DeclareLabelProlog,
            DeclareLabelEpilogue: PlatformEmbeddedFileWriterZOS::DeclareLabelEpilogue,
            SourceInfo: PlatformEmbeddedFileWriterZOS::SourceInfo,
            DeclareFunctionBegin: PlatformEmbeddedFileWriterZOS::DeclareFunctionBegin,
            DeclareFunctionEnd: PlatformEmbeddedFileWriterZOS::DeclareFunctionEnd,
            HexLiteral: PlatformEmbeddedFileWriterZOS::HexLiteral,
            Comment: PlatformEmbeddedFileWriterZOS::Comment,
            Newline: |p0| unsafe { PlatformEmbeddedFileWriterBase::Newline(p0 as *mut PlatformEmbeddedFileWriterBase) },
            FilePrologue: PlatformEmbeddedFileWriterZOS::FilePrologue,
            DeclareExternalFilename: PlatformEmbeddedFileWriterZOS::DeclareExternalFilename,
            FileEpilogue: PlatformEmbeddedFileWriterZOS::FileEpilogue,
            IndentedDataDirective: PlatformEmbeddedFileWriterZOS::IndentedDataDirective,
            ByteChunkDataDirective: PlatformEmbeddedFileWriterZOS::ByteChunkDataDirective,
            WriteByteChunk: PlatformEmbeddedFileWriterZOS::WriteByteChunk,
            MaybeEmitUnwindData: |p0, p1, p2, p3, p4| unsafe {
                PlatformEmbeddedFileWriterBase::MaybeEmitUnwindData(
                    p0 as *mut PlatformEmbeddedFileWriterBase,
                    p1,
                    p2,
                    p3,
                    p4,
                )
            },
        },
    },));

impl PlatformEmbeddedFileWriterZOS {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        PlatformEmbeddedFileWriterBase::dtor(this as *mut PlatformEmbeddedFileWriterBase);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, target_arch: EmbeddedTargetArch, target_os: EmbeddedTargetOs) {
        *(this as *mut PlatformEmbeddedFileWriterBase) = PlatformEmbeddedFileWriterBase::new();
        (*this).base.vptr = &raw const PlatformEmbeddedFileWriterZOS_VTABLE.0.0.slots as *const rt::Table;
        (*this).target_arch_ = target_arch;
        (*this).target_os_ = target_os;
    }
}
