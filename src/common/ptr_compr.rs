// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/ptr-compr-inl.h, src/common/ptr-compr.cc, src/common/ptr-compr.h

use crate::include::v8_internal::{GB, kNullAddress};
use crate::lib::__memory::assume_aligned::assume_aligned;
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::base::memory::{Memory, base_ReadUnalignedValue_usize_28_77a81, base_WriteUnalignedValue_usize_T_53_e5471};
use crate::src::common::globals::{PtrComprCageBase, kTaggedSize};
use crate::src::copies::base::macros::{RoundDown_4096_usize, RoundDown_4294967296_usize};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::heap::conservative_stack_visitor::{
    ConservativeStackVisitor, ConservativeStackVisitorBase_ConservativeStackVisitor_VisitPointer_Lambda_145,
    ConservativeStackVisitorBase_ConservativeStackVisitor_VisitPointer_Lambda_151,
    ConservativeStackVisitorBase_VisitPointer_Lambda,
};
use crate::src::heap::minor_mark_sweep::MinorMSConservativeStackVisitor;
use crate::src::heap::scavenger::YoungGenerationConservativeStackVisitor;
use crate::src::objects::tagged::Tagged_HeapObject;

impl PtrComprCageBase {
    // Always return the global/thread local cage base for isolate
    #[inline]
    pub unsafe fn new_Isolate_ptr(isolate: *const Isolate) -> Self {
        Self { address_: V8HeapCompressionSchemeImpl::<MainCage>::internal_base_690a9() }
    }

    #[inline]
    pub unsafe fn new_LocalIsolate_ptr(isolate: *const LocalIsolate) -> Self {
        Self { address_: V8HeapCompressionSchemeImpl::<MainCage>::internal_base_690a9() }
    }
}

impl<Cage: Copy> V8HeapCompressionSchemeImpl<Cage> {
    // static
    #[inline(always)]
    pub unsafe fn GetPtrComprCageBaseAddress(on_heap_addr: usize) -> usize { RoundDown_4294967296_usize(on_heap_addr) }

    // static
    #[inline(always)]
    pub unsafe fn CompressObject(tagged: usize) -> u32 { tagged as u32 }

    // static
    #[inline(always)]
    pub unsafe fn CompressAny(tagged: usize) -> u32 { tagged as u32 }
}

impl V8HeapCompressionSchemeImpl<MainCage> {
    // static
    #[inline(always)]
    pub unsafe fn internal_InitBase_usize_1f7b3(base: usize) {
        let _cmp = CmpEQImpl_usize_usize(base, Self::GetPtrComprCageBaseAddress(base));
        rt::check!(_cmp, V8_Fatal, c"base == GetPtrComprCageBaseAddress(base)");
        *MainCage_base_.p() = base;
    }

    // static
    #[inline(always)]
    pub unsafe fn internal_base_690a9() -> usize {
        let base = *MainCage_base_.p();
        assume_aligned(base as *mut rt::c_void) as usize
    }

    // static
    #[inline(always)]
    pub unsafe fn DecompressTaggedSigned(raw_value: u32) -> usize {
        // For runtime code the upper 32-bits of the Smi value do not matter.
        raw_value as usize
    }

    // static
    // PERF: C++ promises with V8_ASSUME that the low half of the result is `raw_value`, and most users want only that: they compare maps, or look at a tag. Rattle learns nothing from
    // a promise, so here the pointer is made of two halves, which also is cheaper for the inliner than `|`. tools/layout/polish.rs makes one load of the whole base again.
    #[inline(always)]
    pub unsafe fn internal_DecompressTagged_u32_2e3ea(raw_value: u32) -> usize {
        let base = MainCage_base_.p() as *const u32;
        core::mem::transmute::<Halves, usize>(Halves { low: raw_value, high: *base.add(1) })
    }

