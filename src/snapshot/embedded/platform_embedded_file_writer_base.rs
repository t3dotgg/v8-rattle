// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/embedded/platform-embedded-file-writer-base.cc, src/snapshot/embedded/platform-embedded-file-writer-base.h

use crate::lib::memory::{Delete, allocator, default_delete, make_unique, make_unique_embedded_target_arch, unique_ptr};
use crate::lib::string::{eq_str, string};
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::base::logging::{cmp_eq_impl_i32, unreachable, v8_fatal};
use crate::src::common::globals::SYSTEM_POINTER_SIZE;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::snapshot::embedded::platform_embedded_file_writer_aix::PlatformEmbeddedFileWriterAIX;
use crate::src::snapshot::embedded::platform_embedded_file_writer_generic::PlatformEmbeddedFileWriterGeneric;
use crate::src::snapshot::embedded::platform_embedded_file_writer_mac::PlatformEmbeddedFileWriterMac;
use crate::src::snapshot::embedded::platform_embedded_file_writer_win::PlatformEmbeddedFileWriterWin;
use crate::src::snapshot::embedded::platform_embedded_file_writer_zos::PlatformEmbeddedFileWriterZOS;

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DataDirective {
    Byte,
    Long,
    Quad,
    Octa,
}

impl DataDirective {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::Octa as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EmbeddedTargetOs {
    AIX,
    Android,
    ChromeOS,
    Fuchsia,
    Mac,
    Win,
    Starboard,
    ZOS,
    /// Everything not covered above falls in here.
    Generic,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EmbeddedTargetArch {
    Arm,
    Arm64,
    IA32,
    X64,
    /// Everything not covered above falls in here.
    Generic,
}

/// The platform-dependent logic for emitting assembly code for the generated
/// embedded.S file.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformEmbeddedFileWriterBase {
    pub vptr: *const rt::Table,
    pub fp: *mut IOFILE,
}

impl PlatformEmbeddedFileWriterBase {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: rt::table!(PLATFORM_EMBEDDED_FILE_WRITER_BASE_VTABLE), fp: std::ptr::null_mut::<IOFILE>() }
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const PlatformEmbeddedFileWriterBaseVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn set_file(this: *mut Self, fp: *mut IOFILE) { (*this).fp = fp; }

    #[inline]
    pub unsafe fn fp(this: *const Self) -> *mut IOFILE { (*this).fp }

    #[inline(always)]
    pub unsafe fn section_text(this: *mut Self) {
        ((**(this as *const *const PlatformEmbeddedFileWriterBaseVtable)).section_text)(this)
    }

    #[inline(always)]
    pub unsafe fn section_ro_data(this: *mut Self) {
        ((**(this as *const *const PlatformEmbeddedFileWriterBaseVtable)).section_ro_data)(this)
    }

    #[inline(always)]
    pub unsafe fn align_to_code_alignment(this: *mut Self) {
        ((**(this as *const *const PlatformEmbeddedFileWriterBaseVtable)).align_to_code_alignment)(this)
    }

    #[inline(always)]
    pub unsafe fn dyn_align_to_page_size_if_needed(this: *mut Self) {
        ((**(this as *const *const PlatformEmbeddedFileWriterBaseVtable)).align_to_page_size_if_needed)(this)
    }

    #[inline]
    pub unsafe fn align_to_page_size_if_needed(this: *mut Self) {}

    #[inline(always)]
    pub unsafe fn align_to_data_alignment(this: *mut Self) {
        ((**(this as *const *const PlatformEmbeddedFileWriterBaseVtable)).align_to_data_alignment)(this)
    }

    #[inline(always)]
    pub unsafe fn declare_uint32(this: *mut Self, name: *const i8, value: u32) {
        ((**(this as *const *const PlatformEmbeddedFileWriterBaseVtable)).declare_uint32)(this, name, value)
    }

    #[inline(always)]
    pub unsafe fn declare_symbol_global(this: *mut Self, name: *const i8) {
        ((**(this as *const *const PlatformEmbeddedFileWriterBaseVtable)).declare_symbol_global)(this, name)
    }

    #[inline(always)]
    pub unsafe fn declare_label(this: *mut Self, name: *const i8) {
        ((**(this as *const *const PlatformEmbeddedFileWriterBaseVtable)).declare_label)(this, name)
    }

    #[inline(always)]
    pub unsafe fn dyn_declare_label_prolog(this: *mut Self, name: *const i8) {
        ((**(this as *const *const PlatformEmbeddedFileWriterBaseVtable)).declare_label_prolog)(this, name)
    }

