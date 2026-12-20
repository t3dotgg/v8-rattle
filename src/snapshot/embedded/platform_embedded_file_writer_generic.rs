// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/embedded/platform-embedded-file-writer-generic.cc, src/snapshot/embedded/platform-embedded-file-writer-generic.h

use crate::lib::__algorithm::replace::replace;
use crate::lib::__memory::allocator::allocator;
use crate::lib::string::basic_string;
use crate::src::base::logging::V8_Fatal;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::snapshot::embedded::platform_embedded_file_writer_base::{
    DataDirective, EmbeddedTargetArch, EmbeddedTargetOs, PlatformEmbeddedFileWriterBase, embedded_target_arch,
    embedded_target_os, kByte, kLong, kOcta, kQuad,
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

impl PlatformEmbeddedFileWriterGeneric {
    pub unsafe fn SectionText(this: *mut Self) {
        if (*this).target_os_ == embedded_target_os::kChromeOS {
            rt::fprintf((*this).base.fp_, c".section .text.hot.embedded\n".as_ptr(), rt::va!());
        } else {
            rt::fprintf((*this).base.fp_, c".section .text\n".as_ptr(), rt::va!());
        }
    }

    pub unsafe fn SectionRoData(this: *mut Self) {
        rt::fprintf((*this).base.fp_, c".section .rodata\n".as_ptr(), rt::va!());
    }

    pub unsafe fn DeclareUint32(this: *mut Self, name: *const i8, value: u32) {
        Self::DeclareSymbolGlobal(this, name);
        Self::DeclareLabel(this, name);
        Self::IndentedDataDirective(this, kLong);
        rt::fprintf((*this).base.fp_, c"%d".as_ptr(), rt::va!(value));
        PlatformEmbeddedFileWriterBase::Newline(this as *mut PlatformEmbeddedFileWriterBase);
    }

    pub unsafe fn DeclareSymbolGlobal(this: *mut Self, name: *const i8) {
        rt::fprintf((*this).base.fp_, c".global %s%s\n".as_ptr(), rt::va!(rt::EMPTY.as_ptr(), name));
        // These symbols are not visible outside of the final binary, this allows for
        // reduced binary size, and less work for the dynamic linker.
        rt::fprintf((*this).base.fp_, c".hidden %s\n".as_ptr(), rt::va!(name));
    }

    pub unsafe fn AlignToCodeAlignment(this: *mut Self) {
        rt::fprintf((*this).base.fp_, c".balign 4096\n".as_ptr(), rt::va!());
    }

    pub unsafe fn AlignToPageSizeIfNeeded(this: *mut Self) {
        rt::fprintf((*this).base.fp_, c".balign 4096\n".as_ptr(), rt::va!());
    }

    pub unsafe fn AlignToDataAlignment(this: *mut Self) {
        // On Windows ARM64, s390, PPC and possibly more platforms, aligned load
        // instructions are used to retrieve v8_Default_embedded_blob_ and/or
        // v8_Default_embedded_blob_size_. The generated instructions require the
        // load target to be aligned at 8 bytes (2^3).
        const { assert!(8 >= InstructionStream::kMetadataAlignment) };
        rt::fprintf((*this).base.fp_, c".balign 8\n".as_ptr(), rt::va!());
    }

    pub unsafe fn Comment(this: *mut Self, string: *const i8) {
        rt::fprintf((*this).base.fp_, c"// %s\n".as_ptr(), rt::va!(string));
    }

    pub unsafe fn DeclareLabel(this: *mut Self, name: *const i8) {
        rt::fprintf((*this).base.fp_, c"%s%s:\n".as_ptr(), rt::va!(rt::EMPTY.as_ptr(), name));
    }

    pub unsafe fn SourceInfo(this: *mut Self, fileid: i32, filename: *const i8, line: i32) {
        rt::fprintf((*this).base.fp_, c".loc %d %d\n".as_ptr(), rt::va!(fileid, line));
    }

    pub unsafe fn DeclareFunctionBegin(this: *mut Self, name: *const i8, size: u32) {
        Self::DeclareSymbolGlobal(this, name);
        Self::DeclareLabel(this, name);
        if (*this).target_arch_ == embedded_target_arch::kArm || (*this).target_arch_ == embedded_target_arch::kArm64 {
            // ELF format binaries on ARM use ".type <function name>, %function"
            // to create a DWARF subprogram entry.
            rt::fprintf((*this).base.fp_, c".type %s, %%function\n".as_ptr(), rt::va!(name));
        } else {
            // Other ELF Format binaries use ".type <function name>, @function"
            // to create a DWARF subprogram entry.
            rt::fprintf((*this).base.fp_, c".type %s, @function\n".as_ptr(), rt::va!(name));
        }
        rt::fprintf((*this).base.fp_, c".size %s, %u\n".as_ptr(), rt::va!(name, size));
    }

    pub unsafe fn DeclareFunctionEnd(this: *mut Self, name: *const i8) {}

    pub unsafe fn FilePrologue(this: *mut Self) {}

    pub unsafe fn DeclareExternalFilename(this: *mut Self, fileid: i32, filename: *const i8) {
        // Replace any Windows style paths (backslashes) with forward
        // slashes.
        rt::local!(fixed_filename, basic_string<i8>);
        <basic_string<i8>>::ctor_0(fixed_filename, filename, rt::zeroed!(allocator<i8>));
        let _fixed_filename = rt::guard(fixed_filename);
        replace(
            <basic_string<i8>>::__Cr_begin_97e26(fixed_filename),
            <basic_string<i8>>::end(fixed_filename),
            &92,
            &(b'/' as i8),
        );
        rt::fprintf(
            (*this).base.fp_,
            c".file %d \"%s\"\n".as_ptr(),
            rt::va!(fileid, <basic_string<i8>>::__Cr_c_str_const_e0295(fixed_filename)),
        );
    }

    pub unsafe fn FileEpilogue(this: *mut Self) {
        // Omitting this section can imply an executable stack, which is usually
        // a linker warning/error. C++ compilers add these automatically, but
        // compiling assembly requires the .note.GNU-stack section to be inserted
        // manually.
        // Additional documentation:
        // https://wiki.gentoo.org/wiki/Hardened/GNU_stack_quickstart
        rt::fprintf((*this).base.fp_, c".section .note.GNU-stack,\"\",%%progbits\n".as_ptr(), rt::va!());
    }

    pub unsafe fn IndentedDataDirective(this: *mut Self, directive: DataDirective) -> i32 {
        rt::fprintf((*this).base.fp_, c"  %s ".as_ptr(), rt::va!(DirectiveAsString(directive)))
    }

    pub unsafe fn ByteChunkDataDirective(this: *const Self) -> DataDirective {
        // Other ISAs just listen to the base
        PlatformEmbeddedFileWriterBase::ByteChunkDataDirective(this as *const PlatformEmbeddedFileWriterBase)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformEmbeddedFileWriterGeneric {
    pub base: PlatformEmbeddedFileWriterBase,
    pub target_arch_: EmbeddedTargetArch,
    pub target_os_: EmbeddedTargetOs,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformEmbeddedFileWriterGeneric_vtable {
    pub destroy: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric),
    pub delete: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric),
    pub SectionText: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric),
    pub SectionRoData: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric),
    pub AlignToCodeAlignment: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric),
    pub AlignToPageSizeIfNeeded: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric),
    pub AlignToDataAlignment: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric),
    pub DeclareUint32: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric, *const i8, u32),
    pub DeclareSymbolGlobal: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric, *const i8),
    pub DeclareLabel: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric, *const i8),
    pub DeclareLabelProlog: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric, *const i8),
    pub DeclareLabelEpilogue: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric),
    pub SourceInfo: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric, i32, *const i8, i32),
    pub DeclareFunctionBegin: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric, *const i8, u32),
    pub DeclareFunctionEnd: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric, *const i8),
    pub HexLiteral: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric, usize) -> i32,
    pub Comment: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric, *const i8),
    pub Newline: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric),
    pub FilePrologue: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric),
    pub DeclareExternalFilename: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric, i32, *const i8),
    pub FileEpilogue: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric),
    pub IndentedDataDirective: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric, DataDirective) -> i32,
    pub ByteChunkDataDirective: unsafe fn(*const PlatformEmbeddedFileWriterGeneric) -> DataDirective,
    pub WriteByteChunk: unsafe fn(*mut PlatformEmbeddedFileWriterGeneric, *const u8) -> i32,
    pub MaybeEmitUnwindData:
        unsafe fn(*mut PlatformEmbeddedFileWriterGeneric, *const i8, *const i8, *const EmbeddedData, *const rt::c_void),
}

