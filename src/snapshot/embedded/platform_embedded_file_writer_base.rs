// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/embedded/platform-embedded-file-writer-base.cc, src/snapshot/embedded/platform-embedded-file-writer-base.h

use std::ptr;
use crate::lib::memory::{allocator, default_delete, make_unique, unique_ptr};
use crate::lib::string::{eq_str, string};
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::base::logging::{unreachable, v8_fatal};
use crate::src::common::globals::SYSTEM_POINTER_SIZE;
use crate::src::snapshot::copies::lib::memory::{
    make_unique_platform_embedded_file_writer_aix, make_unique_platform_embedded_file_writer_mac,
    make_unique_platform_embedded_file_writer_win, make_unique_platform_embedded_file_writer_zos,
};
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::snapshot::embedded::platform_embedded_file_writer_generic::PlatformEmbeddedFileWriterGeneric;
use rt::{Place as _, Ptr, Text as _};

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
    pub vptr: Ptr<rt::Table>,
    pub fp: Ptr<IOFILE>,
}

impl PlatformEmbeddedFileWriterBase {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PLATFORM_EMBEDDED_FILE_WRITER_BASE_VTABLE)), fp: Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<PlatformEmbeddedFileWriterBaseVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline]
    pub unsafe fn set_file(&self, fp: Ptr<IOFILE>) { self.m().fp = fp; }

    #[inline]
    pub unsafe fn fp(&self) -> Ptr<IOFILE> { self.fp }

    #[inline(always)]
    pub unsafe fn section_text(&self) {
        ((*self.p().cast::<Ptr<PlatformEmbeddedFileWriterBaseVtable>>()).section_text)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn section_ro_data(&self) {
        ((*self.p().cast::<Ptr<PlatformEmbeddedFileWriterBaseVtable>>()).section_ro_data)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn align_to_code_alignment(&self) {
        ((*self.p().cast::<Ptr<PlatformEmbeddedFileWriterBaseVtable>>()).align_to_code_alignment)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_align_to_page_size_if_needed(&self) {
        ((*self.p().cast::<Ptr<PlatformEmbeddedFileWriterBaseVtable>>()).align_to_page_size_if_needed)(self.p().raw())
    }

    #[inline]
    pub unsafe fn align_to_page_size_if_needed(&self) {}

    #[inline(always)]
    pub unsafe fn align_to_data_alignment(&self) {
        ((*self.p().cast::<Ptr<PlatformEmbeddedFileWriterBaseVtable>>()).align_to_data_alignment)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn declare_uint32(&self, name: Ptr<i8>, value: u32) {
        ((*self.p().cast::<Ptr<PlatformEmbeddedFileWriterBaseVtable>>()).declare_uint32)(
            self.p().raw(),
            name.raw(),
            value,
        )
    }

    #[inline(always)]
    pub unsafe fn declare_symbol_global(&self, name: Ptr<i8>) {
        ((*self.p().cast::<Ptr<PlatformEmbeddedFileWriterBaseVtable>>()).declare_symbol_global)(
            self.p().raw(),
            name.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn declare_label(&self, name: Ptr<i8>) {
        ((*self.p().cast::<Ptr<PlatformEmbeddedFileWriterBaseVtable>>()).declare_label)(self.p().raw(), name.raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_declare_label_prolog(&self, name: Ptr<i8>) {
        ((*self.p().cast::<Ptr<PlatformEmbeddedFileWriterBaseVtable>>()).declare_label_prolog)(
            self.p().raw(),
            name.raw(),
        )
    }

    #[inline]
    pub unsafe fn declare_label_prolog(&self, name: Ptr<i8>) {}

    #[inline(always)]
    pub unsafe fn dyn_declare_label_epilogue(&self) {
        ((*self.p().cast::<Ptr<PlatformEmbeddedFileWriterBaseVtable>>()).declare_label_epilogue)(self.p().raw())
    }

    #[inline]
    pub unsafe fn declare_label_epilogue(&self) {}

    #[inline(always)]
    pub unsafe fn source_info(&self, fileid: i32, filename: Ptr<i8>, line: i32) {
        ((*self.p().cast::<Ptr<PlatformEmbeddedFileWriterBaseVtable>>()).source_info)(
            self.p().raw(),
            fileid,
            filename.raw(),
            line,
        )
    }

    #[inline(always)]
    pub unsafe fn declare_function_begin(&self, name: Ptr<i8>, size: u32) {
        ((*self.p().cast::<Ptr<PlatformEmbeddedFileWriterBaseVtable>>()).declare_function_begin)(
            self.p().raw(),
            name.raw(),
            size,
        )
    }

    #[inline(always)]
    pub unsafe fn declare_function_end(&self, name: Ptr<i8>) {
        ((*self.p().cast::<Ptr<PlatformEmbeddedFileWriterBaseVtable>>()).declare_function_end)(
            self.p().raw(),
            name.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_hex_literal(&self, value: usize) -> i32 {
        ((*self.p().cast::<Ptr<PlatformEmbeddedFileWriterBaseVtable>>()).hex_literal)(self.p().raw(), value)
    }

    #[inline(always)]
    pub unsafe fn comment(&self, string: Ptr<i8>) {
        ((*self.p().cast::<Ptr<PlatformEmbeddedFileWriterBaseVtable>>()).comment)(self.p().raw(), string.raw())
    }

    #[inline]
    pub unsafe fn newline(&self) { rt::fprintf(self.fp, c"\n".p(), rt::va!()); }

    #[inline(always)]
    pub unsafe fn file_prologue(&self) {
        ((*self.p().cast::<Ptr<PlatformEmbeddedFileWriterBaseVtable>>()).file_prologue)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn declare_external_filename(&self, fileid: i32, filename: Ptr<i8>) {
        ((*self.p().cast::<Ptr<PlatformEmbeddedFileWriterBaseVtable>>()).declare_external_filename)(
            self.p().raw(),
            fileid,
            filename.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn file_epilogue(&self) {
        ((*self.p().cast::<Ptr<PlatformEmbeddedFileWriterBaseVtable>>()).file_epilogue)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn indented_data_directive(&self, directive: DataDirective) -> i32 {
        ((*self.p().cast::<Ptr<PlatformEmbeddedFileWriterBaseVtable>>()).indented_data_directive)(
            self.p().raw(),
            directive as u32,
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_byte_chunk_data_directive(&self) -> DataDirective {
        DataDirective::from_raw(
            ((*self.p().cast::<Ptr<PlatformEmbeddedFileWriterBaseVtable>>()).byte_chunk_data_directive)(self.p().raw())
        )
    }

    #[inline]
    pub unsafe fn byte_chunk_data_directive(&self) -> DataDirective { DataDirective::Octa }

    #[inline(always)]
    pub unsafe fn dyn_write_byte_chunk(&self, data: Ptr<u8>) -> i32 {
        ((*self.p().cast::<Ptr<PlatformEmbeddedFileWriterBaseVtable>>()).write_byte_chunk)(self.p().raw(), data.raw())
    }

    /// This awkward interface works around the fact that unwind data emission
    /// is both high-level and platform-dependent. The former implies it should
    /// live in EmbeddedFileWriter, but code there should be platform-independent.
    ///
    /// Emits unwinding data on x64 Windows, and does nothing otherwise.
    #[inline]
    pub unsafe fn maybe_emit_unwind_data(
        &self,
        unwind_info_symbol: Ptr<i8>,
        embedded_blob_data_symbol: Ptr<i8>,
        blob: Ptr<EmbeddedData>,
        unwind_infos: Ptr<rt::c_void>,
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
        type_info: ptr::null(),
        slots: PlatformEmbeddedFileWriterBaseVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            section_text: |p0| rt::pure_virtual(),
            section_ro_data: |p0| rt::pure_virtual(),
            align_to_code_alignment: |p0| rt::pure_virtual(),
            align_to_page_size_if_needed: |p0| unsafe { (*p0).align_to_page_size_if_needed() },
            align_to_data_alignment: |p0| rt::pure_virtual(),
            declare_uint32: |p0, p1, p2| rt::pure_virtual(),
            declare_symbol_global: |p0, p1| rt::pure_virtual(),
            declare_label: |p0, p1| rt::pure_virtual(),
            declare_label_prolog: |p0, p1| unsafe { (*p0).declare_label_prolog(Ptr::new(p1)) },
            declare_label_epilogue: |p0| unsafe { (*p0).declare_label_epilogue() },
            source_info: |p0, p1, p2, p3| rt::pure_virtual(),
            declare_function_begin: |p0, p1, p2| rt::pure_virtual(),
            declare_function_end: |p0, p1| rt::pure_virtual(),
            hex_literal: |p0, p1| unsafe { (*p0).hex_literal(p1) },
            comment: |p0, p1| rt::pure_virtual(),
            newline: |p0| unsafe { (*p0).newline() },
            file_prologue: |p0| rt::pure_virtual(),
            declare_external_filename: |p0, p1, p2| rt::pure_virtual(),
            file_epilogue: |p0| rt::pure_virtual(),
            indented_data_directive: |p0, p1| rt::pure_virtual(),
            byte_chunk_data_directive: |p0| unsafe { (*p0).byte_chunk_data_directive() as u32 },
            write_byte_chunk: |p0, p1| unsafe { (*p0).write_byte_chunk(Ptr::new(p1)) },
            maybe_emit_unwind_data: |p0, p1, p2, p3, p4| unsafe {
                (*p0).maybe_emit_unwind_data(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4))
            },
        },
    },));

pub unsafe fn pointer_size_directive() -> DataDirective {
    if SYSTEM_POINTER_SIZE == 8 {
        DataDirective::Quad
    } else {
        let _cmp = 4 == SYSTEM_POINTER_SIZE;
        rt::check!(_cmp, v8_fatal, c"4 == kSystemPointerSize");
        DataDirective::Long
    }
}

impl PlatformEmbeddedFileWriterBase {
    /// Returns the number of printed characters.
    pub unsafe fn hex_literal(&self, value: usize) -> i32 { rt::fprintf(self.fp, c"0x%lx".p(), rt::va!(value)) }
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
    pub unsafe fn write_byte_chunk(&self, data: Ptr<u8>) -> i32 {
        let size = data_directive_size(self.dyn_byte_chunk_data_directive()) as usize;
        let half_size = size / 2;
        let mut high: usize = 0;
        let mut low: usize = 0;
        match size {
            1 => {
                low = *data as usize;
            }
            4 => {
                low = *data.cast::<u32>() as usize;
            }
            8 => {
                low = *data.cast::<usize>();
            }
            16 => {
                rt::memcpy(high.p().cast::<rt::c_void>(), data.add(half_size).cast::<rt::c_void>(), half_size);
                rt::memcpy(low.p().cast::<rt::c_void>(), data.cast::<rt::c_void>(), half_size);
            }
            _ => {
                unreachable!();
            }
        }
        if high != 0 {
            rt::fprintf(self.fp(), c"0x%lx%016lx".p(), rt::va!(high, low))
        } else {
            rt::fprintf(self.fp(), c"0x%lx".p(), rt::va!(low))
        }
    }
}

pub unsafe fn default_embedded_target_arch() -> EmbeddedTargetArch { EmbeddedTargetArch::X64 }

pub unsafe fn to_embedded_target_arch(s: Ptr<i8>) -> EmbeddedTargetArch {
    if s.is_null() {
        return default_embedded_target_arch();
    }
    rt::scoped!(string, string = string::with_value(s, rt::zeroed!(allocator<i8>)));
    if eq_str(string.p(), c"arm".p()) {
        EmbeddedTargetArch::Arm
    } else if eq_str(string.p(), c"arm64".p()) {
        EmbeddedTargetArch::Arm64
    } else if eq_str(string.p(), c"ia32".p()) {
        EmbeddedTargetArch::IA32
    } else if eq_str(string.p(), c"x64".p()) {
        EmbeddedTargetArch::X64
    } else {
        EmbeddedTargetArch::Generic
    }
}

pub unsafe fn default_embedded_target_os() -> EmbeddedTargetOs { EmbeddedTargetOs::Generic }

pub unsafe fn to_embedded_target_os(s: Ptr<i8>) -> EmbeddedTargetOs {
    if s.is_null() {
        return default_embedded_target_os();
    }
    rt::scoped!(string, string = string::with_value(s, rt::zeroed!(allocator<i8>)));
    // Python 3.9+ on IBM i returns os400 as sys.platform instead of aix
    if eq_str(string.p(), c"aix".p()) || eq_str(string.p(), c"os400".p()) {
        EmbeddedTargetOs::AIX
    } else if eq_str(string.p(), c"android".p()) {
        EmbeddedTargetOs::Android
    } else if eq_str(string.p(), c"chromeos".p()) {
        EmbeddedTargetOs::ChromeOS
    } else if eq_str(string.p(), c"fuchsia".p()) {
        EmbeddedTargetOs::Fuchsia
    } else if eq_str(string.p(), c"ios".p()) || eq_str(string.p(), c"mac".p()) {
        EmbeddedTargetOs::Mac
    } else if eq_str(string.p(), c"win".p()) {
        EmbeddedTargetOs::Win
    } else if eq_str(string.p(), c"starboard".p()) {
        EmbeddedTargetOs::Starboard
    } else if eq_str(string.p(), c"zos".p()) {
        EmbeddedTargetOs::ZOS
    } else {
        EmbeddedTargetOs::Generic
    }
}

/// The factory function. Returns the appropriate platform-specific instance.
pub unsafe fn new_platform_embedded_file_writer(
    target_arch: Ptr<i8>,
    target_os: Ptr<i8>,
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
        unique_ptr::<PlatformEmbeddedFileWriterBase, default_delete<PlatformEmbeddedFileWriterBase>>::from_unique_ptr(
            Ptr::to(
                &mut rt::scoped(make_unique_platform_embedded_file_writer_aix(
                    embedded_target_arch,
                    embedded_target_os,
                ))
                .0,
            ),
        )
    } else if matches!(embedded_target_os, EmbeddedTargetOs::Mac) {
        unique_ptr::<PlatformEmbeddedFileWriterBase, default_delete<PlatformEmbeddedFileWriterBase>>::from_unique_ptr(
            Ptr::to(
                &mut rt::scoped(make_unique_platform_embedded_file_writer_mac(
                    embedded_target_arch,
                    embedded_target_os,
                ))
                .0,
            ),
        )
    } else if matches!(embedded_target_os, EmbeddedTargetOs::Win) {
        unique_ptr::<PlatformEmbeddedFileWriterBase, default_delete<PlatformEmbeddedFileWriterBase>>::from_unique_ptr(
            Ptr::to(
                &mut rt::scoped(make_unique_platform_embedded_file_writer_win(
                    embedded_target_arch,
                    embedded_target_os,
                ))
                .0,
            ),
        )
    } else if matches!(embedded_target_os, EmbeddedTargetOs::ZOS) {
        unique_ptr::<PlatformEmbeddedFileWriterBase, default_delete<PlatformEmbeddedFileWriterBase>>::from_unique_ptr(
            Ptr::to(
                &mut rt::scoped(make_unique_platform_embedded_file_writer_zos(
                    embedded_target_arch,
                    embedded_target_os,
                ))
                .0,
            ),
        )
    } else {
        unique_ptr::<PlatformEmbeddedFileWriterBase, default_delete<PlatformEmbeddedFileWriterBase>>::from_unique_ptr(
            Ptr::to(
                &mut rt::scoped(make_unique::<
                    _,
                    unique_ptr<PlatformEmbeddedFileWriterGeneric, default_delete<PlatformEmbeddedFileWriterGeneric>>,
                >(PlatformEmbeddedFileWriterGeneric::new(
                    embedded_target_arch,
                    embedded_target_os,
                )))
                .0,
            ),
        )
    }
}