    #[inline(always)]
    pub unsafe fn internal_ProcessIntermediatePointers_Lambda_usize_Lambda_135_fd7d3(
        raw_value: usize,
        callback: ConservativeStackVisitorBase_VisitPointer_Lambda<ConservativeStackVisitor>,
    ) {
        // If pointer compression is enabled, we may have random compressed pointers
        // on the stack that may be used for subsequent operations.
        // Extract, decompress and trace both halfwords.
        let decompressed_low = Self::internal_DecompressTagged_u32_2e3ea(raw_value as u32);
        ConservativeStackVisitorBase_VisitPointer_Lambda::<ConservativeStackVisitor>::internal_call_usize_const_98e3f(
            &raw const callback,
            decompressed_low,
        );
        let decompressed_high =
            Self::internal_DecompressTagged_u32_2e3ea(raw_value.wrapping_shr((size_of::<u32>() * 8) as u32) as u32);
        ConservativeStackVisitorBase_VisitPointer_Lambda::<ConservativeStackVisitor>::internal_call_usize_const_98e3f(
            &raw const callback,
            decompressed_high,
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ProcessIntermediatePointers_Lambda_usize_Lambda_135_dff77(
        raw_value: usize,
        callback: ConservativeStackVisitorBase_VisitPointer_Lambda<YoungGenerationConservativeStackVisitor>,
    ) {
        // If pointer compression is enabled, we may have random compressed pointers
        // on the stack that may be used for subsequent operations.
        // Extract, decompress and trace both halfwords.
        let decompressed_low = Self::internal_DecompressTagged_u32_2e3ea(raw_value as u32);
        ConservativeStackVisitorBase_VisitPointer_Lambda::<YoungGenerationConservativeStackVisitor>::internal_call_usize_const_620b2(&raw const callback, decompressed_low);
        let decompressed_high =
            Self::internal_DecompressTagged_u32_2e3ea(raw_value.wrapping_shr((size_of::<u32>() * 8) as u32) as u32);
        ConservativeStackVisitorBase_VisitPointer_Lambda::<YoungGenerationConservativeStackVisitor>::internal_call_usize_const_620b2(&raw const callback, decompressed_high);
    }

    #[inline(always)]
    pub unsafe fn internal_ProcessIntermediatePointers_Lambda_usize_Lambda_135_0b8f1(
        raw_value: usize,
        callback: ConservativeStackVisitorBase_VisitPointer_Lambda<MinorMSConservativeStackVisitor>,
    ) {
        // If pointer compression is enabled, we may have random compressed pointers
        // on the stack that may be used for subsequent operations.
        // Extract, decompress and trace both halfwords.
        let decompressed_low = Self::internal_DecompressTagged_u32_2e3ea(raw_value as u32);
        ConservativeStackVisitorBase_VisitPointer_Lambda::<MinorMSConservativeStackVisitor>::internal_call_usize_const_bb4a0(&raw const callback, decompressed_low);
        let decompressed_high =
            Self::internal_DecompressTagged_u32_2e3ea(raw_value.wrapping_shr((size_of::<u32>() * 8) as u32) as u32);
        ConservativeStackVisitorBase_VisitPointer_Lambda::<MinorMSConservativeStackVisitor>::internal_call_usize_const_bb4a0(&raw const callback, decompressed_high);
    }
}

impl V8HeapCompressionSchemeImpl<TrustedCage> {
    #[inline(always)]
    pub unsafe fn internal_InitBase_usize_eb6a4(base: usize) {
        let _cmp = CmpEQImpl_usize_usize(base, Self::GetPtrComprCageBaseAddress(base));
        rt::check!(_cmp, V8_Fatal, c"base == GetPtrComprCageBaseAddress(base)");
        *TrustedCage_base_.p() = base;
    }

    #[inline(always)]
    pub unsafe fn internal_base_f94eb() -> usize {
        let base = *TrustedCage_base_.p();
        assume_aligned(base as *mut rt::c_void) as usize
    }

    #[inline(always)]
    pub unsafe fn internal_DecompressTagged_u32_72e3b(raw_value: u32) -> usize {
        let base = TrustedCage_base_.p() as *const u32;
        core::mem::transmute::<Halves, usize>(Halves { low: raw_value, high: *base.add(1) })
    }

    #[inline(always)]
    pub unsafe fn internal_ProcessIntermediatePointers_Lambda_usize_Lambda_135_125ba(
        raw_value: usize,
        callback: ConservativeStackVisitorBase_ConservativeStackVisitor_VisitPointer_Lambda_151,
    ) {
        // If pointer compression is enabled, we may have random compressed pointers
        // on the stack that may be used for subsequent operations.
        // Extract, decompress and trace both halfwords.
        let decompressed_low = Self::internal_DecompressTagged_u32_72e3b(raw_value as u32);
        ConservativeStackVisitorBase_ConservativeStackVisitor_VisitPointer_Lambda_151::call(
            &raw const callback,
            decompressed_low,
        );
        let decompressed_high =
            Self::internal_DecompressTagged_u32_72e3b(raw_value.wrapping_shr((size_of::<u32>() * 8) as u32) as u32);
        ConservativeStackVisitorBase_ConservativeStackVisitor_VisitPointer_Lambda_151::call(
            &raw const callback,
            decompressed_high,
        );
    }
}

impl ExternalCodeCompressionScheme {
    // static
    #[inline(always)]
    pub unsafe fn PrepareCageBaseAddress(on_heap_addr: usize) -> usize { RoundDown_4096_usize(on_heap_addr) }

    // static
    #[inline(always)]
    pub unsafe fn InitBase(base: usize) {
        let _cmp = CmpEQImpl_usize_usize(base, Self::PrepareCageBaseAddress(base));
        rt::check!(_cmp, V8_Fatal, c"base == PrepareCageBaseAddress(base)");
        *ExternalCodeCompressionScheme_base_.p() = base;
    }

    #[inline(always)]
    pub unsafe fn base() -> usize {
        let base = *ExternalCodeCompressionScheme_base_.p();
        assume_aligned(base as *mut rt::c_void) as usize
    }

    // static
    #[inline(always)]
    pub unsafe fn CompressObject(tagged: usize) -> u32 { tagged as u32 }

    // static
    #[inline(always)]
    pub unsafe fn CompressAny(tagged: usize) -> u32 { tagged as u32 }

    // static
    #[inline(always)]
    pub unsafe fn DecompressTagged(raw_value: u32) -> usize {
        let cage_base = Self::base();
        let mut diff = (raw_value as usize).wrapping_sub(cage_base as u32 as usize);
        // The cage base value was chosen such that it's less or equal than any
        // pointer in the cage, thus if we got a negative diff then it means that
        // the decompressed value is off by 4GB.
        if (diff as isize) < 0 {
            diff = diff.wrapping_add(4 * GB as usize);
        }
        let result = cage_base.wrapping_add(diff);
        result
    }

    // static
    #[inline(always)]
    pub unsafe fn ProcessIntermediatePointers_Lambda(
        raw_value: usize,
        callback: ConservativeStackVisitorBase_ConservativeStackVisitor_VisitPointer_Lambda_145,
    ) {
        // If pointer compression is enabled, we may have random compressed pointers
        // on the stack that may be used for subsequent operations.
        // Extract, decompress and trace both halfwords.
        let decompressed_low = Self::DecompressTagged(raw_value as u32);
        ConservativeStackVisitorBase_ConservativeStackVisitor_VisitPointer_Lambda_145::call(
            &raw const callback,
            decompressed_low,
        );
        let decompressed_high = Self::DecompressTagged(raw_value.wrapping_shr((size_of::<u32>() * 8) as u32) as u32);
        ConservativeStackVisitorBase_ConservativeStackVisitor_VisitPointer_Lambda_145::call(
            &raw const callback,
            decompressed_high,
        );
    }
}

#[inline(always)]
pub unsafe fn GetPtrComprCageBaseFromOnHeapAddress(address: usize) -> PtrComprCageBase {
    PtrComprCageBase::new(V8HeapCompressionSchemeImpl::<MainCage>::GetPtrComprCageBaseAddress(address))
}

#[inline(always)]
pub unsafe fn GetPtrComprCageBase() -> PtrComprCageBase {
    PtrComprCageBase::new(V8HeapCompressionSchemeImpl::<MainCage>::internal_base_690a9())
}

#[inline(always)]
pub unsafe fn GetPtrComprCageBase_Tagged_HeapObject(object: Tagged_HeapObject) -> PtrComprCageBase {
    GetPtrComprCageBaseFromOnHeapAddress(object.base.ptr())
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Halves {
    low: u32,
    high: u32,
}

pub static MainCage_base_: rt::Global<usize> = rt::Global::new(kNullAddress);

impl MainCage {
    // static
    pub unsafe fn base_non_inlined() -> usize { *MainCage_base_.p() }

    // static
    pub unsafe fn set_base_non_inlined(base: usize) { *MainCage_base_.p() = base; }
}

pub static TrustedCage_base_: rt::Global<usize> = rt::Global::new(kNullAddress);

impl TrustedCage {
    // static
    pub unsafe fn base_non_inlined() -> usize { *TrustedCage_base_.p() }

    // static
    pub unsafe fn set_base_non_inlined(base: usize) { *TrustedCage_base_.p() = base; }
}

pub static ExternalCodeCompressionScheme_base_: rt::Global<usize> = rt::Global::new(kNullAddress);

impl ExternalCodeCompressionScheme {
    // static
    pub unsafe fn base_non_inlined() -> usize { *ExternalCodeCompressionScheme_base_.p() }

    // static
    pub unsafe fn set_base_non_inlined(base: usize) { *ExternalCodeCompressionScheme_base_.p() = base; }
}

// This is just a collection of common compression scheme related functions.
// Each pointer compression cage then has its own compression scheme, which
// mainly differes in the cage base address they use.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8HeapCompressionSchemeImpl<Cage> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Cage>,
}

// The main pointer compression cage, used for most objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MainCage {
    pub _empty: u8,
}

// Compression scheme used for compressed pointers between trusted objects in
// the trusted heap space, outside of the sandbox.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedCage {
    pub _empty: u8,
}

