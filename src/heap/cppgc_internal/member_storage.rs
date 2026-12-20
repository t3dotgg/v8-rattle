// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/member-storage.cc, src/heap/cppgc-internal/member-storage.h

use crate::include::cppgc::internal::member_storage::{CageBaseGlobal, CageBaseGlobal_Base, CompressedPointer};
use crate::include::cppgc::member::MemberBase;

pub static CageBaseGlobal_g_base_: rt::Global<CageBaseGlobal_Base> = rt::Global::new(CageBaseGlobal_Base {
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
pub unsafe extern "C" fn _cppgc_internal_Decompress_Compressed_Pointer_c(p0: u32) -> *mut rt::c_void {
    _cppgc_internal_Decompress_Compressed_Pointer(p0)
}

pub unsafe fn _cppgc_internal_Decompress_Compressed_Pointer(cmprsd: u32) -> *mut rt::c_void {
    CompressedPointer::Decompress(cmprsd)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberDebugHelper {
    pub _empty: u8,
}

impl MemberDebugHelper {
    #[inline]
    pub unsafe fn Uncompress(m: *mut MemberBase<CompressedPointer>) -> *mut rt::c_void {
        MemberBase::<CompressedPointer>::internal_GetRaw_const_a1a07(m) as *mut rt::c_void
    }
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
pub unsafe extern "C" fn _cppgc_internal_Uncompress_Member_c(p0: *mut rt::c_void) -> *mut rt::c_void {
    _cppgc_internal_Uncompress_Member(p0)
}

pub unsafe fn _cppgc_internal_Uncompress_Member(m: *mut rt::c_void) -> *mut rt::c_void {
    MemberDebugHelper::Uncompress(m as *mut MemberBase<CompressedPointer>)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CageBaseGlobalUpdater {
    pub _empty: u8,
}

impl CageBaseGlobalUpdater {
    #[inline]
    pub unsafe fn UpdateCageBase(cage_base: usize) {
        *(*CageBaseGlobal_g_base_.p()).base() = cage_base | CageBaseGlobal::kLowerHalfWordMask;
    }
}
