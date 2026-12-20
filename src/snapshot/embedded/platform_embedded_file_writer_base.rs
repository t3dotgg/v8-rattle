// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/embedded/platform-embedded-file-writer-base.cc, src/snapshot/embedded/platform-embedded-file-writer-base.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_PlatformEmbeddedFileWriterBase};
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8};
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::common::globals::kSystemPointerSize;
use crate::src::snapshot::copies::lib::__memory::unique_ptr::{
    make_unique_PlatformEmbeddedFileWriterAIX_0, make_unique_PlatformEmbeddedFileWriterMac_0,
    make_unique_PlatformEmbeddedFileWriterWin_0, make_unique_PlatformEmbeddedFileWriterZOS_0,
};
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::snapshot::embedded::platform_embedded_file_writer_aix::PlatformEmbeddedFileWriterAIX;
use crate::src::snapshot::embedded::platform_embedded_file_writer_generic::PlatformEmbeddedFileWriterGeneric;
use crate::src::snapshot::embedded::platform_embedded_file_writer_mac::PlatformEmbeddedFileWriterMac;
use crate::src::snapshot::embedded::platform_embedded_file_writer_win::PlatformEmbeddedFileWriterWin;
use crate::src::snapshot::embedded::platform_embedded_file_writer_zos::PlatformEmbeddedFileWriterZOS;

pub unsafe fn PointerSizeDirective() -> DataDirective {
    if kSystemPointerSize == 8 {
        kQuad
    } else {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(4, kSystemPointerSize);
        rt::check!(_cmp, V8_Fatal, c"4 == kSystemPointerSize");
        kLong
    }
}

impl PlatformEmbeddedFileWriterBase {
    /// Returns the number of printed characters.
    pub unsafe fn HexLiteral(this: *mut Self, value: usize) -> i32 {
        rt::fprintf((*this).fp_, c"0x%lx".as_ptr(), rt::va!(value))
    }
}