    #[inline]
    pub unsafe fn declare_label_prolog(this: *mut Self, name: *const i8) {}

    #[inline(always)]
    pub unsafe fn dyn_declare_label_epilogue(this: *mut Self) {
        ((**(this as *const *const PlatformEmbeddedFileWriterBaseVtable)).declare_label_epilogue)(this)
    }

    #[inline]
    pub unsafe fn declare_label_epilogue(this: *mut Self) {}

    #[inline(always)]
    pub unsafe fn source_info(this: *mut Self, fileid: i32, filename: *const i8, line: i32) {
        ((**(this as *const *const PlatformEmbeddedFileWriterBaseVtable)).source_info)(this, fileid, filename, line)
    }

    #[inline(always)]
    pub unsafe fn declare_function_begin(this: *mut Self, name: *const i8, size: u32) {
        ((**(this as *const *const PlatformEmbeddedFileWriterBaseVtable)).declare_function_begin)(this, name, size)
    }

    #[inline(always)]
    pub unsafe fn declare_function_end(this: *mut Self, name: *const i8) {
        ((**(this as *const *const PlatformEmbeddedFileWriterBaseVtable)).declare_function_end)(this, name)
    }

    #[inline(always)]
    pub unsafe fn dyn_hex_literal(this: *mut Self, value: usize) -> i32 {
        ((**(this as *const *const PlatformEmbeddedFileWriterBaseVtable)).hex_literal)(this, value)
    }

    #[inline(always)]
    pub unsafe fn comment(this: *mut Self, string: *const i8) {
        ((**(this as *const *const PlatformEmbeddedFileWriterBaseVtable)).comment)(this, string)
    }

    #[inline]
    pub unsafe fn newline(this: *mut Self) { rt::fprintf((*this).fp, c"\n".as_ptr(), rt::va!()); }

    #[inline(always)]
    pub unsafe fn file_prologue(this: *mut Self) {
        ((**(this as *const *const PlatformEmbeddedFileWriterBaseVtable)).file_prologue)(this)
    }

    #[inline(always)]
    pub unsafe fn declare_external_filename(this: *mut Self, fileid: i32, filename: *const i8) {
        ((**(this as *const *const PlatformEmbeddedFileWriterBaseVtable)).declare_external_filename)(
            this, fileid, filename,
        )
    }

    #[inline(always)]
    pub unsafe fn file_epilogue(this: *mut Self) {
        ((**(this as *const *const PlatformEmbeddedFileWriterBaseVtable)).file_epilogue)(this)
    }

