// Copyright 2019 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2024 the V8 project authors. All rights reserved.
//
// From src/base/strong-alias.h

use std::marker::PhantomData;
use crate::lib::functional::__hash_impl;
use crate::lib::ostream::ostream;
use crate::opaque::{
    AdaptArgumentsTag, AlignmentCheckTag, AllowAllocationTag, ByteSizeTag, CanThrowTag, ClearFreedMemoryModeTag,
    ClearRecordedSlotsTag, CodeObjectRequiredTag, CreateSourcePositionsTag, CustomDeleterTag, EmptyDeleterTag,
    EmptyNamesTag, EnforceBoundsCheckTag, GCEpochTag, HasGuardRegionsTag, HeapObjectSizeTag, HexAddressTag,
    ImmutableFlagTag, InSharedSpaceTag, InferNameTag, InitializedFlagTag, InvalidateExternalPointerSlotsTag,
    InvalidateRecordedSlotsTag, JSDispatchHandleAliasTag, KeepFlagTag, LazyDeoptOnThrowTag, PerformHeapLimitCheckTag,
    PerformIneffectiveMarkCompactCheckTag, ReportStatisticsModeTag, ResizableFlagTag, SharedFlagTag,
    UpdateTypeOnContradictionTag, ValidationFlagTag,
};
use crate::src::base::hashing::HashValueWithSharedFlag;
use crate::src::base::logging::EqWithLhs;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::OpShl;

// Slightly adapted for inclusion in V8.
// Copyright 2024 the V8 project authors. All rights reserved.

/// A type-safe alternative for a typedef or a 'using' directive.
///
/// ---
/// This is a port of Chromium's base::StrongAlias, keeping the API and naming.
/// https://source.chromium.org/chromium/chromium/src/+/main:base/types/strong_alias.h;drc=0e7afdb6498599a66ec246045a9accf26da66a2b
/// ---
///
/// C++ currently does not support type-safe typedefs, despite multiple proposals
/// (ex. http://www.open-std.org/jtc1/sc22/wg21/docs/papers/2013/n3515.pdf). The
/// next best thing is to try and emulate them in library code.
///
/// The motivation is to disallow several classes of errors:
///
/// using Orange = int;
/// using Apple = int;
/// Apple apple(2);
/// Orange orange = apple;  // Orange should not be able to become an Apple.
/// Orange x = orange + apple;  // Shouldn't add Oranges and Apples.
/// if (orange > apple);  // Shouldn't compare Apples to Oranges.
/// void foo(Orange);
/// void foo(Apple);  // Redefinition.
/// etc.
///
/// StrongAlias may instead be used as follows:
///
/// using Orange = StrongAlias<class OrangeTag, int>;
/// using Apple = StrongAlias<class AppleTag, int>;
/// using Banana = StrongAlias<class BananaTag, std::string>;
/// Apple apple(2);
/// Banana banana("Hello");
/// Orange orange = apple;  // Does not compile.
/// Orange other_orange = orange;  // Compiles, types match.
/// Orange x = orange + apple;  // Does not compile.
/// Orange y = Orange(orange.value() + apple.value());  // Compiles.
/// Orange z = Orange(banana->size() + *other_orange);  // Compiles.
/// if (orange > apple);  // Does not compile.
/// if (orange > other_orange);  // Compiles.
/// void foo(Orange);
/// void foo(Apple);  // Compiles into separate overload.
///
/// StrongAlias is a zero-cost abstraction, it's compiled away.
///
/// TagType is an empty tag class (also called "phantom type") that only serves
/// the type system to differentiate between different instantiations of the
/// template.
/// UnderlyingType may be almost any value type. Note that some methods of the
/// StrongAlias may be unavailable (ie. produce elaborate compilation errors when
/// used) if UnderlyingType doesn't support them.
///
/// StrongAlias only directly exposes comparison operators (for convenient use in
/// ordered containers). It's impossible, without reflection, to expose all
/// methods of the UnderlyingType in StrongAlias's interface. It's also
/// potentially unwanted (ex. you don't want to be able to add two StrongAliases
/// that represent socket handles). A getter and dereference operators are
/// provided in case you need to access the UnderlyingType.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongAlias<TagType, UnderlyingType> {
    pub value: UnderlyingType,
    pub _of: PhantomData<TagType>,
}

pub type ByteSize = StrongAlias<ByteSizeTag, usize>;

pub type KeepFlag = StrongAlias<KeepFlagTag, bool>;

pub type AdaptArguments = StrongAlias<AdaptArgumentsTag, bool>;

pub type AllowAllocation = StrongAlias<AllowAllocationTag, bool>;

pub type ClearFreedMemoryMode = StrongAlias<ClearFreedMemoryModeTag, bool>;

pub type ClearRecordedSlots = StrongAlias<ClearRecordedSlotsTag, bool>;

pub type CodeObjectRequired = StrongAlias<CodeObjectRequiredTag, bool>;

pub type CreateSourcePositions = StrongAlias<CreateSourcePositionsTag, bool>;

pub type CustomDeleter = StrongAlias<CustomDeleterTag, bool>;

pub type EmptyDeleter = StrongAlias<EmptyDeleterTag, bool>;

pub type GCEpoch = StrongAlias<GCEpochTag, u32>;

pub type HasGuardRegions = StrongAlias<HasGuardRegionsTag, bool>;

pub type SafeHeapObjectSize = StrongAlias<HeapObjectSizeTag, u32>;

pub type HexAddress = StrongAlias<HexAddressTag, usize>;

pub type ImmutableFlag = StrongAlias<ImmutableFlagTag, bool>;

