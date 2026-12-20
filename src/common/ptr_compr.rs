// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/ptr-compr-inl.h, src/common/ptr-compr.cc, src/common/ptr-compr.h

use crate::include::v8_internal::{GB, kNullAddress};
use crate::lib::__atomic::atomic::atomic_u32;
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::base::memory::{
    Memory_atomic_u32_ptr, Memory_i16, Memory_i32, Memory_u16, Memory_u32, Memory_u8, Memory_u8_ptr, Memory_usize,
    ReadUnalignedValue_atomic_u32_ptr, ReadUnalignedValue_i16, ReadUnalignedValue_i32, ReadUnalignedValue_u16,
    ReadUnalignedValue_u32, ReadUnalignedValue_u8, ReadUnalignedValue_usize, WriteUnalignedValue_atomic_u32_ptr,
    WriteUnalignedValue_i32, WriteUnalignedValue_u16, WriteUnalignedValue_u32, WriteUnalignedValue_u8,
    WriteUnalignedValue_u8_ptr, WriteUnalignedValue_usize,
};
use crate::src::common::globals::{PtrComprCageBase, kTaggedSize};
use crate::src::copies::base::macros::{RoundDown_4096_usize, RoundDown_4294967296_usize};
use crate::src::copies::lib::__memory::assume_aligned::{assume_aligned_4096_void, assume_aligned_4294967296_void};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::heap::conservative_stack_visitor::{
    ConservativeStackVisitorBase_50d8_VisitPointer_Lambda,
    ConservativeStackVisitorBase_ConservativeStackVisitor_VisitPointer_Lambda_139,
    ConservativeStackVisitorBase_ConservativeStackVisitor_VisitPointer_Lambda_145,
    ConservativeStackVisitorBase_ConservativeStackVisitor_VisitPointer_Lambda_151,
    ConservativeStackVisitorBase_MinorMSConservativeStackVisitor_VisitPointer_Lambda,
};
use crate::src::objects::tagged::Tagged_HeapObject;

impl PtrComprCageBase {
    // Always return the global/thread local cage base for isolate
    #[inline]
    pub unsafe fn new_Isolate_ptr(isolate: *const Isolate) -> Self {
        Self { address_: V8HeapCompressionScheme::base() }
    }

    #[inline]
    pub unsafe fn new_LocalIsolate_ptr(isolate: *const LocalIsolate) -> Self {
        Self { address_: V8HeapCompressionScheme::base() }
    }
}

impl V8HeapCompressionScheme {
    // static
    #[inline(always)]
    pub unsafe fn GetPtrComprCageBaseAddress(on_heap_addr: usize) -> usize { RoundDown_4294967296_usize(on_heap_addr) }
}

impl TrustedSpaceCompressionScheme {
    #[inline(always)]
    pub unsafe fn GetPtrComprCageBaseAddress(on_heap_addr: usize) -> usize { RoundDown_4294967296_usize(on_heap_addr) }
}

impl V8HeapCompressionScheme {
    // static
    #[inline(always)]
    pub unsafe fn InitBase(base: usize) {
        let _cmp = CmpEQImpl_usize_usize(base, Self::GetPtrComprCageBaseAddress(base));
        rt::check!(_cmp, V8_Fatal, c"base == GetPtrComprCageBaseAddress(base)");
        *MainCage_base_.p() = base;
    }
}

impl TrustedSpaceCompressionScheme {
    #[inline(always)]
    pub unsafe fn InitBase(base: usize) {
        let _cmp = CmpEQImpl_usize_usize(base, Self::GetPtrComprCageBaseAddress(base));
        rt::check!(_cmp, V8_Fatal, c"base == GetPtrComprCageBaseAddress(base)");
        *TrustedCage_base_.p() = base;
    }
}

impl V8HeapCompressionScheme {
    // static
    #[inline(always)]
    pub unsafe fn base() -> usize {
        let base = *MainCage_base_.p();
        assume_aligned_4294967296_void(base as *mut rt::c_void) as usize
    }
}

impl TrustedSpaceCompressionScheme {
    #[inline(always)]
    pub unsafe fn base() -> usize {
        let base = *TrustedCage_base_.p();
        assume_aligned_4294967296_void(base as *mut rt::c_void) as usize
    }
}

impl V8HeapCompressionScheme {
    // static
    #[inline(always)]
    pub unsafe fn CompressObject(tagged: usize) -> u32 { tagged as u32 }
}