pub unsafe fn DataDirectiveSize(directive: DataDirective) -> i32 {
    match directive {
        kByte => return 1,
        kLong => return 4,
        kQuad => return 8,
        kOcta => return 16,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl PlatformEmbeddedFileWriterBase {
    pub unsafe fn WriteByteChunk(this: *mut Self, data: *const u8) -> i32 {
        let kSize = DataDirectiveSize(
            ((**(this as *const *const PlatformEmbeddedFileWriterBase_vtable)).ByteChunkDataDirective)(this)
        ) as usize;
        let kHalfSize = kSize / 2;
        let mut high: usize = 0;
        let mut low: usize = 0;
        match kSize {
            1 => {
                low = *data as usize;
            }
            4 => {
                low = *(data as *const u32) as usize;
            }
            8 => {
                low = *(data as *const usize);
            }
            16 => {
                rt::memcpy(&raw mut high as *mut rt::c_void, data.add(kHalfSize) as *const rt::c_void, kHalfSize);
                rt::memcpy(&raw mut low as *mut rt::c_void, data as *const rt::c_void, kHalfSize);
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        if high != 0 {
            rt::fprintf(Self::fp(this), c"0x%lx%016lx".as_ptr(), rt::va!(high, low))
        } else {
            rt::fprintf(Self::fp(this), c"0x%lx".as_ptr(), rt::va!(low))
        }
    }
}

pub unsafe fn DefaultEmbeddedTargetArch() -> EmbeddedTargetArch { embedded_target_arch::kX64 }

pub unsafe fn ToEmbeddedTargetArch(s: *const i8) -> EmbeddedTargetArch {
    if s.is_null() {
        return DefaultEmbeddedTargetArch();
    }
    rt::local!(string, basic_string<i8>);
    <basic_string<i8>>::ctor_0(string, s, rt::zeroed!(allocator<i8>));
    let _string = rt::guard(string);
    if op_eq_i8_char_traits_i8_allocator_i8(string, c"arm".as_ptr()) {
        embedded_target_arch::kArm
    } else if op_eq_i8_char_traits_i8_allocator_i8(string, c"arm64".as_ptr()) {
        embedded_target_arch::kArm64
    } else if op_eq_i8_char_traits_i8_allocator_i8(string, c"ia32".as_ptr()) {
        embedded_target_arch::kIA32
    } else if op_eq_i8_char_traits_i8_allocator_i8(string, c"x64".as_ptr()) {
        embedded_target_arch::kX64
    } else {
        embedded_target_arch::kGeneric
    }
}

pub unsafe fn DefaultEmbeddedTargetOs() -> EmbeddedTargetOs { embedded_target_os::kGeneric }

pub unsafe fn ToEmbeddedTargetOs(s: *const i8) -> EmbeddedTargetOs {
    if s.is_null() {
        return DefaultEmbeddedTargetOs();
    }
    rt::local!(string, basic_string<i8>);
    <basic_string<i8>>::ctor_0(string, s, rt::zeroed!(allocator<i8>));
    let _string = rt::guard(string);
    // Python 3.9+ on IBM i returns os400 as sys.platform instead of aix
    if op_eq_i8_char_traits_i8_allocator_i8(string, c"aix".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(string, c"os400".as_ptr())
    {
        embedded_target_os::kAIX
    } else if op_eq_i8_char_traits_i8_allocator_i8(string, c"android".as_ptr()) {
        embedded_target_os::kAndroid
    } else if op_eq_i8_char_traits_i8_allocator_i8(string, c"chromeos".as_ptr()) {
        embedded_target_os::kChromeOS
    } else if op_eq_i8_char_traits_i8_allocator_i8(string, c"fuchsia".as_ptr()) {
        embedded_target_os::kFuchsia
    } else if op_eq_i8_char_traits_i8_allocator_i8(string, c"ios".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(string, c"mac".as_ptr())
    {
        embedded_target_os::kMac
    } else if op_eq_i8_char_traits_i8_allocator_i8(string, c"win".as_ptr()) {
        embedded_target_os::kWin
    } else if op_eq_i8_char_traits_i8_allocator_i8(string, c"starboard".as_ptr()) {
        embedded_target_os::kStarboard
    } else if op_eq_i8_char_traits_i8_allocator_i8(string, c"zos".as_ptr()) {
        embedded_target_os::kZOS
    } else {
        embedded_target_os::kGeneric
    }
}

/// The factory function. Returns the appropriate platform-specific instance.
pub unsafe fn NewPlatformEmbeddedFileWriter(
    target_arch: *const i8,
    target_os: *const i8,
) -> unique_ptr_PlatformEmbeddedFileWriterBase {
    let embedded_target_arch = ToEmbeddedTargetArch(target_arch);
    let mut embedded_target_os = ToEmbeddedTargetOs(target_os);
    if embedded_target_os == embedded_target_os::kStarboard {
        // target OS is "Starboard" for all starboard build so we need to
        // use host OS macros to decide which writer to use.
        // Cobalt also has Windows-based Posix target platform,
        // in which case generic writer should be used.
        match DefaultEmbeddedTargetOs() {
            embedded_target_os::kMac => {
                // V8_TARGET_OS_WIN is used to enable WINDOWS-specific assembly code,
                // for windows-hosted non-windows targets, we should still fallback to
                // the generic writer.

                embedded_target_os = DefaultEmbeddedTargetOs();
            }
            _ => {
                // In the block below, we will use WriterGeneric for other cases.
            }
        }
    }
    if embedded_target_os == embedded_target_os::kAIX {
        unique_ptr_PlatformEmbeddedFileWriterBase::__Cr_new_T_192_5224d::<PlatformEmbeddedFileWriterAIX>(
            &mut rt::scoped(make_unique_PlatformEmbeddedFileWriterAIX_0(embedded_target_arch, embedded_target_os)).0,
        )
    } else if embedded_target_os == embedded_target_os::kMac {
        unique_ptr_PlatformEmbeddedFileWriterBase::__Cr_new_T_192_5224d::<PlatformEmbeddedFileWriterMac>(
            &mut rt::scoped(make_unique_PlatformEmbeddedFileWriterMac_0(embedded_target_arch, embedded_target_os)).0,
        )
    } else if embedded_target_os == embedded_target_os::kWin {
        unique_ptr_PlatformEmbeddedFileWriterBase::__Cr_new_T_192_5224d::<PlatformEmbeddedFileWriterWin>(
            &mut rt::scoped(make_unique_PlatformEmbeddedFileWriterWin_0(embedded_target_arch, embedded_target_os)).0,
        )
    } else if embedded_target_os == embedded_target_os::kZOS {
        unique_ptr_PlatformEmbeddedFileWriterBase::__Cr_new_T_192_5224d::<PlatformEmbeddedFileWriterZOS>(
            &mut rt::scoped(make_unique_PlatformEmbeddedFileWriterZOS_0(embedded_target_arch, embedded_target_os)).0,
        )
    } else {
        unique_ptr_PlatformEmbeddedFileWriterBase::__Cr_new_T_192_5224d::<PlatformEmbeddedFileWriterGeneric>(
            &mut rt::scoped(make_unique_T_712::<PlatformEmbeddedFileWriterGeneric>(
                PlatformEmbeddedFileWriterGeneric::new(embedded_target_arch, embedded_target_os),
            ))
            .0,
        )
    }
}

pub type DataDirective = u32;
pub const kByte: DataDirective = 0;
pub const kLong: DataDirective = 1;
pub const kQuad: DataDirective = 2;
pub const kOcta: DataDirective = 3;

pub type EmbeddedTargetOs = i32;
pub mod embedded_target_os {
    pub const kAIX: i32 = 0;
    pub const kAndroid: i32 = 1;
    pub const kChromeOS: i32 = 2;
    pub const kFuchsia: i32 = 3;
    pub const kMac: i32 = 4;
    pub const kWin: i32 = 5;
    pub const kStarboard: i32 = 6;
    pub const kZOS: i32 = 7;
    /// Everything not covered above falls in here.
    pub const kGeneric: i32 = 8;
}

pub type EmbeddedTargetArch = i32;
pub mod embedded_target_arch {
    pub const kArm: i32 = 0;
    pub const kArm64: i32 = 1;
    pub const kIA32: i32 = 2;
    pub const kX64: i32 = 3;
    /// Everything not covered above falls in here.
    pub const kGeneric: i32 = 4;
}

/// The platform-dependent logic for emitting assembly code for the generated
/// embedded.S file.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformEmbeddedFileWriterBase_vtable {
    pub destroy: unsafe fn(*mut PlatformEmbeddedFileWriterBase),
    pub delete: unsafe fn(*mut PlatformEmbeddedFileWriterBase),
    pub SectionText: unsafe fn(*mut PlatformEmbeddedFileWriterBase),
    pub SectionRoData: unsafe fn(*mut PlatformEmbeddedFileWriterBase),
    pub AlignToCodeAlignment: unsafe fn(*mut PlatformEmbeddedFileWriterBase),
    pub AlignToPageSizeIfNeeded: unsafe fn(*mut PlatformEmbeddedFileWriterBase),
    pub AlignToDataAlignment: unsafe fn(*mut PlatformEmbeddedFileWriterBase),
    pub DeclareUint32: unsafe fn(*mut PlatformEmbeddedFileWriterBase, *const i8, u32),
    pub DeclareSymbolGlobal: unsafe fn(*mut PlatformEmbeddedFileWriterBase, *const i8),
    pub DeclareLabel: unsafe fn(*mut PlatformEmbeddedFileWriterBase, *const i8),
    pub DeclareLabelProlog: unsafe fn(*mut PlatformEmbeddedFileWriterBase, *const i8),
    pub DeclareLabelEpilogue: unsafe fn(*mut PlatformEmbeddedFileWriterBase),
    pub SourceInfo: unsafe fn(*mut PlatformEmbeddedFileWriterBase, i32, *const i8, i32),
    pub DeclareFunctionBegin: unsafe fn(*mut PlatformEmbeddedFileWriterBase, *const i8, u32),
    pub DeclareFunctionEnd: unsafe fn(*mut PlatformEmbeddedFileWriterBase, *const i8),
    pub HexLiteral: unsafe fn(*mut PlatformEmbeddedFileWriterBase, usize) -> i32,
    pub Comment: unsafe fn(*mut PlatformEmbeddedFileWriterBase, *const i8),
    pub Newline: unsafe fn(*mut PlatformEmbeddedFileWriterBase),
    pub FilePrologue: unsafe fn(*mut PlatformEmbeddedFileWriterBase),
    pub DeclareExternalFilename: unsafe fn(*mut PlatformEmbeddedFileWriterBase, i32, *const i8),
    pub FileEpilogue: unsafe fn(*mut PlatformEmbeddedFileWriterBase),
    pub IndentedDataDirective: unsafe fn(*mut PlatformEmbeddedFileWriterBase, DataDirective) -> i32,
    pub ByteChunkDataDirective: unsafe fn(*const PlatformEmbeddedFileWriterBase) -> DataDirective,
    pub WriteByteChunk: unsafe fn(*mut PlatformEmbeddedFileWriterBase, *const u8) -> i32,
    pub MaybeEmitUnwindData:
        unsafe fn(*mut PlatformEmbeddedFileWriterBase, *const i8, *const i8, *const EmbeddedData, *const rt::c_void),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformEmbeddedFileWriterBase {
    pub vptr: *const rt::Table,
    pub fp_: *mut _IO_FILE,
}

pub static PlatformEmbeddedFileWriterBase_VTABLE: rt::Const<(rt::VTable<PlatformEmbeddedFileWriterBase_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PlatformEmbeddedFileWriterBase_vtable {
            destroy: PlatformEmbeddedFileWriterBase::dtor,
            delete: |p0| unsafe {
                PlatformEmbeddedFileWriterBase::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SectionText: |p0| rt::pure_virtual(),
            SectionRoData: |p0| rt::pure_virtual(),
            AlignToCodeAlignment: |p0| rt::pure_virtual(),
            AlignToPageSizeIfNeeded: PlatformEmbeddedFileWriterBase::AlignToPageSizeIfNeeded,
            AlignToDataAlignment: |p0| rt::pure_virtual(),
            DeclareUint32: |p0, p1, p2| rt::pure_virtual(),
            DeclareSymbolGlobal: |p0, p1| rt::pure_virtual(),
            DeclareLabel: |p0, p1| rt::pure_virtual(),
            DeclareLabelProlog: PlatformEmbeddedFileWriterBase::DeclareLabelProlog,
            DeclareLabelEpilogue: PlatformEmbeddedFileWriterBase::DeclareLabelEpilogue,
            SourceInfo: |p0, p1, p2, p3| rt::pure_virtual(),
            DeclareFunctionBegin: |p0, p1, p2| rt::pure_virtual(),
            DeclareFunctionEnd: |p0, p1| rt::pure_virtual(),
            HexLiteral: PlatformEmbeddedFileWriterBase::HexLiteral,
            Comment: |p0, p1| rt::pure_virtual(),
            Newline: PlatformEmbeddedFileWriterBase::Newline,
            FilePrologue: |p0| rt::pure_virtual(),
            DeclareExternalFilename: |p0, p1, p2| rt::pure_virtual(),
            FileEpilogue: |p0| rt::pure_virtual(),
            IndentedDataDirective: |p0, p1| rt::pure_virtual(),
            ByteChunkDataDirective: PlatformEmbeddedFileWriterBase::ByteChunkDataDirective,
            WriteByteChunk: PlatformEmbeddedFileWriterBase::WriteByteChunk,
            MaybeEmitUnwindData: PlatformEmbeddedFileWriterBase::MaybeEmitUnwindData,
        },
    },));

impl PlatformEmbeddedFileWriterBase {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const PlatformEmbeddedFileWriterBase_VTABLE.0.0.slots as *const rt::Table,
            fp_: std::ptr::null_mut::<_IO_FILE>(),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn SetFile(this: *mut Self, fp: *mut _IO_FILE) { (*this).fp_ = fp; }

    #[inline]
    pub unsafe fn fp(this: *const Self) -> *mut _IO_FILE { (*this).fp_ }

    #[inline]
    pub unsafe fn AlignToPageSizeIfNeeded(this: *mut Self) {}

    #[inline]
    pub unsafe fn DeclareLabelProlog(this: *mut Self, name: *const i8) {}

    #[inline]
    pub unsafe fn DeclareLabelEpilogue(this: *mut Self) {}

    #[inline]
    pub unsafe fn Newline(this: *mut Self) { rt::fprintf((*this).fp_, c"\n".as_ptr(), rt::va!()); }

    #[inline]
    pub unsafe fn ByteChunkDataDirective(this: *const Self) -> DataDirective { kOcta }

    /// This awkward interface works around the fact that unwind data emission
    /// is both high-level and platform-dependent. The former implies it should
    /// live in EmbeddedFileWriter, but code there should be platform-independent.
    ///
    /// Emits unwinding data on x64 Windows, and does nothing otherwise.
    #[inline]
    pub unsafe fn MaybeEmitUnwindData(
        this: *mut Self,
        unwind_info_symbol: *const i8,
        embedded_blob_data_symbol: *const i8,
        blob: *const EmbeddedData,
        unwind_infos: *const rt::c_void,
    ) {
    }
}
