// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/embedded/platform-embedded-file-writer-win.cc, src/snapshot/embedded/platform-embedded-file-writer-win.h

use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::kCodeAlignment;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::snapshot::embedded::platform_embedded_file_writer_base::{
    DataDirective, EmbeddedTargetArch, EmbeddedTargetOs, PlatformEmbeddedFileWriterBase, embedded_target_arch, kByte,
    kLong, kOcta, kQuad,
};

impl PlatformEmbeddedFileWriterWin {
    pub unsafe fn DirectiveAsString(this: *mut Self, directive: DataDirective) -> *const i8 {
        match directive {
            kByte => return c".byte".as_ptr(),
            kLong => return c".long".as_ptr(),
            kQuad => return c".quad".as_ptr(),
            kOcta => return c".octa".as_ptr(),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn MaybeEmitUnwindData(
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
    pub unsafe fn SectionText(this: *mut Self) {
        rt::fprintf((*this).base.fp_, c".section .text$hot,\"xr\"\n".as_ptr(), rt::va!());
    }

    pub unsafe fn SectionRoData(this: *mut Self) {
        rt::fprintf((*this).base.fp_, c".section .rdata\n".as_ptr(), rt::va!());
    }

    pub unsafe fn DeclareUint32(this: *mut Self, name: *const i8, value: u32) {
        Self::DeclareSymbolGlobal(this, name);
        Self::DeclareLabel(this, name);
        Self::IndentedDataDirective(this, kLong);
        rt::fprintf((*this).base.fp_, c"%d".as_ptr(), rt::va!(value));
        PlatformEmbeddedFileWriterBase::Newline(this as *mut PlatformEmbeddedFileWriterBase);
    }

    pub unsafe fn StartPdataSection(this: *mut Self) {
        rt::fprintf((*this).base.fp_, c".section .pdata\n".as_ptr(), rt::va!());
    }

    pub unsafe fn EndPdataSection(this: *mut Self) {}

    pub unsafe fn StartXdataSection(this: *mut Self) {
        rt::fprintf((*this).base.fp_, c".section .xdata\n".as_ptr(), rt::va!());
    }

    pub unsafe fn EndXdataSection(this: *mut Self) {}

    pub unsafe fn DeclareExternalFunction(this: *mut Self, name: *const i8) {}

    /// Emits an RVA (address relative to the module load address) specified as an
    /// offset from a given symbol.
    pub unsafe fn DeclareRvaToSymbol(this: *mut Self, name: *const i8, offset: usize) {
        if offset > 0 {
            rt::fprintf((*this).base.fp_, c".rva %s + %lu\n".as_ptr(), rt::va!(name, offset));
        } else {
            rt::fprintf((*this).base.fp_, c".rva %s\n".as_ptr(), rt::va!(name));
        }
    }

    pub unsafe fn DeclareSymbolGlobal(this: *mut Self, name: *const i8) {
        rt::fprintf((*this).base.fp_, c".global %s%s\n".as_ptr(), rt::va!(rt::EMPTY.as_ptr(), name));
    }

    pub unsafe fn AlignToCodeAlignment(this: *mut Self) {
        rt::fprintf((*this).base.fp_, c".balign %d\n".as_ptr(), rt::va!(kCodeAlignment as i32));
    }

    pub unsafe fn AlignToDataAlignment(this: *mut Self) {
        // On Windows ARM64, s390, PPC and possibly more platforms, aligned load
        // instructions are used to retrieve v8_Default_embedded_blob_ and/or
        // v8_Default_embedded_blob_size_. The generated instructions require the
        // load target to be aligned at 8 bytes (2^3).
        rt::fprintf((*this).base.fp_, c".balign 8\n".as_ptr(), rt::va!());
    }

    pub unsafe fn Comment(this: *mut Self, string: *const i8) {
        rt::fprintf((*this).base.fp_, c"// %s\n".as_ptr(), rt::va!(string));
    }

    pub unsafe fn DeclareLabel(this: *mut Self, name: *const i8) {
        rt::fprintf((*this).base.fp_, c"%s%s:\n".as_ptr(), rt::va!(rt::EMPTY.as_ptr(), name));
    }

    pub unsafe fn SourceInfo(this: *mut Self, fileid: i32, filename: *const i8, line: i32) {
        // BUG(9944): Use .cv_loc to ensure CodeView information is used on
        // Windows.
    }

    /// TODO(mmarchini): investigate emitting size annotations for Windows
    pub unsafe fn DeclareFunctionBegin(this: *mut Self, name: *const i8, size: u32) {
        Self::DeclareLabel(this, name);
        // V8_ENABLE_DRUMBRAKE
        if (*this).target_arch_ == embedded_target_arch::kArm64 {
            // Windows ARM64 assembly is in GAS syntax, but ".type" is invalid directive
            // in PE/COFF for Windows.
            Self::DeclareSymbolGlobal(this, name);
        } else {
            // The directives for inserting debugging information on Windows come
            // from the PE (Portable Executable) and COFF (Common Object File Format)
            // standards. Documented here:
            // https://docs.microsoft.com/en-us/windows/desktop/debug/pe-format
            //
            // .scl 2 means StorageClass external.
            // .type 32 means Type Representation Function.
            rt::fprintf(
                (*this).base.fp_,
                c".def %s%s; .scl 2; .type 32; .endef;\n".as_ptr(),
                rt::va!(rt::EMPTY.as_ptr(), name),
            );
        }
    }

    pub unsafe fn DeclareFunctionEnd(this: *mut Self, name: *const i8) {}

    pub unsafe fn HexLiteral(this: *mut Self, value: usize) -> i32 {
        rt::fprintf((*this).base.fp_, c"0x%lx".as_ptr(), rt::va!(value))
    }

    pub unsafe fn FilePrologue(this: *mut Self) {}

    pub unsafe fn DeclareExternalFilename(this: *mut Self, fileid: i32, filename: *const i8) {
        // BUG(9944): Use .cv_filename to ensure CodeView information is used on
        // Windows.
    }

    pub unsafe fn FileEpilogue(this: *mut Self) {}

    pub unsafe fn IndentedDataDirective(this: *mut Self, directive: DataDirective) -> i32 {
        rt::fprintf((*this).base.fp_, c"  %s ".as_ptr(), rt::va!(Self::DirectiveAsString(this, directive)))
    }

    pub unsafe fn ByteChunkDataDirective(this: *const Self) -> DataDirective {
        PlatformEmbeddedFileWriterBase::ByteChunkDataDirective(this as *const PlatformEmbeddedFileWriterBase)
    }

    pub unsafe fn WriteByteChunk(this: *mut Self, data: *const u8) -> i32 {
        PlatformEmbeddedFileWriterBase::WriteByteChunk(this as *mut PlatformEmbeddedFileWriterBase, data)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformEmbeddedFileWriterWin {
    pub base: PlatformEmbeddedFileWriterBase,
    pub target_arch_: EmbeddedTargetArch,
    pub target_os_: EmbeddedTargetOs,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformEmbeddedFileWriterWin_vtable {
    pub destroy: unsafe fn(*mut PlatformEmbeddedFileWriterWin),
    pub delete: unsafe fn(*mut PlatformEmbeddedFileWriterWin),
    pub SectionText: unsafe fn(*mut PlatformEmbeddedFileWriterWin),
    pub SectionRoData: unsafe fn(*mut PlatformEmbeddedFileWriterWin),
    pub AlignToCodeAlignment: unsafe fn(*mut PlatformEmbeddedFileWriterWin),
    pub AlignToPageSizeIfNeeded: unsafe fn(*mut PlatformEmbeddedFileWriterWin),
    pub AlignToDataAlignment: unsafe fn(*mut PlatformEmbeddedFileWriterWin),
    pub DeclareUint32: unsafe fn(*mut PlatformEmbeddedFileWriterWin, *const i8, u32),
    pub DeclareSymbolGlobal: unsafe fn(*mut PlatformEmbeddedFileWriterWin, *const i8),
    pub DeclareLabel: unsafe fn(*mut PlatformEmbeddedFileWriterWin, *const i8),
    pub DeclareLabelProlog: unsafe fn(*mut PlatformEmbeddedFileWriterWin, *const i8),
    pub DeclareLabelEpilogue: unsafe fn(*mut PlatformEmbeddedFileWriterWin),
    pub SourceInfo: unsafe fn(*mut PlatformEmbeddedFileWriterWin, i32, *const i8, i32),
    pub DeclareFunctionBegin: unsafe fn(*mut PlatformEmbeddedFileWriterWin, *const i8, u32),
    pub DeclareFunctionEnd: unsafe fn(*mut PlatformEmbeddedFileWriterWin, *const i8),
    pub HexLiteral: unsafe fn(*mut PlatformEmbeddedFileWriterWin, usize) -> i32,
    pub Comment: unsafe fn(*mut PlatformEmbeddedFileWriterWin, *const i8),
    pub Newline: unsafe fn(*mut PlatformEmbeddedFileWriterWin),
    pub FilePrologue: unsafe fn(*mut PlatformEmbeddedFileWriterWin),
    pub DeclareExternalFilename: unsafe fn(*mut PlatformEmbeddedFileWriterWin, i32, *const i8),
    pub FileEpilogue: unsafe fn(*mut PlatformEmbeddedFileWriterWin),
    pub IndentedDataDirective: unsafe fn(*mut PlatformEmbeddedFileWriterWin, DataDirective) -> i32,
    pub ByteChunkDataDirective: unsafe fn(*const PlatformEmbeddedFileWriterWin) -> DataDirective,
    pub WriteByteChunk: unsafe fn(*mut PlatformEmbeddedFileWriterWin, *const u8) -> i32,
    pub MaybeEmitUnwindData:
        unsafe fn(*mut PlatformEmbeddedFileWriterWin, *const i8, *const i8, *const EmbeddedData, *const rt::c_void),
}

pub static PlatformEmbeddedFileWriterWin_VTABLE: rt::Const<(rt::VTable<PlatformEmbeddedFileWriterWin_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PlatformEmbeddedFileWriterWin_vtable {
            destroy: PlatformEmbeddedFileWriterWin::dtor,
            delete: |p0| unsafe {
                PlatformEmbeddedFileWriterWin::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SectionText: PlatformEmbeddedFileWriterWin::SectionText,
            SectionRoData: PlatformEmbeddedFileWriterWin::SectionRoData,
            AlignToCodeAlignment: PlatformEmbeddedFileWriterWin::AlignToCodeAlignment,
            AlignToPageSizeIfNeeded: |p0| unsafe {
                PlatformEmbeddedFileWriterBase::AlignToPageSizeIfNeeded(p0 as *mut PlatformEmbeddedFileWriterBase)
            },
            AlignToDataAlignment: PlatformEmbeddedFileWriterWin::AlignToDataAlignment,
            DeclareUint32: PlatformEmbeddedFileWriterWin::DeclareUint32,
            DeclareSymbolGlobal: PlatformEmbeddedFileWriterWin::DeclareSymbolGlobal,
            DeclareLabel: PlatformEmbeddedFileWriterWin::DeclareLabel,
            DeclareLabelProlog: |p0, p1| unsafe {
                PlatformEmbeddedFileWriterBase::DeclareLabelProlog(p0 as *mut PlatformEmbeddedFileWriterBase, p1)
            },
            DeclareLabelEpilogue: |p0| unsafe {
                PlatformEmbeddedFileWriterBase::DeclareLabelEpilogue(p0 as *mut PlatformEmbeddedFileWriterBase)
            },
            SourceInfo: PlatformEmbeddedFileWriterWin::SourceInfo,
            DeclareFunctionBegin: PlatformEmbeddedFileWriterWin::DeclareFunctionBegin,
            DeclareFunctionEnd: PlatformEmbeddedFileWriterWin::DeclareFunctionEnd,
            HexLiteral: PlatformEmbeddedFileWriterWin::HexLiteral,
            Comment: PlatformEmbeddedFileWriterWin::Comment,
            Newline: |p0| unsafe { PlatformEmbeddedFileWriterBase::Newline(p0 as *mut PlatformEmbeddedFileWriterBase) },
            FilePrologue: PlatformEmbeddedFileWriterWin::FilePrologue,
            DeclareExternalFilename: PlatformEmbeddedFileWriterWin::DeclareExternalFilename,
            FileEpilogue: PlatformEmbeddedFileWriterWin::FileEpilogue,
            IndentedDataDirective: PlatformEmbeddedFileWriterWin::IndentedDataDirective,
            ByteChunkDataDirective: PlatformEmbeddedFileWriterWin::ByteChunkDataDirective,
            WriteByteChunk: PlatformEmbeddedFileWriterWin::WriteByteChunk,
            MaybeEmitUnwindData: PlatformEmbeddedFileWriterWin::MaybeEmitUnwindData,
        },
    },));

impl PlatformEmbeddedFileWriterWin {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        PlatformEmbeddedFileWriterBase::dtor(this as *mut PlatformEmbeddedFileWriterBase);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, target_arch: EmbeddedTargetArch, target_os: EmbeddedTargetOs) {
        *(this as *mut PlatformEmbeddedFileWriterBase) = PlatformEmbeddedFileWriterBase::new();
        (*this).base.vptr = &raw const PlatformEmbeddedFileWriterWin_VTABLE.0.0.slots as *const rt::Table;
        (*this).target_arch_ = target_arch;
        (*this).target_os_ = target_os;
    }
}