    #[inline(always)]
    pub unsafe fn indented_data_directive(this: *mut Self, directive: DataDirective) -> i32 {
        ((**(this as *const *const PlatformEmbeddedFileWriterBaseVtable)).indented_data_directive)(
            this,
            directive as u32,
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_byte_chunk_data_directive(this: *const Self) -> DataDirective {
        DataDirective::from_raw(
            ((**(this as *const *const PlatformEmbeddedFileWriterBaseVtable)).byte_chunk_data_directive)(this)
        )
    }

    #[inline]
    pub unsafe fn byte_chunk_data_directive(this: *const Self) -> DataDirective { DataDirective::Octa }

    #[inline(always)]
    pub unsafe fn dyn_write_byte_chunk(this: *mut Self, data: *const u8) -> i32 {
        ((**(this as *const *const PlatformEmbeddedFileWriterBaseVtable)).write_byte_chunk)(this, data)
    }

    /// This awkward interface works around the fact that unwind data emission
    /// is both high-level and platform-dependent. The former implies it should
    /// live in EmbeddedFileWriter, but code there should be platform-independent.
    ///
    /// Emits unwinding data on x64 Windows, and does nothing otherwise.
    #[inline]
    pub unsafe fn maybe_emit_unwind_data(
        this: *mut Self,
        unwind_info_symbol: *const i8,
        embedded_blob_data_symbol: *const i8,
        blob: *const EmbeddedData,
        unwind_infos: *const rt::c_void,
    ) {
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformEmbeddedFileWriterBaseVtable {
    pub destroy: unsafe fn(*mut PlatformEmbeddedFileWriterBase),
    pub delete: unsafe fn(*mut PlatformEmbeddedFileWriterBase),
    pub section_text: unsafe fn(*mut PlatformEmbeddedFileWriterBase),
    pub section_ro_data: unsafe fn(*mut PlatformEmbeddedFileWriterBase),
    pub align_to_code_alignment: unsafe fn(*mut PlatformEmbeddedFileWriterBase),
    pub align_to_page_size_if_needed: unsafe fn(*mut PlatformEmbeddedFileWriterBase),
    pub align_to_data_alignment: unsafe fn(*mut PlatformEmbeddedFileWriterBase),
    pub declare_uint32: unsafe fn(*mut PlatformEmbeddedFileWriterBase, *const i8, u32),
    pub declare_symbol_global: unsafe fn(*mut PlatformEmbeddedFileWriterBase, *const i8),
    pub declare_label: unsafe fn(*mut PlatformEmbeddedFileWriterBase, *const i8),
    pub declare_label_prolog: unsafe fn(*mut PlatformEmbeddedFileWriterBase, *const i8),
    pub declare_label_epilogue: unsafe fn(*mut PlatformEmbeddedFileWriterBase),
    pub source_info: unsafe fn(*mut PlatformEmbeddedFileWriterBase, i32, *const i8, i32),
    pub declare_function_begin: unsafe fn(*mut PlatformEmbeddedFileWriterBase, *const i8, u32),
    pub declare_function_end: unsafe fn(*mut PlatformEmbeddedFileWriterBase, *const i8),
    pub hex_literal: unsafe fn(*mut PlatformEmbeddedFileWriterBase, usize) -> i32,
    pub comment: unsafe fn(*mut PlatformEmbeddedFileWriterBase, *const i8),
    pub newline: unsafe fn(*mut PlatformEmbeddedFileWriterBase),
    pub file_prologue: unsafe fn(*mut PlatformEmbeddedFileWriterBase),
    pub declare_external_filename: unsafe fn(*mut PlatformEmbeddedFileWriterBase, i32, *const i8),
    pub file_epilogue: unsafe fn(*mut PlatformEmbeddedFileWriterBase),
    pub indented_data_directive: unsafe fn(*mut PlatformEmbeddedFileWriterBase, u32) -> i32,
    pub byte_chunk_data_directive: unsafe fn(*const PlatformEmbeddedFileWriterBase) -> u32,
    pub write_byte_chunk: unsafe fn(*mut PlatformEmbeddedFileWriterBase, *const u8) -> i32,
    pub maybe_emit_unwind_data:
        unsafe fn(*mut PlatformEmbeddedFileWriterBase, *const i8, *const i8, *const EmbeddedData, *const rt::c_void),
}

pub static PLATFORM_EMBEDDED_FILE_WRITER_BASE_VTABLE: rt::Const<(rt::VTable<PlatformEmbeddedFileWriterBaseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PlatformEmbeddedFileWriterBaseVtable {
            destroy: PlatformEmbeddedFileWriterBase::destroy,
            delete: |p0| unsafe {
                PlatformEmbeddedFileWriterBase::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            section_text: |p0| rt::pure_virtual(),
            section_ro_data: |p0| rt::pure_virtual(),
            align_to_code_alignment: |p0| rt::pure_virtual(),
            align_to_page_size_if_needed: PlatformEmbeddedFileWriterBase::align_to_page_size_if_needed,
            align_to_data_alignment: |p0| rt::pure_virtual(),
            declare_uint32: |p0, p1, p2| rt::pure_virtual(),
            declare_symbol_global: |p0, p1| rt::pure_virtual(),
            declare_label: |p0, p1| rt::pure_virtual(),
            declare_label_prolog: PlatformEmbeddedFileWriterBase::declare_label_prolog,
            declare_label_epilogue: PlatformEmbeddedFileWriterBase::declare_label_epilogue,
            source_info: |p0, p1, p2, p3| rt::pure_virtual(),
            declare_function_begin: |p0, p1, p2| rt::pure_virtual(),
            declare_function_end: |p0, p1| rt::pure_virtual(),
            hex_literal: PlatformEmbeddedFileWriterBase::hex_literal,
            comment: |p0, p1| rt::pure_virtual(),
            newline: PlatformEmbeddedFileWriterBase::newline,
            file_prologue: |p0| rt::pure_virtual(),
            declare_external_filename: |p0, p1, p2| rt::pure_virtual(),
            file_epilogue: |p0| rt::pure_virtual(),
            indented_data_directive: |p0, p1| rt::pure_virtual(),
            byte_chunk_data_directive: |p0| unsafe {
                PlatformEmbeddedFileWriterBase::byte_chunk_data_directive(p0) as u32
            },
            write_byte_chunk: PlatformEmbeddedFileWriterBase::write_byte_chunk,
            maybe_emit_unwind_data: PlatformEmbeddedFileWriterBase::maybe_emit_unwind_data,
        },
    },));

rt::forward!(PlatformEmbeddedFileWriterBase as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

pub unsafe fn pointer_size_directive() -> DataDirective {
    if SYSTEM_POINTER_SIZE == 8 {
        DataDirective::Quad
    } else {
        let _cmp = cmp_eq_impl_i32(4, SYSTEM_POINTER_SIZE);
        rt::check!(_cmp, v8_fatal, c"4 == kSystemPointerSize");
        DataDirective::Long
    }
}

impl PlatformEmbeddedFileWriterBase {
    /// Returns the number of printed characters.
    pub unsafe fn hex_literal(this: *mut Self, value: usize) -> i32 {
        rt::fprintf((*this).fp, c"0x%lx".as_ptr(), rt::va!(value))
    }
}

pub unsafe fn data_directive_size(directive: DataDirective) -> i32 {
    match directive {
        DataDirective::Byte => 1,
        DataDirective::Long => 4,
        DataDirective::Quad => 8,
        DataDirective::Octa => 16,
    }
}

impl PlatformEmbeddedFileWriterBase {
    pub unsafe fn write_byte_chunk(this: *mut Self, data: *const u8) -> i32 {
        let size = data_directive_size(Self::dyn_byte_chunk_data_directive(this)) as usize;
        let half_size = size / 2;
        let mut high: usize = 0;
        let mut low: usize = 0;
        match size {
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
                rt::memcpy(&raw mut high as *mut rt::c_void, data.add(half_size) as *const rt::c_void, half_size);
                rt::memcpy(&raw mut low as *mut rt::c_void, data as *const rt::c_void, half_size);
            }
            _ => {
                unreachable!();
            }
        }
        if high != 0 {
            rt::fprintf(Self::fp(this), c"0x%lx%016lx".as_ptr(), rt::va!(high, low))
        } else {
            rt::fprintf(Self::fp(this), c"0x%lx".as_ptr(), rt::va!(low))
        }
    }
}

pub unsafe fn default_embedded_target_arch() -> EmbeddedTargetArch { EmbeddedTargetArch::X64 }

pub unsafe fn to_embedded_target_arch(s: *const i8) -> EmbeddedTargetArch {
    if s.is_null() {
        return default_embedded_target_arch();
    }
    rt::scoped!(string, string = string::with_s(s, rt::zeroed!(allocator<i8>)));
    if eq_str(&raw const string, c"arm".as_ptr()) {
        EmbeddedTargetArch::Arm
    } else if eq_str(&raw const string, c"arm64".as_ptr()) {
        EmbeddedTargetArch::Arm64
    } else if eq_str(&raw const string, c"ia32".as_ptr()) {
        EmbeddedTargetArch::IA32
    } else if eq_str(&raw const string, c"x64".as_ptr()) {
        EmbeddedTargetArch::X64
    } else {
        EmbeddedTargetArch::Generic
    }
}

pub unsafe fn default_embedded_target_os() -> EmbeddedTargetOs { EmbeddedTargetOs::Generic }

pub unsafe fn to_embedded_target_os(s: *const i8) -> EmbeddedTargetOs {
    if s.is_null() {
        return default_embedded_target_os();
    }
    rt::scoped!(string, string = string::with_s(s, rt::zeroed!(allocator<i8>)));
    // Python 3.9+ on IBM i returns os400 as sys.platform instead of aix
    if eq_str(&raw const string, c"aix".as_ptr()) || eq_str(&raw const string, c"os400".as_ptr()) {
        EmbeddedTargetOs::AIX
    } else if eq_str(&raw const string, c"android".as_ptr()) {
        EmbeddedTargetOs::Android
    } else if eq_str(&raw const string, c"chromeos".as_ptr()) {
        EmbeddedTargetOs::ChromeOS
    } else if eq_str(&raw const string, c"fuchsia".as_ptr()) {
        EmbeddedTargetOs::Fuchsia
    } else if eq_str(&raw const string, c"ios".as_ptr()) || eq_str(&raw const string, c"mac".as_ptr()) {
        EmbeddedTargetOs::Mac
    } else if eq_str(&raw const string, c"win".as_ptr()) {
        EmbeddedTargetOs::Win
    } else if eq_str(&raw const string, c"starboard".as_ptr()) {
        EmbeddedTargetOs::Starboard
    } else if eq_str(&raw const string, c"zos".as_ptr()) {
        EmbeddedTargetOs::ZOS
    } else {
        EmbeddedTargetOs::Generic
    }
}

/// The factory function. Returns the appropriate platform-specific instance.
pub unsafe fn new_platform_embedded_file_writer(
    target_arch: *const i8,
    target_os: *const i8,
) -> unique_ptr<PlatformEmbeddedFileWriterBase, default_delete<PlatformEmbeddedFileWriterBase>> {
    let embedded_target_arch = to_embedded_target_arch(target_arch);
    let mut embedded_target_os = to_embedded_target_os(target_os);
    if matches!(embedded_target_os, EmbeddedTargetOs::Starboard) {
        // target OS is "Starboard" for all starboard build so we need to
        // use host OS macros to decide which writer to use.
        // Cobalt also has Windows-based Posix target platform,
        // in which case generic writer should be used.
        match default_embedded_target_os() {
            EmbeddedTargetOs::Mac => {
                // V8_TARGET_OS_WIN is used to enable WINDOWS-specific assembly code,
                // for windows-hosted non-windows targets, we should still fallback to
                // the generic writer.

                embedded_target_os = default_embedded_target_os();
            }
            _ => {
                // In the block below, we will use WriterGeneric for other cases.
            }
        }
    }
    if matches!(embedded_target_os, EmbeddedTargetOs::AIX) {
        unique_ptr::<PlatformEmbeddedFileWriterBase, default_delete<PlatformEmbeddedFileWriterBase>>::from_unique_ptr::<
            unique_ptr<PlatformEmbeddedFileWriterAIX, default_delete<PlatformEmbeddedFileWriterAIX>>,
            PlatformEmbeddedFileWriterAIX,
        >(
            &mut rt::scoped(make_unique_embedded_target_arch::<PlatformEmbeddedFileWriterAIX>(
                embedded_target_arch,
                embedded_target_os,
            ))
            .0,
        )
    } else if matches!(embedded_target_os, EmbeddedTargetOs::Mac) {
        unique_ptr::<PlatformEmbeddedFileWriterBase, default_delete<PlatformEmbeddedFileWriterBase>>::from_unique_ptr::<
            unique_ptr<PlatformEmbeddedFileWriterMac, default_delete<PlatformEmbeddedFileWriterMac>>,
            PlatformEmbeddedFileWriterMac,
        >(
            &mut rt::scoped(make_unique_embedded_target_arch::<PlatformEmbeddedFileWriterMac>(
                embedded_target_arch,
                embedded_target_os,
            ))
            .0,
        )
    } else if matches!(embedded_target_os, EmbeddedTargetOs::Win) {
        unique_ptr::<PlatformEmbeddedFileWriterBase, default_delete<PlatformEmbeddedFileWriterBase>>::from_unique_ptr::<
            unique_ptr<PlatformEmbeddedFileWriterWin, default_delete<PlatformEmbeddedFileWriterWin>>,
            PlatformEmbeddedFileWriterWin,
        >(
            &mut rt::scoped(make_unique_embedded_target_arch::<PlatformEmbeddedFileWriterWin>(
                embedded_target_arch,
                embedded_target_os,
            ))
            .0,
        )
    } else if matches!(embedded_target_os, EmbeddedTargetOs::ZOS) {
        unique_ptr::<PlatformEmbeddedFileWriterBase, default_delete<PlatformEmbeddedFileWriterBase>>::from_unique_ptr::<
            unique_ptr<PlatformEmbeddedFileWriterZOS, default_delete<PlatformEmbeddedFileWriterZOS>>,
            PlatformEmbeddedFileWriterZOS,
        >(
            &mut rt::scoped(make_unique_embedded_target_arch::<PlatformEmbeddedFileWriterZOS>(
                embedded_target_arch,
                embedded_target_os,
            ))
            .0,
        )
    } else {
        unique_ptr::<PlatformEmbeddedFileWriterBase, default_delete<PlatformEmbeddedFileWriterBase>>::from_unique_ptr::<
            unique_ptr<PlatformEmbeddedFileWriterGeneric, default_delete<PlatformEmbeddedFileWriterGeneric>>,
            PlatformEmbeddedFileWriterGeneric,
        >(
            &mut rt::scoped(make_unique::<
                PlatformEmbeddedFileWriterGeneric,
                unique_ptr<PlatformEmbeddedFileWriterGeneric, default_delete<PlatformEmbeddedFileWriterGeneric>>,
            >(PlatformEmbeddedFileWriterGeneric::new(
                embedded_target_arch,
                embedded_target_os,
            )))
            .0,
        )
    }
}
