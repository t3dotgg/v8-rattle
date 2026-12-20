// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/ptr-compr-inl.h, src/common/ptr-compr.cc, src/common/ptr-compr.h

use crate::include::v8_internal::{GB, NULL_ADDRESS};
use crate::lib::memory::assume_aligned;
use crate::src::base::logging::check_eq_3;
use crate::src::base::memory::{memory, read_unaligned_value, write_unaligned_value};
use crate::src::common::globals::{PtrComprCageBase, TAGGED_SIZE};
use crate::src::copies::base::macros::{round_down_4096, round_down_4294967296};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::heap::conservative_stack_visitor::{
    Call, ConservativeStackVisitorBaseVisitPointerClosureConservativeStackVisitor_2,
};
use crate::src::objects::tagged::TaggedHeapObject;

/// This is just a collection of common compression scheme related functions.
/// Each pointer compression cage then has its own compression scheme, which
/// mainly differes in the cage base address they use.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8HeapCompressionSchemeImpl<Cage> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Cage>,
}

/// The main pointer compression cage, used for most objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MainCage {
    pub _empty: u8,
}

/// Compression scheme used for compressed pointers between trusted objects in
/// the trusted heap space, outside of the sandbox.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedCage {
    pub _empty: u8,
}

/// Compression scheme used for fields containing InstructionStream objects
/// (namely for the Code::code field).
/// Unlike the V8HeapCompressionScheme this one allows the cage to cross 4GB
/// boundary at a price of making decompression slightly more complex.
/// The former outweighs the latter because it gives us more flexibility in
/// allocating the code range closer to .text section in the process address
/// space. At the same time decompression of the external code field happens
/// relatively rarely during GC.
/// The base can be any value such that [base, base + 4GB) contains the whole
/// code range.
///
/// This scheme works as follows:
///    --|----------{---------|------}--------------|--
///     4GB         |        4GB     |             4GB
///                 +-- code range --+
///                 |
///             cage base
///
/// * Cage base value is OS page aligned for simplicity (although it's not
///   strictly necessary).
/// * Code range size is smaller than or equal to 4GB.
/// * Compression is just a truncation to 32-bits value.
/// * Decompression of a pointer:
///   - if "compressed" cage base is <= than compressed value then one just
///     needs to OR the upper 32-bits of the case base to get the decompressed
///     value.
///   - if compressed value is smaller than "compressed" cage base then ORing
///     the upper 32-bits of the cage base is not enough because the resulting
///     value will be off by 4GB, which has to be added to the result.
///   - note that decompression doesn't modify the lower 32-bits of the value.
/// * Decompression of Smi values is made a no-op for simplicity given that
///   on the hot paths of decompressing the Code pointers it's already known
///   that the value is not a Smi.
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalCodeCompressionScheme {
    pub _empty: u8,
}

// Accessors for fields that may be unaligned due to pointer compression.

#[inline]
pub unsafe fn read_maybe_unaligned_value<V: Copy>(p: usize) -> V {
    // Pointer compression causes types larger than TAGGED_SIZE to be unaligned.

    let v8_pointer_compression_unaligned = size_of::<V>() > TAGGED_SIZE as usize;
    // Bug(v8:8875) Double fields may be unaligned.
    let unaligned_double_field = false;
    if unaligned_double_field || v8_pointer_compression_unaligned {
        read_unaligned_value::<V>(p)
    } else {
        *memory::<V>(p)
    }
}

