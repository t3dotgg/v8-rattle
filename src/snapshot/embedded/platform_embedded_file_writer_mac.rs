// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/embedded/platform-embedded-file-writer-mac.cc, src/snapshot/embedded/platform-embedded-file-writer-mac.h

use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::kCodeAlignment;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::snapshot::embedded::platform_embedded_file_writer_base::{
    DataDirective, EmbeddedTargetArch, EmbeddedTargetOs, PlatformEmbeddedFileWriterBase, kByte, kLong, kOcta, kQuad,
};

pub unsafe fn DirectiveAsString(directive: DataDirective) -> *const i8 {
    match directive {
        kByte => return c".byte".as_ptr(),
        kLong => return c".long".as_ptr(),
        kQuad => return c".quad".as_ptr(),
        kOcta => return c".octa".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl PlatformEmbeddedFileWriterMac {
    pub unsafe fn SectionText(this: *mut Self) { rt::fprintf((*this).base.fp_, c".text\n".as_ptr(), rt::va!()); }

    pub unsafe fn SectionRoData(this: *mut Self) {
        rt::fprintf((*this).base.fp_, c".const_data\n".as_ptr(), rt::va!());
    }

    pub unsafe fn DeclareUint32(this: *mut Self, name: *const i8, value: u32) {
        Self::DeclareSymbolGlobal(this, name);
        Self::DeclareLabel(this, name);
        Self::IndentedDataDirective(this, kLong);
        rt::fprintf((*this).base.fp_, c"%d".as_ptr(), rt::va!(value));
        PlatformEmbeddedFileWriterBase::Newline(this as *mut PlatformEmbeddedFileWriterBase);
    }

    pub unsafe fn DeclareSymbolGlobal(this: *mut Self, name: *const i8) {
        // TODO(jgruber): Investigate switching to .globl. Using .private_extern
        // prevents something along the compilation chain from messing with the
        // embedded blob. Using .global here causes embedded blob hash verification
        // failures at runtime.
        rt::fprintf((*this).base.fp_, c".private_extern _%s\n".as_ptr(), rt::va!(name));
    }

    pub unsafe fn AlignToCodeAlignment(this: *mut Self) {
        rt::fprintf((*this).base.fp_, c".balign %d\n".as_ptr(), rt::va!(kCodeAlignment as i32));
    }

    pub unsafe fn AlignToPageSizeIfNeeded(this: *mut Self) {}

    pub unsafe fn AlignToDataAlignment(this: *mut Self) {
        const { assert!(8 >= InstructionStream::kMetadataAlignment) };
        rt::fprintf((*this).base.fp_, c".balign 8\n".as_ptr(), rt::va!());
    }

    pub unsafe fn Comment(this: *mut Self, string: *const i8) {
        rt::fprintf((*this).base.fp_, c"// %s\n".as_ptr(), rt::va!(string));
    }

    pub unsafe fn DeclareLabel(this: *mut Self, name: *const i8) {
        rt::fprintf((*this).base.fp_, c"_%s:\n".as_ptr(), rt::va!(name));
    }

    pub unsafe fn SourceInfo(this: *mut Self, fileid: i32, filename: *const i8, line: i32) {
        rt::fprintf((*this).base.fp_, c".loc %d %d\n".as_ptr(), rt::va!(fileid, line));
    }

    /// TODO(mmarchini): investigate emitting size annotations for OS X
    pub unsafe fn DeclareFunctionBegin(this: *mut Self, name: *const i8, size: u32) {
        Self::DeclareLabel(this, name);
        // TODO(mvstanton): Investigate the proper incantations to mark the label as
        // a function on OSX.
    }

    pub unsafe fn DeclareFunctionEnd(this: *mut Self, name: *const i8) {}

    pub unsafe fn FilePrologue(this: *mut Self) {}

    pub unsafe fn DeclareExternalFilename(this: *mut Self, fileid: i32, filename: *const i8) {
        rt::fprintf((*this).base.fp_, c".file %d \"%s\"\n".as_ptr(), rt::va!(fileid, filename));
    }

    pub unsafe fn FileEpilogue(this: *mut Self) {}

    pub unsafe fn IndentedDataDirective(this: *mut Self, directive: DataDirective) -> i32 {
        rt::fprintf((*this).base.fp_, c"  %s ".as_ptr(), rt::va!(DirectiveAsString(directive)))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformEmbeddedFileWriterMac {
    pub base: PlatformEmbeddedFileWriterBase,
    pub target_arch_: EmbeddedTargetArch,
    pub target_os_: EmbeddedTargetOs,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformEmbeddedFileWriterMac_vtable {
    pub destroy: unsafe fn(*mut PlatformEmbeddedFileWriterMac),
    pub delete: unsafe fn(*mut PlatformEmbeddedFileWriterMac),
    pub SectionText: unsafe fn(*mut PlatformEmbeddedFileWriterMac),
    pub SectionRoData: unsafe fn(*mut PlatformEmbeddedFileWriterMac),
    pub AlignToCodeAlignment: unsafe fn(*mut PlatformEmbeddedFileWriterMac),
    pub AlignToPageSizeIfNeeded: unsafe fn(*mut PlatformEmbeddedFileWriterMac),
    pub AlignToDataAlignment: unsafe fn(*mut PlatformEmbeddedFileWriterMac),
    pub DeclareUint32: unsafe fn(*mut PlatformEmbeddedFileWriterMac, *const i8, u32),
    pub DeclareSymbolGlobal: unsafe fn(*mut PlatformEmbeddedFileWriterMac, *const i8),
    pub DeclareLabel: unsafe fn(*mut PlatformEmbeddedFileWriterMac, *const i8),
    pub DeclareLabelProlog: unsafe fn(*mut PlatformEmbeddedFileWriterMac, *const i8),
    pub DeclareLabelEpilogue: unsafe fn(*mut PlatformEmbeddedFileWriterMac),
    pub SourceInfo: unsafe fn(*mut PlatformEmbeddedFileWriterMac, i32, *const i8, i32),
    pub DeclareFunctionBegin: unsafe fn(*mut PlatformEmbeddedFileWriterMac, *const i8, u32),
    pub DeclareFunctionEnd: unsafe fn(*mut PlatformEmbeddedFileWriterMac, *const i8),
    pub HexLiteral: unsafe fn(*mut PlatformEmbeddedFileWriterMac, usize) -> i32,
    pub Comment: unsafe fn(*mut PlatformEmbeddedFileWriterMac, *const i8),
    pub Newline: unsafe fn(*mut PlatformEmbeddedFileWriterMac),
    pub FilePrologue: unsafe fn(*mut PlatformEmbeddedFileWriterMac),
    pub DeclareExternalFilename: unsafe fn(*mut PlatformEmbeddedFileWriterMac, i32, *const i8),
    pub FileEpilogue: unsafe fn(*mut PlatformEmbeddedFileWriterMac),
    pub IndentedDataDirective: unsafe fn(*mut PlatformEmbeddedFileWriterMac, DataDirective) -> i32,
    pub ByteChunkDataDirective: unsafe fn(*const PlatformEmbeddedFileWriterMac) -> DataDirective,
    pub WriteByteChunk: unsafe fn(*mut PlatformEmbeddedFileWriterMac, *const u8) -> i32,
    pub MaybeEmitUnwindData:
        unsafe fn(*mut PlatformEmbeddedFileWriterMac, *const i8, *const i8, *const EmbeddedData, *const rt::c_void),
}

pub static PlatformEmbeddedFileWriterMac_VTABLE: rt::Const<(rt::VTable<PlatformEmbeddedFileWriterMac_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PlatformEmbeddedFileWriterMac_vtable {
            destroy: PlatformEmbeddedFileWriterMac::dtor,
            delete: |p0| unsafe {
                PlatformEmbeddedFileWriterMac::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SectionText: PlatformEmbeddedFileWriterMac::SectionText,
            SectionRoData: PlatformEmbeddedFileWriterMac::SectionRoData,
            AlignToCodeAlignment: PlatformEmbeddedFileWriterMac::AlignToCodeAlignment,
            AlignToPageSizeIfNeeded: PlatformEmbeddedFileWriterMac::AlignToPageSizeIfNeeded,
            AlignToDataAlignment: PlatformEmbeddedFileWriterMac::AlignToDataAlignment,
            DeclareUint32: PlatformEmbeddedFileWriterMac::DeclareUint32,
            DeclareSymbolGlobal: PlatformEmbeddedFileWriterMac::DeclareSymbolGlobal,
            DeclareLabel: PlatformEmbeddedFileWriterMac::DeclareLabel,
            DeclareLabelProlog: |p0, p1| unsafe {
                PlatformEmbeddedFileWriterBase::DeclareLabelProlog(p0 as *mut PlatformEmbeddedFileWriterBase, p1)
            },
            DeclareLabelEpilogue: |p0| unsafe {
                PlatformEmbeddedFileWriterBase::DeclareLabelEpilogue(p0 as *mut PlatformEmbeddedFileWriterBase)
            },
            SourceInfo: PlatformEmbeddedFileWriterMac::SourceInfo,
            DeclareFunctionBegin: PlatformEmbeddedFileWriterMac::DeclareFunctionBegin,
            DeclareFunctionEnd: PlatformEmbeddedFileWriterMac::DeclareFunctionEnd,
            HexLiteral: |p0, p1| unsafe {
                PlatformEmbeddedFileWriterBase::HexLiteral(p0 as *mut PlatformEmbeddedFileWriterBase, p1)
            },
            Comment: PlatformEmbeddedFileWriterMac::Comment,
            Newline: |p0| unsafe { PlatformEmbeddedFileWriterBase::Newline(p0 as *mut PlatformEmbeddedFileWriterBase) },
            FilePrologue: PlatformEmbeddedFileWriterMac::FilePrologue,
            DeclareExternalFilename: PlatformEmbeddedFileWriterMac::DeclareExternalFilename,
            FileEpilogue: PlatformEmbeddedFileWriterMac::FileEpilogue,
            IndentedDataDirective: PlatformEmbeddedFileWriterMac::IndentedDataDirective,
            ByteChunkDataDirective: |p0| unsafe {
                PlatformEmbeddedFileWriterBase::ByteChunkDataDirective(p0 as *const PlatformEmbeddedFileWriterBase)
            },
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

impl PlatformEmbeddedFileWriterMac {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        PlatformEmbeddedFileWriterBase::dtor(this as *mut PlatformEmbeddedFileWriterBase);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, target_arch: EmbeddedTargetArch, target_os: EmbeddedTargetOs) {
        *(this as *mut PlatformEmbeddedFileWriterBase) = PlatformEmbeddedFileWriterBase::new();
        (*this).base.vptr = &raw const PlatformEmbeddedFileWriterMac_VTABLE.0.0.slots as *const rt::Table;
        (*this).target_arch_ = target_arch;
        (*this).target_os_ = target_os;
    }
}