pub type InSharedSpace = StrongAlias<InSharedSpaceTag, bool>;

pub type InferName = StrongAlias<InferNameTag, bool>;

pub type InitializedFlag = StrongAlias<InitializedFlagTag, bool>;

pub type InvalidateExternalPointerSlots = StrongAlias<InvalidateExternalPointerSlotsTag, bool>;

pub type InvalidateRecordedSlots = StrongAlias<InvalidateRecordedSlotsTag, bool>;

pub type JSDispatchHandle = StrongAlias<JSDispatchHandleAliasTag, u32>;

pub type PerformHeapLimitCheck = StrongAlias<PerformHeapLimitCheckTag, bool>;

pub type PerformIneffectiveMarkCompactCheck = StrongAlias<PerformIneffectiveMarkCompactCheckTag, bool>;

pub type ResizableFlag = StrongAlias<ResizableFlagTag, bool>;

pub type SharedFlag = StrongAlias<SharedFlagTag, bool>;

pub type AlignmentCheck = StrongAlias<AlignmentCheckTag, bool>;

pub type CanThrow = StrongAlias<CanThrowTag, bool>;

pub type EnforceBoundsCheck = StrongAlias<EnforceBoundsCheckTag, bool>;

pub type LazyDeoptOnThrow = StrongAlias<LazyDeoptOnThrowTag, bool>;

pub type UpdateTypeOnContradiction = StrongAlias<UpdateTypeOnContradictionTag, bool>;

pub type ReportStatisticsMode = StrongAlias<ReportStatisticsModeTag, bool>;

pub type EmptyNames = StrongAlias<EmptyNamesTag, bool>;

pub type Validation = StrongAlias<ValidationFlagTag, bool>;

impl<TagType: Copy, UnderlyingType: Copy> StrongAlias<TagType, UnderlyingType> {
    #[inline]
    pub unsafe fn from_copy(v: UnderlyingType) -> Self { Self { value: v, _of: PhantomData } }

    #[inline]
    pub unsafe fn new(v: UnderlyingType) -> Self { Self { value: v, _of: PhantomData } }

    #[inline]
    pub unsafe fn value_mut(this: *mut Self) -> *mut UnderlyingType { &raw mut (*this).value }

    #[inline]
    pub unsafe fn value(this: *const Self) -> *const UnderlyingType { &raw const (*this).value }

    #[inline]
    pub unsafe fn value_move(this: *mut Self) -> *mut UnderlyingType { &raw mut (*this).value }
}

impl JSDispatchHandle {
    #[inline]
    pub unsafe fn deref_mut(this: *mut Self) -> *mut u32 { &raw mut (*this).value }
}

impl HexAddress {
    #[inline]
    pub unsafe fn deref(this: *const Self) -> *const usize { &raw const (*this).value }
}

impl<TagType: Copy> StrongAlias<TagType, bool> {
    #[inline]
    pub unsafe fn to_ref(this: *const Self) -> *const bool { &raw const (*this).value }
}

#[inline]
pub unsafe fn eq<TagType: Copy>(lhs: StrongAlias<TagType, bool>, rhs: StrongAlias<TagType, bool>) -> bool {
    lhs.value == rhs.value
}

#[inline]
pub unsafe fn eq_2<TagType: Copy>(lhs: StrongAlias<TagType, u32>, rhs: StrongAlias<TagType, u32>) -> bool {
    lhs.value == rhs.value
}

impl<TagType: Copy> EqWithLhs<TagType, bool> for StrongAlias<TagType, bool> {
    #[inline(always)]
    unsafe fn eq(lhs: Self, rhs: Self) -> bool { eq::<TagType>(lhs, rhs) }
}

impl<TagType: Copy> EqWithLhs<TagType, u32> for StrongAlias<TagType, u32> {
    #[inline(always)]
    unsafe fn eq(lhs: Self, rhs: Self) -> bool { eq_2::<TagType>(lhs, rhs) }
}

/// Stream operator for convenience, streams the UnderlyingType.
pub unsafe fn print_gc_epoch(stream: *mut ostream, alias: *const GCEpoch) -> *mut ostream {
    ostream::shl_u32(stream, *GCEpoch::value(alias))
}

pub unsafe fn print_safe_heap_object_size(stream: *mut ostream, alias: *const SafeHeapObjectSize) -> *mut ostream {
    ostream::shl_u32(stream, *SafeHeapObjectSize::value(alias))
}

rt::forward!(*mut ostream as OpShl<GCEpoch, GCEpochTag, u32>: op_shl(stream: Self, alias: *const GCEpoch) -> Self = print_gc_epoch);
rt::forward!(*mut ostream as OpShl<SafeHeapObjectSize, HeapObjectSizeTag, u32>: op_shl(stream: Self, alias: *const SafeHeapObjectSize) -> Self = print_safe_heap_object_size);

#[inline(always)]
pub unsafe fn hash_value<TagType: Copy>(v: *const StrongAlias<TagType, bool>) -> usize {
    __hash_impl::<bool> { _empty: 0, _of: PhantomData }.call(*StrongAlias::value(v))
}

impl<TagType: Copy> HashValueWithSharedFlag<TagType, bool> for *const StrongAlias<TagType, bool> {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value::<TagType>(v) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashStrongAlias {
    pub _empty: u8,
}

impl HashStrongAlias {
    #[inline]
    pub unsafe fn call(self, id: *const JSDispatchHandle) -> usize {
        __hash_impl::<u32> { _empty: 0, _of: PhantomData }.call(*JSDispatchHandle::value(id))
    }
}