#[inline]
pub unsafe fn write_maybe_unaligned_value<V: Copy>(p: usize, value: V) {
    // Pointer compression causes types larger than TAGGED_SIZE to be unaligned.

    let v8_pointer_compression_unaligned = size_of::<V>() > TAGGED_SIZE as usize;
    // Bug(v8:8875) Double fields may be unaligned.
    let unaligned_double_field = false;
    if unaligned_double_field || v8_pointer_compression_unaligned {
        write_unaligned_value::<V>(p, value);
    } else {
        *memory::<V>(p) = value;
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

pub trait New<T>: Sized {
    unsafe fn new(isolate: *const T) -> PtrComprCageBase;
}

impl PtrComprCageBase {
    // Include the non-inl header before the rest of the headers.

    /// NOLINTNEXTLINE
    /// Always return the global/thread local cage base for isolate
    #[inline]
    pub unsafe fn from_isolate(isolate: *const Isolate) -> Self {
        Self { address: V8HeapCompressionSchemeImpl::<MainCage>::base() }
    }
}

impl New<Isolate> for PtrComprCageBase {
    #[inline(always)]
    unsafe fn new(isolate: *const Isolate) -> Self { PtrComprCageBase::from_isolate(isolate) }
}

impl PtrComprCageBase {
    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn from_local_isolate(isolate: *const LocalIsolate) -> Self {
        Self { address: V8HeapCompressionSchemeImpl::<MainCage>::base() }
    }
}

impl New<LocalIsolate> for PtrComprCageBase {
    #[inline(always)]
    unsafe fn new(isolate: *const LocalIsolate) -> Self { PtrComprCageBase::from_local_isolate(isolate) }
}

impl<Cage: Copy> V8HeapCompressionSchemeImpl<Cage> {
    #[inline(always)]
    pub unsafe fn get_ptr_compr_cage_base_address(on_heap_addr: usize) -> usize { round_down_4294967296(on_heap_addr) }

    /// Process-wide cage base value used for decompression.
    #[inline(always)]
    pub unsafe fn init_base(base: usize)
    where
        Cage: Base,
    {
        check_eq_3!(base, Self::get_ptr_compr_cage_base_address(base), c"base == GetPtrComprCageBaseAddress(base)");
        *<Cage as Base>::value().p() = base;
    }

    #[inline(always)]
    pub unsafe fn base() -> usize
    where
        Cage: Base,
    {
        let base = *<Cage as Base>::value().p();
        // V8_ASSUME_ALIGNED is often not preserved across ptr-to-int casts (i.e. when
        // casting to an Address). To increase our chances we additionally encode the
        // same information in this V8_ASSUME.
        assume_aligned(base as *mut rt::c_void) as usize
    }

    /// Compresses full-pointer representation of a tagged value to on-heap
    /// representation.
    /// Must only be used for compressing object pointers since this function
    /// assumes that we deal with a valid address inside the pointer compression
    /// cage.
    #[inline(always)]
    pub unsafe fn compress_object(tagged: usize) -> u32 {
        // Ensure that we do not accidentally compress value from a different cage.
        // Cleared weak reference must be either pure (with empty upper part) or
        // belong to the same cage.
        tagged as u32
    }

    /// Compress a potentially invalid pointer.
    #[inline(always)]
    pub unsafe fn compress_any(tagged: usize) -> u32 { tagged as u32 }

    /// Given a 64bit raw value, found on the stack, calls the callback function
    /// with all possible pointers that may be "contained" in compressed form in
    /// this value, either as complete compressed pointers or as intermediate
    /// (half-computed) results.
    #[inline(always)]
    pub unsafe fn process_intermediate_pointers<ProcessPointerCallback: Copy>(
        raw_value: usize,
        callback: ProcessPointerCallback,
    ) where
        Self: DecompressTagged,
        ProcessPointerCallback: Call,
    {
        // If pointer compression is enabled, we may have random compressed pointers
        // on the stack that may be used for subsequent operations.
        // Extract, decompress and trace both halfwords.
        let decompressed_low = <Self as DecompressTagged>::decompress_tagged(raw_value as u32);
        <ProcessPointerCallback as Call>::call(&raw const callback, decompressed_low);
        let decompressed_high =
            <Self as DecompressTagged>::decompress_tagged(raw_value.wrapping_shr((size_of::<u32>() * 8) as u32) as u32);
        <ProcessPointerCallback as Call>::call(&raw const callback, decompressed_high);
    }
}

pub trait CompressObject: Sized {
    unsafe fn compress_object(tagged: usize) -> u32;
}

impl<Cage: Copy> CompressObject for V8HeapCompressionSchemeImpl<Cage> {
    #[inline(always)]
    unsafe fn compress_object(tagged: usize) -> u32 { V8HeapCompressionSchemeImpl::<Cage>::compress_object(tagged) }
}

impl V8HeapCompressionSchemeImpl<MainCage> {
    /// Decompresses smi value.
    #[inline(always)]
    pub unsafe fn decompress_tagged_signed(raw_value: u32) -> usize {
        // For runtime code the upper 32-bits of the Smi value do not matter.
        raw_value as usize
    }

    // static
    // PERF: C++ promises with V8_ASSUME that the low half of the result is `raw_value`, and most users want only that: they compare maps, or look at a tag. Rattle learns nothing from
    // a promise, so here the pointer is made of two halves, which also is cheaper for the inliner than `|`. tools/layout/polish.rs makes one load of the whole base again.
    #[inline(always)]
    pub unsafe fn decompress_tagged(raw_value: u32) -> usize {
        let base = rt::Pointer::address(MAIN_CAGE_BASE.p()) as *const u32;
        core::mem::transmute::<Halves, usize>(Halves { low: raw_value, high: *base.add(1) })
    }
}

pub trait DecompressTagged: Sized {
    unsafe fn decompress_tagged(raw_value: u32) -> usize;
}

impl V8HeapCompressionSchemeImpl<TrustedCage> {
    #[inline(always)]
    pub unsafe fn decompress_tagged(raw_value: u32) -> usize {
        let base = rt::Pointer::address(TRUSTED_CAGE_BASE.p()) as *const u32;
        core::mem::transmute::<Halves, usize>(Halves { low: raw_value, high: *base.add(1) })
    }
}

impl DecompressTagged for V8HeapCompressionSchemeImpl<MainCage> {
    #[inline(always)]
    unsafe fn decompress_tagged(raw_value: u32) -> usize {
        V8HeapCompressionSchemeImpl::<MainCage>::decompress_tagged(raw_value)
    }
}

impl DecompressTagged for V8HeapCompressionSchemeImpl<TrustedCage> {
    #[inline(always)]
    unsafe fn decompress_tagged(raw_value: u32) -> usize {
        V8HeapCompressionSchemeImpl::<TrustedCage>::decompress_tagged(raw_value)
    }
}

impl ExternalCodeCompressionScheme {
    #[inline(always)]
    pub unsafe fn prepare_cage_base_address(on_heap_addr: usize) -> usize { round_down_4096(on_heap_addr) }

    /// Process-wide cage base value used for decompression.
    #[inline(always)]
    pub unsafe fn init_base(base: usize) {
        check_eq_3!(base, Self::prepare_cage_base_address(base), c"base == PrepareCageBaseAddress(base)");
        *EXTERNAL_CODE_COMPRESSION_SCHEME_BASE.p() = base;
    }

    #[inline(always)]
    pub unsafe fn base() -> usize {
        let base = *EXTERNAL_CODE_COMPRESSION_SCHEME_BASE.p();
        // V8_ASSUME_ALIGNED is often not preserved across ptr-to-int casts (i.e. when
        // casting to an Address). To increase our chances we additionally encode the
        // same information in this V8_ASSUME.
        assume_aligned(base as *mut rt::c_void) as usize
    }

    /// Compresses full-pointer representation of a tagged value to on-heap
    /// representation.
    /// Must only be used for compressing object pointers (incl. SMI) since this
    /// function assumes pointers to be inside the pointer compression cage.
    #[inline(always)]
    pub unsafe fn compress_object(tagged: usize) -> u32 {
        // Sanity check - the tagged value should belong to this cage.

        tagged as u32
    }
}

impl CompressObject for ExternalCodeCompressionScheme {
    #[inline(always)]
    unsafe fn compress_object(tagged: usize) -> u32 { ExternalCodeCompressionScheme::compress_object(tagged) }
}

impl ExternalCodeCompressionScheme {
    /// Compress anything that does not follow the above requirements (e.g. a maybe
    /// object, or a marker bit pattern).
    #[inline(always)]
    pub unsafe fn compress_any(tagged: usize) -> u32 { tagged as u32 }

    /// Decompresses any tagged value, preserving both weak- and smi- tags.
    #[inline(always)]
    pub unsafe fn decompress_tagged(raw_value: u32) -> usize {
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
}

impl DecompressTagged for ExternalCodeCompressionScheme {
    #[inline(always)]
    unsafe fn decompress_tagged(raw_value: u32) -> usize { ExternalCodeCompressionScheme::decompress_tagged(raw_value) }
}

impl ExternalCodeCompressionScheme {
    /// Given a 64bit raw value, found on the stack, calls the callback function
    /// with all possible pointers that may be "contained" in compressed form in
    /// this value, either as complete compressed pointers or as intermediate
    /// (half-computed) results.
    #[inline(always)]
    pub unsafe fn process_intermediate_pointers(
        raw_value: usize,
        callback: ConservativeStackVisitorBaseVisitPointerClosureConservativeStackVisitor_2,
    ) {
        // If pointer compression is enabled, we may have random compressed pointers
        // on the stack that may be used for subsequent operations.
        // Extract, decompress and trace both halfwords.
        let decompressed_low = Self::decompress_tagged(raw_value as u32);
        ConservativeStackVisitorBaseVisitPointerClosureConservativeStackVisitor_2::call(
            &raw const callback,
            decompressed_low,
        );
        let decompressed_high = Self::decompress_tagged(raw_value.wrapping_shr((size_of::<u32>() * 8) as u32) as u32);
        ConservativeStackVisitorBaseVisitPointerClosureConservativeStackVisitor_2::call(
            &raw const callback,
            decompressed_high,
        );
    }
}

//
// Misc functions.
//

#[inline(always)]
pub unsafe fn get_ptr_compr_cage_base_from_on_heap_address(address: usize) -> PtrComprCageBase {
    PtrComprCageBase::new(V8HeapCompressionSchemeImpl::<MainCage>::get_ptr_compr_cage_base_address(address))
}

/// Load the main pointer compression cage base.
#[inline(always)]
pub unsafe fn get_ptr_compr_cage_base() -> PtrComprCageBase {
    PtrComprCageBase::new(V8HeapCompressionSchemeImpl::<MainCage>::base())
}

/// Computes the pointer compression cage base from any read only or writable
/// heap object. The resulting value is intended to be used only as a hoisted
/// computation of cage base inside trivial accessors for optimizing value
/// decompression. When pointer compression is disabled this function always
/// returns nullptr.
#[inline(always)]
pub unsafe fn get_ptr_compr_cage_base_with_object(object: TaggedHeapObject) -> PtrComprCageBase {
    get_ptr_compr_cage_base_from_on_heap_address(object.base.ptr())
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Halves {
    low: u32,
    high: u32,
}

pub trait Base: Sized {
    unsafe fn value() -> &'static rt::Global<usize>;
}

pub static MAIN_CAGE_BASE: rt::Global<usize> = rt::Global::new(NULL_ADDRESS);

impl Base for MainCage {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Global<usize> { &MAIN_CAGE_BASE }
}

impl MainCage {
    /// These non-inlined accessors to base field are used in component builds
    /// where cross-component access to thread local variables is not allowed.
    pub unsafe fn base_non_inlined() -> usize { *MAIN_CAGE_BASE.p() }

    pub unsafe fn set_base_non_inlined(base: usize) { *MAIN_CAGE_BASE.p() = base; }
}

pub static TRUSTED_CAGE_BASE: rt::Global<usize> = rt::Global::new(NULL_ADDRESS);

impl Base for TrustedCage {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Global<usize> { &TRUSTED_CAGE_BASE }
}

impl TrustedCage {
    /// Just to unify code with other cages in the multi-cage mode.
    pub unsafe fn base_non_inlined() -> usize { *TRUSTED_CAGE_BASE.p() }

    pub unsafe fn set_base_non_inlined(base: usize) { *TRUSTED_CAGE_BASE.p() = base; }
}

pub static EXTERNAL_CODE_COMPRESSION_SCHEME_BASE: rt::Global<usize> = rt::Global::new(NULL_ADDRESS);

impl ExternalCodeCompressionScheme {
    /// These non-inlined accessors to base field are used in component builds
    /// where cross-component access to thread local variables is not allowed.
    pub unsafe fn base_non_inlined() -> usize { *EXTERNAL_CODE_COMPRESSION_SCHEME_BASE.p() }

    pub unsafe fn set_base_non_inlined(base: usize) { *EXTERNAL_CODE_COMPRESSION_SCHEME_BASE.p() = base; }
}
