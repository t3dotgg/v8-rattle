// Copyright 2019 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2024 the V8 project authors. All rights reserved.
//
// From src/base/strong-alias.h

use crate::lib::__ostream::basic_ostream::ostream;
use crate::src::copies::lib::__functional::hash::{__hash_impl_bool, __hash_impl_u32, hash_bool, hash_u32};

// A type-safe alternative for a typedef or a 'using' directive.
//
// ---
// This is a port of Chromium's base::StrongAlias, keeping the API and naming.
// https://source.chromium.org/chromium/chromium/src/+/main:base/types/strong_alias.h;drc=0e7afdb6498599a66ec246045a9accf26da66a2b
// ---
//
// C++ currently does not support type-safe typedefs, despite multiple proposals
// (ex. http://www.open-std.org/jtc1/sc22/wg21/docs/papers/2013/n3515.pdf). The
// next best thing is to try and emulate them in library code.
//
// The motivation is to disallow several classes of errors:
//
// using Orange = int;
// using Apple = int;
// Apple apple(2);
// Orange orange = apple;  // Orange should not be able to become an Apple.
// Orange x = orange + apple;  // Shouldn't add Oranges and Apples.
// if (orange > apple);  // Shouldn't compare Apples to Oranges.
// void foo(Orange);
// void foo(Apple);  // Redefinition.
// etc.
//
// StrongAlias may instead be used as follows:
//
// using Orange = StrongAlias<class OrangeTag, int>;
// using Apple = StrongAlias<class AppleTag, int>;
// using Banana = StrongAlias<class BananaTag, std::string>;
// Apple apple(2);
// Banana banana("Hello");
// Orange orange = apple;  // Does not compile.
// Orange other_orange = orange;  // Compiles, types match.
// Orange x = orange + apple;  // Does not compile.
// Orange y = Orange(orange.value() + apple.value());  // Compiles.
// Orange z = Orange(banana->size() + *other_orange);  // Compiles.
// if (orange > apple);  // Does not compile.
// if (orange > other_orange);  // Compiles.
// void foo(Orange);
// void foo(Apple);  // Compiles into separate overload.
//
// StrongAlias is a zero-cost abstraction, it's compiled away.
//
// TagType is an empty tag class (also called "phantom type") that only serves
// the type system to differentiate between different instantiations of the
// template.
// UnderlyingType may be almost any value type. Note that some methods of the
// StrongAlias may be unavailable (ie. produce elaborate compilation errors when
// used) if UnderlyingType doesn't support them.
//
// StrongAlias only directly exposes comparison operators (for convenient use in
// ordered containers). It's impossible, without reflection, to expose all
// methods of the UnderlyingType in StrongAlias's interface. It's also
// potentially unwanted (ex. you don't want to be able to add two StrongAliases
// that represent socket handles). A getter and dereference operators are
// provided in case you need to access the UnderlyingType.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ByteSize {
    pub value_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptArguments {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowAllocation {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearFreedMemoryMode {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearRecordedSlots {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeObjectRequired {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateSourcePositions {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomDeleter {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyDeleter {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCEpoch {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasGuardRegions {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafeHeapObjectSize {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HexAddress {
    pub value_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImmutableFlag {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InSharedSpace {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InferName {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializedFlag {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InvalidateExternalPointerSlots {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InvalidateRecordedSlots {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongAlias_IsNewGenerationTag_bool {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDispatchHandle {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerformHeapLimitCheck {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerformIneffectiveMarkCompactCheck {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResizableFlag {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFlag {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongAlias_VerifyNoSlotsRecordedTag_bool {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongAlias_MarkAsIndirectJumpTargetTag_bool {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignmentCheck {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanThrow {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnforceBoundsCheck {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyDeoptOnThrow {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UpdateTypeOnContradiction {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReportStatisticsMode {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyNames {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongAlias_UpdateResultTag_bool {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Validation {
    pub value_: bool,
}

impl ByteSize {
    #[inline]
    pub unsafe fn base_new_usize_ref_d477c(v: usize) -> Self { Self { value_: v } }
}

impl EmptyDeleter {
    #[inline]
    pub unsafe fn base_new_bool_ref_a9c95(v: bool) -> Self { Self { value_: v } }
}

impl SafeHeapObjectSize {
    #[inline]
    pub unsafe fn base_new_u32_ref_40648(v: u32) -> Self { Self { value_: v } }
}

impl JSDispatchHandle {
    #[inline]
    pub unsafe fn base_new_u32_ref_5cfb8(v: u32) -> Self { Self { value_: v } }
}

impl SharedFlag {
    #[inline]
    pub unsafe fn base_new_bool_ref_a8397(v: bool) -> Self { Self { value_: v } }
}

impl ByteSize {
    #[inline]
    pub unsafe fn base_new_usize_ref_2da77(v: usize) -> Self { Self { value_: v } }
}

impl AllowAllocation {
    #[inline]
    pub unsafe fn new(v: bool) -> Self { Self { value_: v } }
}

impl ClearFreedMemoryMode {
    #[inline]
    pub unsafe fn new(v: bool) -> Self { Self { value_: v } }
}

impl ClearRecordedSlots {
    #[inline]
    pub unsafe fn new(v: bool) -> Self { Self { value_: v } }
}

impl CodeObjectRequired {
    #[inline]
    pub unsafe fn new(v: bool) -> Self { Self { value_: v } }
}

impl CreateSourcePositions {
    #[inline]
    pub unsafe fn new(v: bool) -> Self { Self { value_: v } }
}

impl CustomDeleter {
    #[inline]
    pub unsafe fn new(v: bool) -> Self { Self { value_: v } }
}

impl EmptyDeleter {
    #[inline]
    pub unsafe fn base_new_bool_ref_f61c6(v: bool) -> Self { Self { value_: v } }
}

impl GCEpoch {
    #[inline]
    pub unsafe fn new(v: u32) -> Self { Self { value_: v } }
}

impl HasGuardRegions {
    #[inline]
    pub unsafe fn new(v: bool) -> Self { Self { value_: v } }
}

impl SafeHeapObjectSize {
    #[inline]
    pub unsafe fn base_new_u32_ref_d5f9d(v: u32) -> Self { Self { value_: v } }
}

impl HexAddress {
    #[inline]
    pub unsafe fn new(v: usize) -> Self { Self { value_: v } }
}

impl ImmutableFlag {
    #[inline]
    pub unsafe fn new(v: bool) -> Self { Self { value_: v } }
}

impl InSharedSpace {
    #[inline]
    pub unsafe fn new(v: bool) -> Self { Self { value_: v } }
}

impl InferName {
    #[inline]
    pub unsafe fn new(v: bool) -> Self { Self { value_: v } }
}

impl InitializedFlag {
    #[inline]
    pub unsafe fn new(v: bool) -> Self { Self { value_: v } }
}

impl InvalidateExternalPointerSlots {
    #[inline]
    pub unsafe fn new(v: bool) -> Self { Self { value_: v } }
}

impl InvalidateRecordedSlots {
    #[inline]
    pub unsafe fn new(v: bool) -> Self { Self { value_: v } }
}

impl JSDispatchHandle {
    #[inline]
    pub unsafe fn base_new_u32_ref_ab1dd(v: u32) -> Self { Self { value_: v } }
}

impl PerformHeapLimitCheck {
    #[inline]
    pub unsafe fn new(v: bool) -> Self { Self { value_: v } }
}

impl PerformIneffectiveMarkCompactCheck {
    #[inline]
    pub unsafe fn new(v: bool) -> Self { Self { value_: v } }
}

impl ResizableFlag {
    #[inline]
    pub unsafe fn new(v: bool) -> Self { Self { value_: v } }
}

impl SharedFlag {
    #[inline]
    pub unsafe fn base_new_bool_ref_758fd(v: bool) -> Self { Self { value_: v } }
}

impl StrongAlias_VerifyNoSlotsRecordedTag_bool {
    #[inline]
    pub unsafe fn new(v: bool) -> Self { Self { value_: v } }
}

impl StrongAlias_MarkAsIndirectJumpTargetTag_bool {
    #[inline]
    pub unsafe fn new(v: bool) -> Self { Self { value_: v } }
}

impl AlignmentCheck {
    #[inline]
    pub unsafe fn new(v: bool) -> Self { Self { value_: v } }
}

impl CanThrow {
    #[inline]
    pub unsafe fn new(v: bool) -> Self { Self { value_: v } }
}

impl LazyDeoptOnThrow {
    #[inline]
    pub unsafe fn new(v: bool) -> Self { Self { value_: v } }
}

impl UpdateTypeOnContradiction {
    #[inline]
    pub unsafe fn new(v: bool) -> Self { Self { value_: v } }
}

impl ReportStatisticsMode {
    #[inline]
    pub unsafe fn new(v: bool) -> Self { Self { value_: v } }
}

impl JSDispatchHandle {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut u32 { &raw mut (*this).value_ }
}

impl HexAddress {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const usize { &raw const (*this).value_ }
}

impl ByteSize {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut usize { &raw mut (*this).value_ }
}

impl GCEpoch {
    #[inline]
    pub unsafe fn base_value_a7c6e(this: *mut Self) -> *mut u32 { &raw mut (*this).value_ }
}

impl SafeHeapObjectSize {
    #[inline]
    pub unsafe fn base_value_34c69(this: *mut Self) -> *mut u32 { &raw mut (*this).value_ }
}

impl ImmutableFlag {
    #[inline]
    pub unsafe fn base_value_2f397(this: *mut Self) -> *mut bool { &raw mut (*this).value_ }
}

impl JSDispatchHandle {
    #[inline]
    pub unsafe fn base_value_d5577(this: *mut Self) -> *mut u32 { &raw mut (*this).value_ }
}

impl ResizableFlag {
    #[inline]
    pub unsafe fn base_value_a4403(this: *mut Self) -> *mut bool { &raw mut (*this).value_ }
}

impl SharedFlag {
    #[inline]
    pub unsafe fn base_value_a8cdf(this: *mut Self) -> *mut bool { &raw mut (*this).value_ }
}

impl ByteSize {
    #[inline]
    pub unsafe fn value_const(this: *const Self) -> *const usize { &raw const (*this).value_ }
}

impl GCEpoch {
    #[inline]
    pub unsafe fn value_const(this: *const Self) -> *const u32 { &raw const (*this).value_ }
}

impl SafeHeapObjectSize {
    #[inline]
    pub unsafe fn value_const(this: *const Self) -> *const u32 { &raw const (*this).value_ }
}

impl JSDispatchHandle {
    #[inline]
    pub unsafe fn value_const(this: *const Self) -> *const u32 { &raw const (*this).value_ }
}

impl SharedFlag {
    #[inline]
    pub unsafe fn value_const(this: *const Self) -> *const bool { &raw const (*this).value_ }
}

impl LazyDeoptOnThrow {
    #[inline]
    pub unsafe fn value(this: *const Self) -> *const bool { &raw const (*this).value_ }
}

impl GCEpoch {
    #[inline]
    pub unsafe fn base_value_61c8b(this: *mut Self) -> *mut u32 { &raw mut (*this).value_ }
}

impl SafeHeapObjectSize {
    #[inline]
    pub unsafe fn base_value_a903e(this: *mut Self) -> *mut u32 { &raw mut (*this).value_ }
}

impl ImmutableFlag {
    #[inline]
    pub unsafe fn base_value_be7c9(this: *mut Self) -> *mut bool { &raw mut (*this).value_ }
}

impl JSDispatchHandle {
    #[inline]
    pub unsafe fn base_value_29f3f(this: *mut Self) -> *mut u32 { &raw mut (*this).value_ }
}

impl ResizableFlag {
    #[inline]
    pub unsafe fn base_value_85349(this: *mut Self) -> *mut bool { &raw mut (*this).value_ }
}

impl SharedFlag {
    #[inline]
    pub unsafe fn base_value_6fe38(this: *mut Self) -> *mut bool { &raw mut (*this).value_ }
}

impl AdaptArguments {
    #[inline]
    pub unsafe fn to_bool_ref(this: *const Self) -> *const bool { &raw const (*this).value_ }
}

impl AllowAllocation {
    #[inline]
    pub unsafe fn to_bool_ref(this: *const Self) -> *const bool { &raw const (*this).value_ }
}

impl ClearFreedMemoryMode {
    #[inline]
    pub unsafe fn to_bool_ref(this: *const Self) -> *const bool { &raw const (*this).value_ }
}

impl ClearRecordedSlots {
    #[inline]
    pub unsafe fn to_bool_ref(this: *const Self) -> *const bool { &raw const (*this).value_ }
}

impl CodeObjectRequired {
    #[inline]
    pub unsafe fn to_bool_ref(this: *const Self) -> *const bool { &raw const (*this).value_ }
}

impl CreateSourcePositions {
    #[inline]
    pub unsafe fn to_bool_ref(this: *const Self) -> *const bool { &raw const (*this).value_ }
}

impl CustomDeleter {
    #[inline]
    pub unsafe fn to_bool_ref(this: *const Self) -> *const bool { &raw const (*this).value_ }
}

impl EmptyDeleter {
    #[inline]
    pub unsafe fn to_bool_ref(this: *const Self) -> *const bool { &raw const (*this).value_ }
}

impl HasGuardRegions {
    #[inline]
    pub unsafe fn to_bool_ref(this: *const Self) -> *const bool { &raw const (*this).value_ }
}

impl ImmutableFlag {
    #[inline]
    pub unsafe fn to_bool_ref(this: *const Self) -> *const bool { &raw const (*this).value_ }
}

impl InSharedSpace {
    #[inline]
    pub unsafe fn to_bool_ref(this: *const Self) -> *const bool { &raw const (*this).value_ }
}

impl InferName {
    #[inline]
    pub unsafe fn to_bool_ref(this: *const Self) -> *const bool { &raw const (*this).value_ }
}

impl InitializedFlag {
    #[inline]
    pub unsafe fn to_bool_ref(this: *const Self) -> *const bool { &raw const (*this).value_ }
}

impl InvalidateRecordedSlots {
    #[inline]
    pub unsafe fn to_bool_ref(this: *const Self) -> *const bool { &raw const (*this).value_ }
}

impl PerformHeapLimitCheck {
    #[inline]
    pub unsafe fn to_bool_ref(this: *const Self) -> *const bool { &raw const (*this).value_ }
}

impl PerformIneffectiveMarkCompactCheck {
    #[inline]
    pub unsafe fn to_bool_ref(this: *const Self) -> *const bool { &raw const (*this).value_ }
}

impl ResizableFlag {
    #[inline]
    pub unsafe fn to_bool_ref(this: *const Self) -> *const bool { &raw const (*this).value_ }
}

impl SharedFlag {
    #[inline]
    pub unsafe fn to_bool_ref(this: *const Self) -> *const bool { &raw const (*this).value_ }
}

impl StrongAlias_VerifyNoSlotsRecordedTag_bool {
    #[inline]
    pub unsafe fn to_bool_ref(this: *const Self) -> *const bool { &raw const (*this).value_ }
}

impl StrongAlias_MarkAsIndirectJumpTargetTag_bool {
    #[inline]
    pub unsafe fn to_bool_ref(this: *const Self) -> *const bool { &raw const (*this).value_ }
}

impl AlignmentCheck {
    #[inline]
    pub unsafe fn to_bool_ref(this: *const Self) -> *const bool { &raw const (*this).value_ }
}

impl CanThrow {
    #[inline]
    pub unsafe fn to_bool_ref(this: *const Self) -> *const bool { &raw const (*this).value_ }
}

impl LazyDeoptOnThrow {
    #[inline]
    pub unsafe fn to_bool_ref(this: *const Self) -> *const bool { &raw const (*this).value_ }
}

impl UpdateTypeOnContradiction {
    #[inline]
    pub unsafe fn to_bool_ref(this: *const Self) -> *const bool { &raw const (*this).value_ }
}

impl ReportStatisticsMode {
    #[inline]
    pub unsafe fn to_bool_ref(this: *const Self) -> *const bool { &raw const (*this).value_ }
}

#[inline]
pub unsafe fn op_eq_StrongAlias_UpdateResultTag_bool_ref(
    lhs: StrongAlias_UpdateResultTag_bool,
    rhs: StrongAlias_UpdateResultTag_bool,
) -> bool {
    lhs.value_ == rhs.value_
}

#[inline]
pub unsafe fn op_eq_EmptyNames_ref(lhs: EmptyNames, rhs: EmptyNames) -> bool { lhs.value_ == rhs.value_ }

#[inline]
pub unsafe fn op_eq_SafeHeapObjectSize_ref(lhs: SafeHeapObjectSize, rhs: SafeHeapObjectSize) -> bool {
    lhs.value_ == rhs.value_
}

#[inline]
pub unsafe fn op_eq_ResizableFlag_ref(lhs: ResizableFlag, rhs: ResizableFlag) -> bool { lhs.value_ == rhs.value_ }

#[inline]
pub unsafe fn op_eq_JSDispatchHandle_ref(lhs: JSDispatchHandle, rhs: JSDispatchHandle) -> bool {
    lhs.value_ == rhs.value_
}

#[inline]
pub unsafe fn op_eq_StrongAlias_IsNewGenerationTag_bool_ref(
    lhs: StrongAlias_IsNewGenerationTag_bool,
    rhs: StrongAlias_IsNewGenerationTag_bool,
) -> bool {
    lhs.value_ == rhs.value_
}

#[inline]
pub unsafe fn op_eq_InvalidateExternalPointerSlots_ref(
    lhs: InvalidateExternalPointerSlots,
    rhs: InvalidateExternalPointerSlots,
) -> bool {
    lhs.value_ == rhs.value_
}

#[inline]
pub unsafe fn op_eq_Validation_ref(lhs: Validation, rhs: Validation) -> bool { lhs.value_ == rhs.value_ }

#[inline]
pub unsafe fn op_eq(lhs: GCEpoch, rhs: GCEpoch) -> bool { lhs.value_ == rhs.value_ }

#[inline]
pub unsafe fn op_eq_EnforceBoundsCheck_ref(lhs: EnforceBoundsCheck, rhs: EnforceBoundsCheck) -> bool {
    lhs.value_ == rhs.value_
}

#[inline]
pub unsafe fn op_eq_HasGuardRegions_ref(lhs: HasGuardRegions, rhs: HasGuardRegions) -> bool { lhs.value_ == rhs.value_ }

#[inline]
pub unsafe fn op_eq_SharedFlag_ref(lhs: SharedFlag, rhs: SharedFlag) -> bool { lhs.value_ == rhs.value_ }

// Stream operator for convenience, streams the UnderlyingType.
pub unsafe fn op_shl_GCEpochTag_u32(stream: *mut ostream, alias: *const GCEpoch) -> *mut ostream {
    ostream::op_shl_u32(stream, *GCEpoch::value_const(alias))
}

pub unsafe fn op_shl_HeapObjectSizeTag_u32(stream: *mut ostream, alias: *const SafeHeapObjectSize) -> *mut ostream {
    ostream::op_shl_u32(stream, *SafeHeapObjectSize::value_const(alias))
}

#[inline(always)]
pub unsafe fn hash_value_SharedFlagTag_bool(v: *const SharedFlag) -> usize {
    (*(&mut rt::zeroed!(hash_bool) as *mut hash_bool as *const __hash_impl_bool)).call(*SharedFlag::value_const(v))
}

#[inline(always)]
pub unsafe fn hash_value_LazyDeoptOnThrowTag_bool(v: *const LazyDeoptOnThrow) -> usize {
    (*(&mut rt::zeroed!(hash_bool) as *mut hash_bool as *const __hash_impl_bool)).call(*LazyDeoptOnThrow::value(v))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_JSDispatchHandle {
    pub _empty: u8,
}

impl hash_JSDispatchHandle {
    #[inline]
    pub unsafe fn call(self, id: *const JSDispatchHandle) -> usize {
        (*(&mut rt::zeroed!(hash_u32) as *mut hash_u32 as *const __hash_impl_u32))
            .call(*JSDispatchHandle::value_const(id))
    }
}