impl TrustedSpaceCompressionScheme {
    #[inline(always)]
    pub unsafe fn CompressObject(tagged: usize) -> u32 { tagged as u32 }
}

impl V8HeapCompressionScheme {
    // static
    #[inline(always)]
    pub unsafe fn CompressAny(tagged: usize) -> u32 { tagged as u32 }
}

impl TrustedSpaceCompressionScheme {
    #[inline(always)]
    pub unsafe fn CompressAny(tagged: usize) -> u32 { tagged as u32 }
}

impl V8HeapCompressionScheme {
    // static
    #[inline(always)]
    pub unsafe fn DecompressTaggedSigned(raw_value: u32) -> usize {
        // For runtime code the upper 32-bits of the Smi value do not matter.
        raw_value as usize
    }

    // static
    #[inline(always)]
    pub unsafe fn DecompressTagged(raw_value: u32) -> usize {
        let cage_base = Self::base();
        let result: usize = cage_base | raw_value as usize;
        result
    }
}

impl TrustedSpaceCompressionScheme {
    #[inline(always)]
    pub unsafe fn DecompressTagged(raw_value: u32) -> usize {
        let cage_base = Self::base();
        let result: usize = cage_base | raw_value as usize;
        result
    }
}

impl V8HeapCompressionScheme {
    #[inline(always)]
    pub unsafe fn internal_ProcessIntermediatePointers_Lambda_usize_Lambda_135_fd7d3(
        raw_value: usize,
        callback: ConservativeStackVisitorBase_ConservativeStackVisitor_VisitPointer_Lambda_139,
    ) {
        // If pointer compression is enabled, we may have random compressed pointers
        // on the stack that may be used for subsequent operations.
        // Extract, decompress and trace both halfwords.
        let decompressed_low = Self::DecompressTagged(raw_value as u32);
        ConservativeStackVisitorBase_ConservativeStackVisitor_VisitPointer_Lambda_139::call(
            &raw const callback,
            decompressed_low,
        );
        let decompressed_high = Self::DecompressTagged(raw_value.wrapping_shr((size_of::<u32>() * 8) as u32) as u32);
        ConservativeStackVisitorBase_ConservativeStackVisitor_VisitPointer_Lambda_139::call(
            &raw const callback,
            decompressed_high,
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ProcessIntermediatePointers_Lambda_usize_Lambda_135_dff77(
        raw_value: usize,
        callback: ConservativeStackVisitorBase_50d8_VisitPointer_Lambda,
    ) {
        // If pointer compression is enabled, we may have random compressed pointers
        // on the stack that may be used for subsequent operations.
        // Extract, decompress and trace both halfwords.
        let decompressed_low = Self::DecompressTagged(raw_value as u32);
        ConservativeStackVisitorBase_50d8_VisitPointer_Lambda::call(&raw const callback, decompressed_low);
        let decompressed_high = Self::DecompressTagged(raw_value.wrapping_shr((size_of::<u32>() * 8) as u32) as u32);
        ConservativeStackVisitorBase_50d8_VisitPointer_Lambda::call(&raw const callback, decompressed_high);
    }

    #[inline(always)]
    pub unsafe fn internal_ProcessIntermediatePointers_Lambda_usize_Lambda_135_0b8f1(
        raw_value: usize,
        callback: ConservativeStackVisitorBase_MinorMSConservativeStackVisitor_VisitPointer_Lambda,
    ) {
        // If pointer compression is enabled, we may have random compressed pointers
        // on the stack that may be used for subsequent operations.
        // Extract, decompress and trace both halfwords.
        let decompressed_low = Self::DecompressTagged(raw_value as u32);
        ConservativeStackVisitorBase_MinorMSConservativeStackVisitor_VisitPointer_Lambda::call(
            &raw const callback,
            decompressed_low,
        );
        let decompressed_high = Self::DecompressTagged(raw_value.wrapping_shr((size_of::<u32>() * 8) as u32) as u32);
        ConservativeStackVisitorBase_MinorMSConservativeStackVisitor_VisitPointer_Lambda::call(
            &raw const callback,
            decompressed_high,
        );
    }
}

impl TrustedSpaceCompressionScheme {
    #[inline(always)]
    pub unsafe fn ProcessIntermediatePointers_Lambda(
        raw_value: usize,
        callback: ConservativeStackVisitorBase_ConservativeStackVisitor_VisitPointer_Lambda_151,
    ) {
        // If pointer compression is enabled, we may have random compressed pointers
        // on the stack that may be used for subsequent operations.
        // Extract, decompress and trace both halfwords.
        let decompressed_low = Self::DecompressTagged(raw_value as u32);
        ConservativeStackVisitorBase_ConservativeStackVisitor_VisitPointer_Lambda_151::call(
            &raw const callback,
            decompressed_low,
        );
        let decompressed_high = Self::DecompressTagged(raw_value.wrapping_shr((size_of::<u32>() * 8) as u32) as u32);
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
        assume_aligned_4096_void(base as *mut rt::c_void) as usize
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
        let mut diff: usize = (raw_value as usize).wrapping_sub(cage_base as u32 as usize);
        // The cage base value was chosen such that it's less or equal than any
        // pointer in the cage, thus if we got a negative diff then it means that
        // the decompressed value is off by 4GB.
        if (diff as isize) < 0 {
            diff = diff.wrapping_add(4 * GB as usize);
        }
        let result: usize = cage_base.wrapping_add(diff);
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
    PtrComprCageBase::new(V8HeapCompressionScheme::GetPtrComprCageBaseAddress(address))
}

#[inline(always)]
pub unsafe fn GetPtrComprCageBase() -> PtrComprCageBase { PtrComprCageBase::new(V8HeapCompressionScheme::base()) }

#[inline(always)]
pub unsafe fn GetPtrComprCageBase_Tagged_HeapObject(object: Tagged_HeapObject) -> PtrComprCageBase {
    GetPtrComprCageBaseFromOnHeapAddress(object.base.ptr())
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
pub struct V8HeapCompressionScheme {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedSpaceCompressionScheme {
    pub _empty: u8,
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
pub unsafe fn ReadMaybeUnalignedValue_i32(p: usize) -> i32 {
    let v8_pointer_compression_unaligned: bool = size_of::<i32>() > kTaggedSize as usize;
    // Bug(v8:8875) Double fields may be unaligned.
    let unaligned_double_field: bool = false;
    if unaligned_double_field || v8_pointer_compression_unaligned { ReadUnalignedValue_i32(p) } else { *Memory_i32(p) }
}

#[inline]
pub unsafe fn ReadMaybeUnalignedValue_i16(p: usize) -> i16 {
    let v8_pointer_compression_unaligned: bool = size_of::<i16>() > kTaggedSize as usize;
    // Bug(v8:8875) Double fields may be unaligned.
    let unaligned_double_field: bool = false;
    if unaligned_double_field || v8_pointer_compression_unaligned { ReadUnalignedValue_i16(p) } else { *Memory_i16(p) }
}

#[inline]
pub unsafe fn ReadMaybeUnalignedValue_atomic_u32_ptr(p: usize) -> *mut atomic_u32 {
    let v8_pointer_compression_unaligned: bool = size_of::<*mut atomic_u32>() > kTaggedSize as usize;
    // Bug(v8:8875) Double fields may be unaligned.
    let unaligned_double_field: bool = false;
    if unaligned_double_field || v8_pointer_compression_unaligned {
        ReadUnalignedValue_atomic_u32_ptr(p)
    } else {
        *Memory_atomic_u32_ptr(p)
    }
}

#[inline]
pub unsafe fn ReadMaybeUnalignedValue_u8(p: usize) -> u8 {
    let v8_pointer_compression_unaligned: bool = size_of::<u8>() > kTaggedSize as usize;
    // Bug(v8:8875) Double fields may be unaligned.
    let unaligned_double_field: bool = false;
    if unaligned_double_field || v8_pointer_compression_unaligned { ReadUnalignedValue_u8(p) } else { *Memory_u8(p) }
}

#[inline]
pub unsafe fn ReadMaybeUnalignedValue_u32(p: usize) -> u32 {
    let v8_pointer_compression_unaligned: bool = size_of::<u32>() > kTaggedSize as usize;
    // Bug(v8:8875) Double fields may be unaligned.
    let unaligned_double_field: bool = false;
    if unaligned_double_field || v8_pointer_compression_unaligned { ReadUnalignedValue_u32(p) } else { *Memory_u32(p) }
}

#[inline]
pub unsafe fn ReadMaybeUnalignedValue_usize(p: usize) -> usize {
    let v8_pointer_compression_unaligned: bool = size_of::<usize>() > kTaggedSize as usize;
    // Bug(v8:8875) Double fields may be unaligned.
    let unaligned_double_field: bool = false;
    if unaligned_double_field || v8_pointer_compression_unaligned {
        ReadUnalignedValue_usize(p)
    } else {
        *Memory_usize(p)
    }
}

#[inline]
pub unsafe fn ReadMaybeUnalignedValue_u16(p: usize) -> u16 {
    let v8_pointer_compression_unaligned: bool = size_of::<u16>() > kTaggedSize as usize;
    // Bug(v8:8875) Double fields may be unaligned.
    let unaligned_double_field: bool = false;
    if unaligned_double_field || v8_pointer_compression_unaligned { ReadUnalignedValue_u16(p) } else { *Memory_u16(p) }
}

#[inline]
pub unsafe fn WriteMaybeUnalignedValue_i32(p: usize, value: i32) {
    let v8_pointer_compression_unaligned: bool = size_of::<i32>() > kTaggedSize as usize;
    // Bug(v8:8875) Double fields may be unaligned.
    let unaligned_double_field: bool = false;
    if unaligned_double_field || v8_pointer_compression_unaligned {
        WriteUnalignedValue_i32(p, value);
    } else {
        *Memory_i32(p) = value;
    }
}

#[inline]
pub unsafe fn WriteMaybeUnalignedValue_atomic_u32_ptr(p: usize, value: *mut atomic_u32) {
    let v8_pointer_compression_unaligned: bool = size_of::<*mut atomic_u32>() > kTaggedSize as usize;
    // Bug(v8:8875) Double fields may be unaligned.
    let unaligned_double_field: bool = false;
    if unaligned_double_field || v8_pointer_compression_unaligned {
        WriteUnalignedValue_atomic_u32_ptr(p, value);
    } else {
        *Memory_atomic_u32_ptr(p) = value;
    }
}

#[inline]
pub unsafe fn WriteMaybeUnalignedValue_u8_ptr(p: usize, value: *mut u8) {
    let v8_pointer_compression_unaligned: bool = size_of::<*mut u8>() > kTaggedSize as usize;
    // Bug(v8:8875) Double fields may be unaligned.
    let unaligned_double_field: bool = false;
    if unaligned_double_field || v8_pointer_compression_unaligned {
        WriteUnalignedValue_u8_ptr(p, value);
    } else {
        *Memory_u8_ptr(p) = value;
    }
}

#[inline]
pub unsafe fn WriteMaybeUnalignedValue_u8(p: usize, value: u8) {
    let v8_pointer_compression_unaligned: bool = size_of::<u8>() > kTaggedSize as usize;
    // Bug(v8:8875) Double fields may be unaligned.
    let unaligned_double_field: bool = false;
    if unaligned_double_field || v8_pointer_compression_unaligned {
        WriteUnalignedValue_u8(p, value);
    } else {
        *Memory_u8(p) = value;
    }
}

#[inline]
pub unsafe fn WriteMaybeUnalignedValue_u32(p: usize, value: u32) {
    let v8_pointer_compression_unaligned: bool = size_of::<u32>() > kTaggedSize as usize;
    // Bug(v8:8875) Double fields may be unaligned.
    let unaligned_double_field: bool = false;
    if unaligned_double_field || v8_pointer_compression_unaligned {
        WriteUnalignedValue_u32(p, value);
    } else {
        *Memory_u32(p) = value;
    }
}

#[inline]
pub unsafe fn WriteMaybeUnalignedValue_usize(p: usize, value: usize) {
    let v8_pointer_compression_unaligned: bool = size_of::<usize>() > kTaggedSize as usize;
    // Bug(v8:8875) Double fields may be unaligned.
    let unaligned_double_field: bool = false;
    if unaligned_double_field || v8_pointer_compression_unaligned {
        WriteUnalignedValue_usize(p, value);
    } else {
        *Memory_usize(p) = value;
    }
}

#[inline]
pub unsafe fn WriteMaybeUnalignedValue_u16(p: usize, value: u16) {
    let v8_pointer_compression_unaligned: bool = size_of::<u16>() > kTaggedSize as usize;
    // Bug(v8:8875) Double fields may be unaligned.
    let unaligned_double_field: bool = false;
    if unaligned_double_field || v8_pointer_compression_unaligned {
        WriteUnalignedValue_u16(p, value);
    } else {
        *Memory_u16(p) = value;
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
