// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/embedded/platform-embedded-file-writer-aix.cc, src/snapshot/embedded/platform-embedded-file-writer-aix.h

use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::kCodeAlignmentBits;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::snapshot::embedded::platform_embedded_file_writer_base::{
    DataDirective, EmbeddedTargetArch, EmbeddedTargetOs, PlatformEmbeddedFileWriterBase, kByte, kLong, kQuad,
};

pub unsafe fn DirectiveAsString(directive: DataDirective) -> *const i8 {
    match directive {
        kByte => c".byte".as_ptr(),
        kLong => c".long".as_ptr(),
        kQuad => c".llong".as_ptr(),
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

impl PlatformEmbeddedFileWriterAIX {
    pub unsafe fn SectionText(this: *mut Self) {
        rt::fprintf((*this).base.fp_, c".csect [GL], 6\n".as_ptr(), rt::va!());
    }

    pub unsafe fn SectionRoData(this: *mut Self) { rt::fprintf((*this).base.fp_, c".csect[RO]\n".as_ptr(), rt::va!()); }

    pub unsafe fn DeclareUint32(this: *mut Self, name: *const i8, value: u32) {
        Self::DeclareSymbolGlobal(this, name);
        rt::fprintf((*this).base.fp_, c".align 2\n".as_ptr(), rt::va!());
        rt::fprintf((*this).base.fp_, c"%s:\n".as_ptr(), rt::va!(name));
        Self::IndentedDataDirective(this, kLong);
        rt::fprintf((*this).base.fp_, c"%d\n".as_ptr(), rt::va!(value));
        PlatformEmbeddedFileWriterBase::Newline(this as *mut PlatformEmbeddedFileWriterBase);
    }

    pub unsafe fn DeclareSymbolGlobal(this: *mut Self, name: *const i8) {
        // These symbols are not visible outside of the final binary, this allows for
        // reduced binary size, and less work for the dynamic linker.
        rt::fprintf((*this).base.fp_, c".globl %s, hidden\n".as_ptr(), rt::va!(name));
    }

    pub unsafe fn AlignToCodeAlignment(this: *mut Self) {
        rt::fprintf((*this).base.fp_, c".align %d\n".as_ptr(), rt::va!(kCodeAlignmentBits));
    }

    pub unsafe fn AlignToDataAlignment(this: *mut Self) {
        const { assert!(1 << 3 >= InstructionStream::kMetadataAlignment) };
        rt::fprintf((*this).base.fp_, c".align 3\n".as_ptr(), rt::va!());
    }

    pub unsafe fn Comment(this: *mut Self, string: *const i8) {
        rt::fprintf((*this).base.fp_, c"// %s\n".as_ptr(), rt::va!(string));
    }

    pub unsafe fn DeclareLabel(this: *mut Self, name: *const i8) {
        // .global is required on AIX, if the label is used/referenced in another file
        // later to be linked.
        rt::fprintf((*this).base.fp_, c".globl %s\n".as_ptr(), rt::va!(name));
        rt::fprintf((*this).base.fp_, c"%s:\n".as_ptr(), rt::va!(name));
    }

    pub unsafe fn SourceInfo(this: *mut Self, fileid: i32, filename: *const i8, line: i32) {
        rt::fprintf((*this).base.fp_, c".xline %d, \"%s\"\n".as_ptr(), rt::va!(line, filename));
    }

    /// TODO(mmarchini): investigate emitting size annotations for AIX
    pub unsafe fn DeclareFunctionBegin(this: *mut Self, name: *const i8, size: u32) {
        PlatformEmbeddedFileWriterBase::Newline(this as *mut PlatformEmbeddedFileWriterBase);
        rt::fprintf((*this).base.fp_, c".csect %s[DS]\n".as_ptr(), rt::va!(name)); // function descriptor
        rt::fprintf((*this).base.fp_, c"%s:\n".as_ptr(), rt::va!(name));
        rt::fprintf((*this).base.fp_, c".llong .%s, 0, 0\n".as_ptr(), rt::va!(name));
        Self::SectionText(this);
        rt::fprintf((*this).base.fp_, c".%s:\n".as_ptr(), rt::va!(name));
    }

    pub unsafe fn DeclareFunctionEnd(this: *mut Self, name: *const i8) {}

    pub unsafe fn FilePrologue(this: *mut Self) {}

    pub unsafe fn DeclareExternalFilename(this: *mut Self, fileid: i32, filename: *const i8) {
        // File name cannot be declared with an identifier on AIX.
        // We use the SourceInfo method to emit debug info in
        // .xline <line-number> <file-name> format.
    }

    pub unsafe fn FileEpilogue(this: *mut Self) {}

    pub unsafe fn IndentedDataDirective(this: *mut Self, directive: DataDirective) -> i32 {
        rt::fprintf((*this).base.fp_, c"  %s ".as_ptr(), rt::va!(DirectiveAsString(directive)))
    }

    pub unsafe fn ByteChunkDataDirective(this: *const Self) -> DataDirective {
        // PPC uses a fixed 4 byte instruction set, using .long
        // to prevent any unnecessary padding.
        kLong
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformEmbeddedFileWriterAIX {
    pub base: PlatformEmbeddedFileWriterBase,
    pub target_arch_: EmbeddedTargetArch,
    pub target_os_: EmbeddedTargetOs,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformEmbeddedFileWriterAIX_vtable {
    pub destroy: unsafe fn(*mut PlatformEmbeddedFileWriterAIX),
    pub delete: unsafe fn(*mut PlatformEmbeddedFileWriterAIX),
    pub SectionText: unsafe fn(*mut PlatformEmbeddedFileWriterAIX),
    pub SectionRoData: unsafe fn(*mut PlatformEmbeddedFileWriterAIX),
    pub AlignToCodeAlignment: unsafe fn(*mut PlatformEmbeddedFileWriterAIX),
    pub AlignToPageSizeIfNeeded: unsafe fn(*mut PlatformEmbeddedFileWriterAIX),
    pub AlignToDataAlignment: unsafe fn(*mut PlatformEmbeddedFileWriterAIX),
    pub DeclareUint32: unsafe fn(*mut PlatformEmbeddedFileWriterAIX, *const i8, u32),
    pub DeclareSymbolGlobal: unsafe fn(*mut PlatformEmbeddedFileWriterAIX, *const i8),
    pub DeclareLabel: unsafe fn(*mut PlatformEmbeddedFileWriterAIX, *const i8),
    pub DeclareLabelProlog: unsafe fn(*mut PlatformEmbeddedFileWriterAIX, *const i8),
    pub DeclareLabelEpilogue: unsafe fn(*mut PlatformEmbeddedFileWriterAIX),
    pub SourceInfo: unsafe fn(*mut PlatformEmbeddedFileWriterAIX, i32, *const i8, i32),
    pub DeclareFunctionBegin: unsafe fn(*mut PlatformEmbeddedFileWriterAIX, *const i8, u32),
    pub DeclareFunctionEnd: unsafe fn(*mut PlatformEmbeddedFileWriterAIX, *const i8),
    pub HexLiteral: unsafe fn(*mut PlatformEmbeddedFileWriterAIX, usize) -> i32,
    pub Comment: unsafe fn(*mut PlatformEmbeddedFileWriterAIX, *const i8),
    pub Newline: unsafe fn(*mut PlatformEmbeddedFileWriterAIX),
    pub FilePrologue: unsafe fn(*mut PlatformEmbeddedFileWriterAIX),
    pub DeclareExternalFilename: unsafe fn(*mut PlatformEmbeddedFileWriterAIX, i32, *const i8),
    pub FileEpilogue: unsafe fn(*mut PlatformEmbeddedFileWriterAIX),
    pub IndentedDataDirective: unsafe fn(*mut PlatformEmbeddedFileWriterAIX, DataDirective) -> i32,
    pub ByteChunkDataDirective: unsafe fn(*const PlatformEmbeddedFileWriterAIX) -> DataDirective,
    pub WriteByteChunk: unsafe fn(*mut PlatformEmbeddedFileWriterAIX, *const u8) -> i32,
    pub MaybeEmitUnwindData:
        unsafe fn(*mut PlatformEmbeddedFileWriterAIX, *const i8, *const i8, *const EmbeddedData, *const rt::c_void),
}

pub static PlatformEmbeddedFileWriterAIX_VTABLE: rt::Const<(rt::VTable<PlatformEmbeddedFileWriterAIX_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PlatformEmbeddedFileWriterAIX_vtable {
            destroy: PlatformEmbeddedFileWriterAIX::dtor,
            delete: |p0| unsafe {
                PlatformEmbeddedFileWriterAIX::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SectionText: PlatformEmbeddedFileWriterAIX::SectionText,
            SectionRoData: PlatformEmbeddedFileWriterAIX::SectionRoData,
            AlignToCodeAlignment: PlatformEmbeddedFileWriterAIX::AlignToCodeAlignment,
            AlignToPageSizeIfNeeded: |p0| unsafe {
                PlatformEmbeddedFileWriterBase::AlignToPageSizeIfNeeded(p0 as *mut PlatformEmbeddedFileWriterBase)
            },
            AlignToDataAlignment: PlatformEmbeddedFileWriterAIX::AlignToDataAlignment,
            DeclareUint32: PlatformEmbeddedFileWriterAIX::DeclareUint32,
            DeclareSymbolGlobal: PlatformEmbeddedFileWriterAIX::DeclareSymbolGlobal,
            DeclareLabel: PlatformEmbeddedFileWriterAIX::DeclareLabel,
            DeclareLabelProlog: |p0, p1| unsafe {
                PlatformEmbeddedFileWriterBase::DeclareLabelProlog(p0 as *mut PlatformEmbeddedFileWriterBase, p1)
            },
            DeclareLabelEpilogue: |p0| unsafe {
                PlatformEmbeddedFileWriterBase::DeclareLabelEpilogue(p0 as *mut PlatformEmbeddedFileWriterBase)
            },
            SourceInfo: PlatformEmbeddedFileWriterAIX::SourceInfo,
            DeclareFunctionBegin: PlatformEmbeddedFileWriterAIX::DeclareFunctionBegin,
            DeclareFunctionEnd: PlatformEmbeddedFileWriterAIX::DeclareFunctionEnd,
            HexLiteral: |p0, p1| unsafe {
                PlatformEmbeddedFileWriterBase::HexLiteral(p0 as *mut PlatformEmbeddedFileWriterBase, p1)
            },
            Comment: PlatformEmbeddedFileWriterAIX::Comment,
            Newline: |p0| unsafe { PlatformEmbeddedFileWriterBase::Newline(p0 as *mut PlatformEmbeddedFileWriterBase) },
            FilePrologue: PlatformEmbeddedFileWriterAIX::FilePrologue,
            DeclareExternalFilename: PlatformEmbeddedFileWriterAIX::DeclareExternalFilename,
            FileEpilogue: PlatformEmbeddedFileWriterAIX::FileEpilogue,
            IndentedDataDirective: PlatformEmbeddedFileWriterAIX::IndentedDataDirective,
            ByteChunkDataDirective: PlatformEmbeddedFileWriterAIX::ByteChunkDataDirective,
            WriteByteChunk: |p0, p1| unsafe {
                PlatformEmbeddedFileWriterBase::WriteByteChunk(p0 as *mut PlatformEmbeddedFileWriterBase, p1)
            },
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

impl PlatformEmbeddedFileWriterAIX {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        PlatformEmbeddedFileWriterBase::dtor(this as *mut PlatformEmbeddedFileWriterBase);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, target_arch: EmbeddedTargetArch, target_os: EmbeddedTargetOs) {
        *(this as *mut PlatformEmbeddedFileWriterBase) = PlatformEmbeddedFileWriterBase::new();
        (*this).base.vptr = &raw const PlatformEmbeddedFileWriterAIX_VTABLE.0.0.slots as *const rt::Table;
        (*this).target_arch_ = target_arch;
        (*this).target_os_ = target_os;
    }
}
