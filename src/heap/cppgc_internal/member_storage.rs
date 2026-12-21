// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/member-storage.cc, src/heap/cppgc-internal/member-storage.h

use crate::include::cppgc::internal::member_storage::{CageBaseGlobal, CompressedPointer};
use crate::include::cppgc::member::MemberBase;
use rt::{Place as _, Ptr, Text as _};
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::member_storage::CageBaseGlobalBase;
#[cfg(feature = "libv8.so")]
use crate::imports::G_BASE;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CageBaseGlobalUpdater {
    pub _empty: u8,
}

impl CageBaseGlobalUpdater {
    #[inline]
    pub unsafe fn update_cage_base(cage_base: usize) {
        *G_BASE.p().base().m() = cage_base | CageBaseGlobal::LOWER_HALF_WORD_MASK;
    }
}

#[cfg(not(feature = "libv8.so"))]
pub static G_BASE: rt::Global<CageBaseGlobalBase> = rt::Global::new(CageBaseGlobalBase {
    cache_line: [
        -1, -1, -1, -1, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ],
});

#[cfg(not(any(
    feature = "v8_heap_base_unittests",
    feature = "bigint_shell",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "libv8_debug_helper.so",
    feature = "metagen"
)))]
#[unsafe(export_name = "_cppgc_internal_Decompress_Compressed_Pointer")]
pub unsafe extern "C" fn _cppgc_internal_decompress_compressed_pointer_c(p0: u32) -> *mut rt::c_void {
    _cppgc_internal_decompress_compressed_pointer(p0).raw()
}

pub unsafe fn _cppgc_internal_decompress_compressed_pointer(cmprsd: u32) -> Ptr<rt::c_void> {
    CompressedPointer::decompress(cmprsd)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberDebugHelper {
    pub _empty: u8,
}

impl MemberDebugHelper {
    #[inline]
    pub unsafe fn uncompress(m: Ptr<MemberBase<CompressedPointer>>) -> Ptr<rt::c_void> { m.get_raw() }
}

#[cfg(not(any(
    feature = "v8_heap_base_unittests",
    feature = "bigint_shell",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "libv8_debug_helper.so",
    feature = "metagen"
)))]
#[unsafe(export_name = "_cppgc_internal_Uncompress_Member")]
pub unsafe extern "C" fn _cppgc_internal_uncompress_member_c(p0: *mut rt::c_void) -> *mut rt::c_void {
    _cppgc_internal_uncompress_member(Ptr::new(p0)).raw()
}

pub unsafe fn _cppgc_internal_uncompress_member(m: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
    MemberDebugHelper::uncompress(m.cast())
}
