// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/member-storage.h

use crate::include::cppgc::internal::api_constants::{kCagedHeapReservationAlignment, kPointerCompressionShift};
use crate::include::cppgc::sentinel_pointer::SentinelPointer;
use crate::lib::__atomic::atomic::{__atomic_base_u32_0, atomic_u32};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::src::copies::lib::__atomic::atomic::__atomic_base_const_void_ptr_0;
use crate::src::heap::cppgc_internal::member_storage::CageBaseGlobal_g_base_;
use crate::src::heap::cppgc_internal::visitor::{
    ConservativeTracingVisitor_TraceConservativelyIfNeeded_Lambda_104,
    ConservativeTracingVisitor_TraceConservatively_Lambda,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CageBaseGlobal {
    pub _empty: u8,
}

impl CageBaseGlobal {
    #[inline(always)]
    pub unsafe fn Get() -> usize { *(*CageBaseGlobal_g_base_.p()).base() }

    #[inline(always)]
    pub unsafe fn IsSet() -> bool { (*(*CageBaseGlobal_g_base_.p()).base() & !Self::kLowerHalfWordMask) != 0 }

    // We keep the lower halfword as ones to speed up decompression.
    pub const kLowerHalfWordMask: usize = kCagedHeapReservationAlignment - 1;
}

#[repr(C, align(64))]
#[derive(Clone, Copy)]
pub struct CageBaseGlobal_Base {
    pub cache_line: [i8; 64],
}

impl CageBaseGlobal_Base {
    #[inline(always)]
    pub unsafe fn base(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedPointer {
    // All constructors initialize `value_`. Do not add a default value here as it
    // results in a non-atomic write on some builds, even when the atomic version
    // of the constructor is used.
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedPointer_AtomicInitializerTag {
    pub _empty: u8,
}

impl CompressedPointer {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { value_: 0 } }

    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, value: *const rt::c_void, p2: CompressedPointer_AtomicInitializerTag) {
        Self::StoreAtomic(this, value);
    }

    #[inline(always)]
    pub unsafe fn new_void_ptr(ptr: *const rt::c_void) -> Self { Self { value_: Self::Compress(ptr) } }

    #[inline(always)]
    pub unsafe fn Load(self) -> *const rt::c_void { Self::Decompress(self.value_) }

    #[inline(always)]
    pub unsafe fn LoadAtomic(this: *const Self) -> *const rt::c_void {
        Self::Decompress(__atomic_base_u32_0::load(
            &raw const (*(&raw const (*this).value_ as *const atomic_u32)).base.base,
            memory_order_relaxed,
        ))
    }

    #[inline(always)]
    pub unsafe fn StoreAtomic(this: *mut Self, value: *const rt::c_void) {
        __atomic_base_u32_0::store(
            &raw mut (*(&raw mut (*this).value_ as *mut atomic_u32)).base.base,
            Self::Compress(value),
            memory_order_relaxed,
        );
    }

    #[inline(always)]
    pub unsafe fn Clear(this: *mut Self) { (*this).value_ = 0; }

    #[inline(always)]
    pub unsafe fn IsCleared(self) -> bool { self.value_ == 0 }

    #[inline(always)]
    pub unsafe fn IsSentinel(self) -> bool { self.value_ == Self::kCompressedSentinel }
}

#[inline(always)]
pub unsafe fn op_eq_CompressedPointer(a: CompressedPointer, b: CompressedPointer) -> bool { a.value_ == b.value_ }

impl CompressedPointer {
    #[inline(always)]
    pub unsafe fn Compress(ptr: *const rt::c_void) -> u32 {
        let uptr = ptr as usize;
        // Shift the pointer and truncate.
        let compressed = uptr.wrapping_shr(kPointerCompressionShift) as u32;
        compressed
    }

    #[inline(always)]
    pub unsafe fn Decompress(ptr: u32) -> *mut rt::c_void {
        let base = CageBaseGlobal::Get();
        Self::Decompress_usize(ptr, base)
    }

    #[inline(always)]
    pub unsafe fn Decompress_usize(ptr: u32, base: usize) -> *mut rt::c_void {
        // Sign-extend compressed pointer to full width. This ensure that normal
        // pointers have only 1s in the base part of the address. It's also
        // important to shift the unsigned value, as otherwise it would result in
        // undefined behavior.
        let mask: usize = (ptr as i32 as usize).wrapping_shl(kPointerCompressionShift);
        // Set the base part of the address for normal compressed pointers. Note
        // that nullptr and the sentinel value do not have 1s in the base part and
        // remain as-is in this operation.
        (mask & base) as *mut rt::c_void
    }

    pub const kCompressedSentinel: u32 = (SentinelPointer::kSentinelValue >> kPointerCompressionShift) as u32;

    #[inline(always)]
    pub unsafe fn internal_VisitPossiblePointers_Lambda_void_ptr_Lambda_200_67e69(
        address: *const rt::c_void,
        callback: ConservativeTracingVisitor_TraceConservativelyIfNeeded_Lambda_104,
    ) {
        let base = CageBaseGlobal::Get();
        // We may have random compressed pointers on stack (e.g. due to inlined
        // collections). These could be present in both halfwords.
        let compressed_low = address as usize as u32;
        ConservativeTracingVisitor_TraceConservativelyIfNeeded_Lambda_104::call(
            &raw const callback,
            Self::Decompress_usize(compressed_low, base),
        );
        let compressed_high = (address as usize).wrapping_shr((size_of::<u32>() * 8) as u32) as u32;
        ConservativeTracingVisitor_TraceConservativelyIfNeeded_Lambda_104::call(
            &raw const callback,
            Self::Decompress_usize(compressed_high, base),
        );
        // Iterate possible intermediate values, see `Decompress()`. The intermediate
        // value of decompressing is a 64-bit value where 35 bits are the offset. We
        // don't assume sign extension is stored and recover that part.
        //
        // Note that this case conveniently also recovers the full pointer.
        let intermediate_sign_extended: usize =
            address as usize | internal_CompressedPointer_VisitPossiblePointers_Lambda_kSignExtensionMask_219_27095;
        ConservativeTracingVisitor_TraceConservativelyIfNeeded_Lambda_104::call(
            &raw const callback,
            (intermediate_sign_extended & base) as *mut rt::c_void,
        );
    }

    #[inline(always)]
    pub unsafe fn internal_VisitPossiblePointers_Lambda_void_ptr_Lambda_200_70bd2(
        address: *const rt::c_void,
        callback: ConservativeTracingVisitor_TraceConservatively_Lambda,
    ) {
        let base = CageBaseGlobal::Get();
        // We may have random compressed pointers on stack (e.g. due to inlined
        // collections). These could be present in both halfwords.
        let compressed_low = address as usize as u32;
        ConservativeTracingVisitor_TraceConservatively_Lambda::call(
            &raw const callback,
            Self::Decompress_usize(compressed_low, base),
        );
        let compressed_high = (address as usize).wrapping_shr((size_of::<u32>() * 8) as u32) as u32;
        ConservativeTracingVisitor_TraceConservatively_Lambda::call(
            &raw const callback,
            Self::Decompress_usize(compressed_high, base),
        );
        // Iterate possible intermediate values, see `Decompress()`. The intermediate
        // value of decompressing is a 64-bit value where 35 bits are the offset. We
        // don't assume sign extension is stored and recover that part.
        //
        // Note that this case conveniently also recovers the full pointer.
        let intermediate_sign_extended: usize =
            address as usize | internal_CompressedPointer_VisitPossiblePointers_Lambda_kSignExtensionMask_219_211c2;
        ConservativeTracingVisitor_TraceConservatively_Lambda::call(
            &raw const callback,
            (intermediate_sign_extended & base) as *mut rt::c_void,
        );
    }
}

// Iterate possible intermediate values, see `Decompress()`. The intermediate
// value of decompressing is a 64-bit value where 35 bits are the offset. We
// don't assume sign extension is stored and recover that part.
//
// Note that this case conveniently also recovers the full pointer.
pub const internal_CompressedPointer_VisitPossiblePointers_Lambda_kBitForIntermediateValue_217_d7837: usize =
    size_of::<u32>() * 8 + kPointerCompressionShift as usize;

pub const internal_CompressedPointer_VisitPossiblePointers_Lambda_kBitForIntermediateValue_217_73884: usize =
    size_of::<u32>() * 8 + kPointerCompressionShift as usize;

pub const internal_CompressedPointer_VisitPossiblePointers_Lambda_kSignExtensionMask_219_211c2: usize =
    !((1 << internal_CompressedPointer_VisitPossiblePointers_Lambda_kBitForIntermediateValue_217_d7837) - 1);

pub const internal_CompressedPointer_VisitPossiblePointers_Lambda_kSignExtensionMask_219_27095: usize =
    !((1 << internal_CompressedPointer_VisitPossiblePointers_Lambda_kBitForIntermediateValue_217_73884) - 1);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawPointer {
    // All constructors initialize `ptr_`. Do not add a default value here as it
    // results in a non-atomic write on some builds, even when the atomic version
    // of the constructor is used.
    pub ptr_: *const rt::c_void,
}

impl RawPointer {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { ptr_: std::ptr::null::<rt::c_void>() } }

    #[inline(always)]
    pub unsafe fn new_void_ptr(ptr: *const rt::c_void) -> Self { Self { ptr_: ptr } }

    #[inline(always)]
    pub unsafe fn Load(self) -> *const rt::c_void { self.ptr_ }

    #[inline(always)]
    pub unsafe fn LoadAtomic(this: *const Self) -> *const rt::c_void {
        __atomic_base_const_void_ptr_0::load(
            &raw const (*this).ptr_ as *const __atomic_base_const_void_ptr_0,
            memory_order_relaxed,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn StoreAtomic(this: *mut Self, ptr: *const rt::c_void) {
        __atomic_base_const_void_ptr_0::store(
            &raw mut (*this).ptr_ as *mut __atomic_base_const_void_ptr_0,
            ptr,
            memory_order_relaxed,
        );
    }
}

#[inline(always)]
pub unsafe fn op_eq(a: RawPointer, b: RawPointer) -> bool { a.ptr_ == b.ptr_ }