// Compression scheme used for fields containing InstructionStream objects
// (namely for the Code::code field).
// Unlike the V8HeapCompressionScheme this one allows the cage to cross 4GB
// boundary at a price of making decompression slightly more complex.
// The former outweighs the latter because it gives us more flexibility in
// allocating the code range closer to .text section in the process address
// space. At the same time decompression of the external code field happens
// relatively rarely during GC.
// The base can be any value such that [base, base + 4GB) contains the whole
// code range.
//
// This scheme works as follows:
//    --|----------{---------|------}--------------|--
//     4GB         |        4GB     |             4GB
//                 +-- code range --+
//                 |
//             cage base
//
// * Cage base value is OS page aligned for simplicity (although it's not
//   strictly necessary).
// * Code range size is smaller than or equal to 4GB.
// * Compression is just a truncation to 32-bits value.
// * Decompression of a pointer:
//   - if "compressed" cage base is <= than compressed value then one just
//     needs to OR the upper 32-bits of the case base to get the decompressed
//     value.
//   - if compressed value is smaller than "compressed" cage base then ORing
//     the upper 32-bits of the cage base is not enough because the resulting
//     value will be off by 4GB, which has to be added to the result.
//   - note that decompression doesn't modify the lower 32-bits of the value.
// * Decompression of Smi values is made a no-op for simplicity given that
//   on the hot paths of decompressing the Code pointers it's already known
//   that the value is not a Smi.
//
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalCodeCompressionScheme {
    pub _empty: u8,
}

#[inline]
pub unsafe fn ReadMaybeUnalignedValue<V: Copy>(p: usize) -> V {
    let v8_pointer_compression_unaligned = size_of::<V>() > kTaggedSize as usize;
    // Bug(v8:8875) Double fields may be unaligned.
    let unaligned_double_field = false;
    if unaligned_double_field || v8_pointer_compression_unaligned {
        base_ReadUnalignedValue_usize_28_77a81::<V>(p)
    } else {
        *Memory::<V>(p)
    }
}

#[inline]
pub unsafe fn WriteMaybeUnalignedValue<V: Copy>(p: usize, value: V) {
    let v8_pointer_compression_unaligned = size_of::<V>() > kTaggedSize as usize;
    // Bug(v8:8875) Double fields may be unaligned.
    let unaligned_double_field = false;
    if unaligned_double_field || v8_pointer_compression_unaligned {
        base_WriteUnalignedValue_usize_T_53_e5471::<V>(p, value);
    } else {
        *Memory::<V>(p) = value;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtrComprCageAccessScope {
    pub _empty: u8,
}

impl PtrComprCageAccessScope {
    #[inline(always)]
    pub unsafe fn new(isolate: *mut Isolate) -> Self { Self { _empty: 0 } }
}