pub static PlatformEmbeddedFileWriterGeneric_VTABLE: rt::Const<
    (rt::VTable<PlatformEmbeddedFileWriterGeneric_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PlatformEmbeddedFileWriterGeneric_vtable {
        destroy: PlatformEmbeddedFileWriterGeneric::dtor,
        delete: |p0| unsafe {
            PlatformEmbeddedFileWriterGeneric::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SectionText: PlatformEmbeddedFileWriterGeneric::SectionText,
        SectionRoData: PlatformEmbeddedFileWriterGeneric::SectionRoData,
        AlignToCodeAlignment: PlatformEmbeddedFileWriterGeneric::AlignToCodeAlignment,
        AlignToPageSizeIfNeeded: PlatformEmbeddedFileWriterGeneric::AlignToPageSizeIfNeeded,
        AlignToDataAlignment: PlatformEmbeddedFileWriterGeneric::AlignToDataAlignment,
        DeclareUint32: PlatformEmbeddedFileWriterGeneric::DeclareUint32,
        DeclareSymbolGlobal: PlatformEmbeddedFileWriterGeneric::DeclareSymbolGlobal,
        DeclareLabel: PlatformEmbeddedFileWriterGeneric::DeclareLabel,
        DeclareLabelProlog: |p0, p1| unsafe {
            PlatformEmbeddedFileWriterBase::DeclareLabelProlog(p0 as *mut PlatformEmbeddedFileWriterBase, p1)
        },
        DeclareLabelEpilogue: |p0| unsafe {
            PlatformEmbeddedFileWriterBase::DeclareLabelEpilogue(p0 as *mut PlatformEmbeddedFileWriterBase)
        },
        SourceInfo: PlatformEmbeddedFileWriterGeneric::SourceInfo,
        DeclareFunctionBegin: PlatformEmbeddedFileWriterGeneric::DeclareFunctionBegin,
        DeclareFunctionEnd: PlatformEmbeddedFileWriterGeneric::DeclareFunctionEnd,
        HexLiteral: |p0, p1| unsafe {
            PlatformEmbeddedFileWriterBase::HexLiteral(p0 as *mut PlatformEmbeddedFileWriterBase, p1)
        },
        Comment: PlatformEmbeddedFileWriterGeneric::Comment,
        Newline: |p0| unsafe { PlatformEmbeddedFileWriterBase::Newline(p0 as *mut PlatformEmbeddedFileWriterBase) },
        FilePrologue: PlatformEmbeddedFileWriterGeneric::FilePrologue,
        DeclareExternalFilename: PlatformEmbeddedFileWriterGeneric::DeclareExternalFilename,
        FileEpilogue: PlatformEmbeddedFileWriterGeneric::FileEpilogue,
        IndentedDataDirective: PlatformEmbeddedFileWriterGeneric::IndentedDataDirective,
        ByteChunkDataDirective: PlatformEmbeddedFileWriterGeneric::ByteChunkDataDirective,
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

impl PlatformEmbeddedFileWriterGeneric {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        PlatformEmbeddedFileWriterBase::dtor(this as *mut PlatformEmbeddedFileWriterBase);
    }

    #[inline]
    pub unsafe fn new(target_arch: EmbeddedTargetArch, target_os: EmbeddedTargetOs) -> Self {
        let mut this =
            Self { base: PlatformEmbeddedFileWriterBase::new(), target_arch_: target_arch, target_os_: target_os };
        this.base.vptr = &raw const PlatformEmbeddedFileWriterGeneric_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}
