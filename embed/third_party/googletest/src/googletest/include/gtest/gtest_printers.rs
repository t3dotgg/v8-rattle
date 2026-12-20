// Copyright 2007, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googletest/include/gtest/gtest-printers.h
// What libv8.so has in another form than third_party/googletest/src/googletest/include/gtest/gtest_printers.rs, or alone.

use super::*;
use crate::include::v8_platform::IdleTask;
use crate::lib::span::span_2;
use crate::lib::tuple::tuple_4;
use crate::src::base::unique_array::UniqueArray;
use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::compiler::turboshaft::snapshot_table::{NoKeyData, SnapshotTableEntryNoKeyData, SnapshotTableKey};
use crate::src::debug::debug_interface::PropertyIterator;
use crate::src::maglev::hamt::HAMTIterator;
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::fixed_array::WeakArrayList;
use crate::src::objects::map::Map;
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::MaybeObject;

/// The default case.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison<ToPrint, OtherOperand> {
    pub _empty: u8,
    pub _of: PhantomData<(ToPrint, OtherOperand)>,
}

pub type FormatForComparisonI8Array = FormatForComparison<array<i8, 4>, array<i8, 4>>;

pub type FormatForComparisonU8Array16 = FormatForComparison<array<u8, 16>, array<u8, 16>>;

pub type FormatForComparisonU8Array8 = FormatForComparison<array<u8, 8>, array<u8, 8>>;

pub type FormatForComparisonUsize = FormatForComparison<atomic<usize, AtomicBaseTrue<usize>>, u32>;

pub type FormatForComparisonMutrtcvoidI32 = FormatForComparison<*mut rt::c_void, unique_ptr<i32, default_delete<i32>>>;

pub type FormatForComparisonMutrtcvoidIdleTask =
    FormatForComparison<*mut rt::c_void, unique_ptr<IdleTask, default_delete<IdleTask>>>;

pub type FormatForComparisonMutrtcvoidPropertyIterator =
    FormatForComparison<*mut rt::c_void, unique_ptr<PropertyIterator, default_delete<PropertyIterator>>>;

pub type FormatForComparisonMutrtcvoidBackingStore =
    FormatForComparison<*mut rt::c_void, unique_ptr<BackingStore, default_delete<BackingStore>>>;

pub type FormatForComparisonU32Pair = FormatForComparison<pair<u32, u8>, pair<u32, u8>>;

pub type FormatForComparisonVariableAllocationInfo =
    FormatForComparison<pair<VariableAllocationInfo, i32>, pair<VariableAllocationInfo, i32>>;

pub type ConstFormatForComparisonI32Span =
    FormatForComparison<span_2<i32, 3, *const i32>, UniqueArray<i32, *const i32>>;

pub type FormatForComparisonI32Span = FormatForComparison<span_2<i32, 3, *const i32>, UniqueArray<i32>>;

pub type FormatForComparisonI32UniquePtr = FormatForComparison<unique_ptr<i32, default_delete<i32>>, *mut rt::c_void>;

pub type FormatForComparisonIdleTask =
    FormatForComparison<unique_ptr<IdleTask, default_delete<IdleTask>>, *mut rt::c_void>;

pub type FormatForComparisonPropertyIterator =
    FormatForComparison<unique_ptr<PropertyIterator, default_delete<PropertyIterator>>, *mut rt::c_void>;

pub type FormatForComparisonBackingStore =
    FormatForComparison<unique_ptr<BackingStore, default_delete<BackingStore>>, *mut rt::c_void>;

pub type FormatForComparisonString =
    FormatForComparison<vector<string, allocator<string>>, vector<string, allocator<string>>>;

pub type FormatForComparisonU8Vector = FormatForComparison<vector<u8, allocator<u8>>, vector<u8, allocator<u8>>>;

pub type FormatForComparisonU32Vector = FormatForComparison<vector<u32, allocator<u32>>, vector<u32, allocator<u32>>>;

pub type FormatForComparisonU16 = FormatForComparison<vector<u16, allocator<u16>>, vector<u16, allocator<u16>>>;

pub type FormatForComparisonObjectVector =
    FormatForComparison<vector<TaggedObject, allocator<TaggedObject>>, vector<TaggedObject, allocator<TaggedObject>>>;

pub type FormatForComparisonU32 = FormatForComparison<u32, atomic<usize, AtomicBaseTrue<usize>>>;

pub type FormatForComparisonDependencyGroup = FormatForComparison<Flags<u32, u32, u32>, Flags<u32, u32, u32>>;

pub type FormatForComparisonOperatorProperty =
    FormatForComparison<Flags<OperatorProperty, u8>, Flags<OperatorProperty, u8>>;

pub type ConstFormatForComparisonI32UniqueArray =
    FormatForComparison<UniqueArray<i32, *const i32>, span_2<i32, 3, *const i32>>;

pub type FormatForComparisonU8UniqueArray = FormatForComparison<UniqueArray<u8, *const u8>, ConstVector<u8>>;

pub type FormatForComparisonI32UniqueArray = FormatForComparison<UniqueArray<i32>, span_2<i32, 3, *const i32>>;

pub type FormatForComparisonU8Vector_2 = FormatForComparison<ConstVector<u8>, UniqueArray<u8, *const u8>>;

pub type FormatForComparisonMapTagged = FormatForComparison<Tagged<Map>, TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>;

pub type FormatForComparisonObject =
    FormatForComparison<TaggedObject, TaggedReadOnly<ReadOnly<WeakArrayList>, Tagged<WeakArrayList>>>;

pub type FormatForComparisonMapReadOnly = FormatForComparison<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>, Tagged<Map>>;

pub type FormatForComparisonWeakArrayList =
    FormatForComparison<TaggedReadOnly<ReadOnly<WeakArrayList>, Tagged<WeakArrayList>>, TaggedObject>;

pub type FormatForComparisonMaybeObject = FormatForComparison<
    TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
>;

pub type FormatForComparisonI32SnapshotTableKey = FormatForComparison<
    SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>,
    SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>,
>;

pub type FormatForComparisonHAMTIterator = FormatForComparison<HAMTIterator<i32, i32>, HAMTIterator<i32, i32>>;

impl<ToPrint: Copy, OtherOperand: Copy> FormatForComparison<ToPrint, OtherOperand> {
    #[inline]
    pub unsafe fn format<T: Copy>(ret: *mut string, value: *const ToPrint)
    where
        PointerPrinter: PrintValueTestBodyElem<ToPrint, T>,
    {
        print_to_string_ptr::<_, T>(ret, value);
    }

    #[inline]
    pub unsafe fn format_4<T: Copy>(ret: *mut string, value: *const ToPrint)
    where
        T: Print<ToPrint>,
    {
        print_to_string_2::<_, UniversalTersePrinter<ToPrint>, T>(ret, value);
    }

    #[inline]
    pub unsafe fn format_2(ret: *mut string, value: *const ToPrint)
    where
        *mut string: PrintToString<ToPrint>,
    {
        <*mut string as PrintToString<ToPrint>>::print_to_string(ret, value);
    }

    #[inline]
    pub unsafe fn format_5(ret: *mut string, value: *const ToPrint)
    where
        ostream: Shl<ToPrint>,
    {
        print_to_string_3(ret, value);
    }

    #[inline]
    pub unsafe fn format_6<T: Copy, U: Copy>(ret: *mut string, value: *const ToPrint)
    where
        *const ToPrint: PrintToWithPtr<T, U>,
    {
        print_to_string_5::<_, T, U>(ret, value);
    }
}

impl<T: Copy, OtherOperand: Copy> FormatForComparison<optional<T>, OtherOperand> {
    #[inline]
    pub unsafe fn format_optional(ret: *mut string, value: *const optional<T>)
    where
        ostream: Shl<T>,
    {
        print_to_string_optional(ret, value);
    }
}

impl<OtherOperand: Copy> FormatForComparison<u32, OtherOperand> {
    #[inline]
    pub unsafe fn format_7(ret: *mut string, value: *const u32) { print_to_string_8(ret, value); }
}

impl<T: Copy, OtherOperand: Copy> FormatForComparison<Option<T>, OtherOperand> {
    #[inline]
    pub unsafe fn format_fn(ret: *mut string, value: *const Option<T>)
    where
        FunctionPointerPrinter: PrintValue<T>,
    {
        print_to_string_fn(ret, value);
    }
}

pub trait PrintToString<T>: Sized {
    unsafe fn print_to_string(ret: *mut string, value: *const T);
}

impl<ToPrint: Copy, OtherOperand: Copy, T: Copy> Format<*const ToPrint, T>
    for FormatForComparison<ToPrint, OtherOperand>
where
    PointerPrinter: PrintValueTestBodyElem<ToPrint, T>,
{
    #[inline(always)]
    unsafe fn format(ret: *mut string, value: *const ToPrint) {
        FormatForComparison::<ToPrint, OtherOperand>::format::<T>(ret, value)
    }
}

impl<OtherOperand: Copy> FormatForComparisonArray<[i32; 3], OtherOperand> {
    #[inline]
    pub unsafe fn format(ret: *mut string, value: *const i32) {
        FormatForComparison::<*const i32, OtherOperand>::format::<i32>(ret, &raw const value);
    }
}

pub unsafe fn format_for_comparison_failure_message_2<T1: Copy, T2: Copy, T: Copy>(
    ret: *mut string,
    value: *const T1,
    p2: *const T2,
) where
    T: Print<T1>,
{
    FormatForComparison::<T1, T2>::format_4::<T>(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_3<T1: Copy, T2: Copy, T: Copy>(
    ret: *mut string,
    value: *const T1,
    p2: T,
) where
    *mut string: PrintToString<T1>,
{
    FormatForComparison::<T1, T2>::format_2(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_4<T1: Copy, T2: Copy>(
    ret: *mut string,
    value: *const T1,
    p2: *const T2,
) where
    ostream: Shl<T1>,
{
    FormatForComparison::<T1, T2>::format_5(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_optional<T2: Copy, T: Copy, U: Copy>(
    ret: *mut string,
    value: *const optional<T>,
    p2: U,
) where
    ostream: Shl<T>,
{
    FormatForComparison::<optional<T>, T2>::format_optional(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_6<T1: Copy, T2: Copy, T: Copy, U: Copy>(
    ret: *mut string,
    value: *const T1,
    p2: *const T2,
) where
    *const T1: PrintToWithPtr<T, U>,
{
    FormatForComparison::<T1, T2>::format_6::<T, U>(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_7<T2: Copy>(ret: *mut string, value: *const u32, p2: *const T2) {
    FormatForComparison::<u32, T2>::format_7(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_fn<T: Copy>(
    ret: *mut string,
    value: *const Option<T>,
    p2: *const Option<T>,
) where
    FunctionPointerPrinter: PrintValue<T>,
{
    FormatForComparison::<Option<T>, Option<T>>::format_fn(ret, value);
}

impl<T: Copy, U: Copy> FormatForComparisonFailureMessage<*const *mut *mut T, *const *mut U, *mut *mut T, *mut U, ()>
    for *mut string
{
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *mut *mut T, p2: *const *mut U) {
        format_for_comparison_failure_message::<
            *const *mut *mut T,
            *const *mut U,
            FormatForComparison<*mut *mut T, *mut U>,
            *mut T,
        >(ret, value, p2)
    }
}

impl<T: Copy, U: Copy> FormatForComparisonFailureMessage<*mut i8, *const T, *mut i8, T, U> for *mut string
where
    U: Format<*mut i8, ()>,
{
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *mut i8, p2: *const T) {
        format_for_comparison_failure_message::<*mut i8, *const T, U, ()>(ret, value, p2)
    }
}

impl<T: Copy, U: Copy> FormatForComparisonFailureMessage<*const i8, *const T, *const i8, T, U> for *mut string
where
    U: Format<*const i8, ()>,
{
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const i8, p2: *const T) {
        format_for_comparison_failure_message::<*const i8, *const T, U, ()>(ret, value, p2)
    }
}

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *const BaseSpace, *const *mut BaseSpace, *const BaseSpace, *mut BaseSpace, ()>: format_for_comparison_failure_message(ret: Self, value: *const *const BaseSpace, p2: *const *mut BaseSpace) = format_for_comparison_failure_message::<*const *const BaseSpace, *const *mut BaseSpace, FormatForComparison<*const BaseSpace, *mut BaseSpace>, BaseSpace>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *const HeapObjectHeader, *const *const HeapObjectHeader, *const HeapObjectHeader, *const HeapObjectHeader, ()>: format_for_comparison_failure_message(ret: Self, value: *const *const HeapObjectHeader, p2: *const *const HeapObjectHeader) = format_for_comparison_failure_message::<*const *const HeapObjectHeader, *const *const HeapObjectHeader, FormatForComparison<*const HeapObjectHeader, *const HeapObjectHeader>, HeapObjectHeader>);

impl<T: Copy> FormatForComparisonFailureMessage<*const *const i32, *const T, *const i32, T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *const i32, p2: *const T) {
        format_for_comparison_failure_message::<*const *const i32, *const T, FormatForComparison<*const i32, T>, i32>(
            ret, value, p2,
        )
    }
}

impl<T: Copy> FormatForComparisonFailureMessage<*const *const HeapEntry, *const T, *const HeapEntry, T, ()>
    for *mut string
{
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *const HeapEntry, p2: *const T) {
        format_for_comparison_failure_message::<
            *const *const HeapEntry,
            *const T,
            FormatForComparison<*const HeapEntry, T>,
            HeapEntry,
        >(ret, value, p2)
    }
}

impl<T: Copy> FormatForComparisonFailureMessage<*const *const HeapGraphEdge, *const T, *const HeapGraphEdge, T, ()>
    for *mut string
{
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *const HeapGraphEdge, p2: *const T) {
        format_for_comparison_failure_message::<
            *const *const HeapGraphEdge,
            *const T,
            FormatForComparison<*const HeapGraphEdge, T>,
            HeapGraphEdge,
        >(ret, value, p2)
    }
}

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *const MemoryChunk, *const *mut MemoryChunk, *const MemoryChunk, *mut MemoryChunk, ()>: format_for_comparison_failure_message(ret: Self, value: *const *const MemoryChunk, p2: *const *mut MemoryChunk) = format_for_comparison_failure_message::<*const *const MemoryChunk, *const *mut MemoryChunk, FormatForComparison<*const MemoryChunk, *mut MemoryChunk>, MemoryChunk>);

impl<T: Copy> FormatForComparisonFailureMessage<*const *const Instruction, *const T, *const Instruction, T, ()>
    for *mut string
{
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *const Instruction, p2: *const T) {
        format_for_comparison_failure_message::<
            *const *const Instruction,
            *const T,
            FormatForComparison<*const Instruction, T>,
            Instruction,
        >(ret, value, p2)
    }
}

impl<T: Copy> FormatForComparisonFailureMessage<*const *const Operator, *const T, *const Operator, T, ()>
    for *mut string
{
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *const Operator, p2: *const T) {
        format_for_comparison_failure_message::<
            *const *const Operator,
            *const T,
            FormatForComparison<*const Operator, T>,
            Operator,
        >(ret, value, p2)
    }
}

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *const ParallelMove, *const *mut rt::c_void, *const ParallelMove, *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *const ParallelMove, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *const ParallelMove, *const *mut rt::c_void, FormatForComparison<*const ParallelMove, *mut rt::c_void>, ParallelMove>);

impl<T: Copy> FormatForComparisonFailureMessage<*const *const ChangeOp, *const *mut T, *const ChangeOp, *mut T, ()>
    for *mut string
{
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *const ChangeOp, p2: *const *mut T) {
        format_for_comparison_failure_message::<
            *const *const ChangeOp,
            *const *mut T,
            FormatForComparison<*const ChangeOp, *mut T>,
            ChangeOp,
        >(ret, value, p2)
    }
}

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *const ComparisonOp, *const *mut rt::c_void, *const ComparisonOp, *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *const ComparisonOp, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *const ComparisonOp, *const *mut rt::c_void, FormatForComparison<*const ComparisonOp, *mut rt::c_void>, ComparisonOp>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *const ConstantOp, *const *mut rt::c_void, *const ConstantOp, *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *const ConstantOp, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *const ConstantOp, *const *mut rt::c_void, FormatForComparison<*const ConstantOp, *mut rt::c_void>, ConstantOp>);

impl<T: Copy> FormatForComparisonFailureMessage<*const *const LoadOp, *const *mut T, *const LoadOp, *mut T, ()>
    for *mut string
{
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *const LoadOp, p2: *const *mut T) {
        format_for_comparison_failure_message::<
            *const *const LoadOp,
            *const *mut T,
            FormatForComparison<*const LoadOp, *mut T>,
            LoadOp,
        >(ret, value, p2)
    }
}

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *const ReturnOp, *const *mut rt::c_void, *const ReturnOp, *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *const ReturnOp, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *const ReturnOp, *const *mut rt::c_void, FormatForComparison<*const ReturnOp, *mut rt::c_void>, ReturnOp>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *const SelectOp, *const *mut rt::c_void, *const SelectOp, *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *const SelectOp, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *const SelectOp, *const *mut rt::c_void, FormatForComparison<*const SelectOp, *mut rt::c_void>, SelectOp>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *const ShiftOp, *const *mut rt::c_void, *const ShiftOp, *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *const ShiftOp, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *const ShiftOp, *const *mut rt::c_void, FormatForComparison<*const ShiftOp, *mut rt::c_void>, ShiftOp>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *const StructGetOp, *const *mut rt::c_void, *const StructGetOp, *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *const StructGetOp, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *const StructGetOp, *const *mut rt::c_void, FormatForComparison<*const StructGetOp, *mut rt::c_void>, StructGetOp>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut BasePage, *const *mut BasePage, *mut BasePage, *mut BasePage, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut BasePage, p2: *const *mut BasePage) = format_for_comparison_failure_message::<*const *mut BasePage, *const *mut BasePage, FormatForComparison<*mut BasePage, *mut BasePage>, BasePage>);

impl<T: Copy> FormatForComparisonFailureMessage<*const *mut BaseSpace, *const T, *mut BaseSpace, T, ()>
    for *mut string
{
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *mut BaseSpace, p2: *const T) {
        format_for_comparison_failure_message::<
            *const *mut BaseSpace,
            *const T,
            FormatForComparison<*mut BaseSpace, T>,
            BaseSpace,
        >(ret, value, p2)
    }
}

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut HeapBase, *const *mut HeapBase, *mut HeapBase, *mut HeapBase, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut HeapBase, p2: *const *mut HeapBase) = format_for_comparison_failure_message::<*const *mut HeapBase, *const *mut HeapBase, FormatForComparison<*mut HeapBase, *mut HeapBase>, HeapBase>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut HeapObjectHeader, *const *mut HeapObjectHeader, *mut HeapObjectHeader, *mut HeapObjectHeader, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut HeapObjectHeader, p2: *const *mut HeapObjectHeader) = format_for_comparison_failure_message::<*const *mut HeapObjectHeader, *const *mut HeapObjectHeader, FormatForComparison<*mut HeapObjectHeader, *mut HeapObjectHeader>, HeapObjectHeader>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut LargePage, *const *mut rt::c_void, *mut LargePage, *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut LargePage, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *mut LargePage, *const *mut rt::c_void, FormatForComparison<*mut LargePage, *mut rt::c_void>, LargePage>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut NormalPage, *const *mut rt::c_void, *mut NormalPage, *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut NormalPage, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *mut NormalPage, *const *mut rt::c_void, FormatForComparison<*mut NormalPage, *mut rt::c_void>, NormalPage>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut PageMemoryRegion, *const *mut PageMemoryRegion, *mut PageMemoryRegion, *mut PageMemoryRegion, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut PageMemoryRegion, p2: *const *mut PageMemoryRegion) = format_for_comparison_failure_message::<*const *mut PageMemoryRegion, *const *mut PageMemoryRegion, FormatForComparison<*mut PageMemoryRegion, *mut PageMemoryRegion>, PageMemoryRegion>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut RawHeap, *const *mut RawHeap, *mut RawHeap, *mut RawHeap, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut RawHeap, p2: *const *mut RawHeap) = format_for_comparison_failure_message::<*const *mut RawHeap, *const *mut RawHeap, FormatForComparison<*mut RawHeap, *mut RawHeap>, RawHeap>);

impl<T: Copy> FormatForComparisonFailureMessage<*const *mut i32, *const T, *mut i32, T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *mut i32, p2: *const T) {
        format_for_comparison_failure_message::<*const *mut i32, *const T, FormatForComparison<*mut i32, T>, i32>(
            ret, value, p2,
        )
    }
}

impl<T: Copy> FormatForComparisonFailureMessage<*const *mut string, *const *mut T, *mut string, *mut T, ()>
    for *mut string
{
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const Self, p2: *const *mut T) {
        format_for_comparison_failure_message::<
            *const *mut string,
            *const *mut T,
            FormatForComparison<*mut string, *mut T>,
            string,
        >(ret, value, p2)
    }
}

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut usize, *const *mut usize, *mut usize, *mut usize, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut usize, p2: *const *mut usize) = format_for_comparison_failure_message::<*const *mut usize, *const *mut usize, FormatForComparison<*mut usize, *mut usize>, usize>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut Task, *const *mut Task, *mut Task, *mut Task, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut Task, p2: *const *mut Task) = format_for_comparison_failure_message::<*const *mut Task, *const *mut Task, FormatForComparison<*mut Task, *mut Task>, Task>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut AtomicValue<*mut rt::c_void>, *const *mut rt::c_void, *mut AtomicValue<*mut rt::c_void>, *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut AtomicValue<*mut rt::c_void>, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *mut AtomicValue<*mut rt::c_void>, *const *mut rt::c_void, FormatForComparison<*mut AtomicValue<*mut rt::c_void>, *mut rt::c_void>, AtomicValue<*mut rt::c_void>>);

impl<T: Copy> FormatForComparisonFailureMessage<*const *mut BitVector, *const *mut T, *mut BitVector, *mut T, ()>
    for *mut string
{
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *mut BitVector, p2: *const *mut T) {
        format_for_comparison_failure_message::<
            *const *mut BitVector,
            *const *mut T,
            FormatForComparison<*mut BitVector, *mut T>,
            BitVector,
        >(ret, value, p2)
    }
}

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut HeapEntry, *const *const HeapEntry, *mut HeapEntry, *const HeapEntry, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut HeapEntry, p2: *const *const HeapEntry) = format_for_comparison_failure_message::<*const *mut HeapEntry, *const *const HeapEntry, FormatForComparison<*mut HeapEntry, *const HeapEntry>, HeapEntry>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut HeapSnapshot, *const *mut rt::c_void, *mut HeapSnapshot, *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut HeapSnapshot, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *mut HeapSnapshot, *const *mut rt::c_void, FormatForComparison<*mut HeapSnapshot, *mut rt::c_void>, HeapSnapshot>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut large_page::LargePage, *const *mut rt::c_void, *mut large_page::LargePage, *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut large_page::LargePage, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *mut large_page::LargePage, *const *mut rt::c_void, FormatForComparison<*mut large_page::LargePage, *mut rt::c_void>, large_page::LargePage>);

impl<T: Copy> FormatForComparisonFailureMessage<*const *mut MemoryChunk, *const T, *mut MemoryChunk, T, ()>
    for *mut string
{
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *mut MemoryChunk, p2: *const T) {
        format_for_comparison_failure_message::<
            *const *mut MemoryChunk,
            *const T,
            FormatForComparison<*mut MemoryChunk, T>,
            MemoryChunk,
        >(ret, value, p2)
    }
}

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut MicrotaskQueue, *const *mut MicrotaskQueue, *mut MicrotaskQueue, *mut MicrotaskQueue, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut MicrotaskQueue, p2: *const *mut MicrotaskQueue) = format_for_comparison_failure_message::<*const *mut MicrotaskQueue, *const *mut MicrotaskQueue, FormatForComparison<*mut MicrotaskQueue, *mut MicrotaskQueue>, MicrotaskQueue>);

impl<T: Copy> FormatForComparisonFailureMessage<*const *mut MutablePage, *const *mut T, *mut MutablePage, *mut T, ()>
    for *mut string
{
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *mut MutablePage, p2: *const *mut T) {
        format_for_comparison_failure_message::<
            *const *mut MutablePage,
            *const *mut T,
            FormatForComparison<*mut MutablePage, *mut T>,
            MutablePage,
        >(ret, value, p2)
    }
}

impl<T: Copy>
    FormatForComparisonFailureMessage<
        *const *mut normal_page::NormalPage,
        *const *mut T,
        *mut normal_page::NormalPage,
        *mut T,
        (),
    > for *mut string
{
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(
        ret: Self,
        value: *const *mut normal_page::NormalPage,
        p2: *const *mut T,
    ) {
        format_for_comparison_failure_message::<
            *const *mut normal_page::NormalPage,
            *const *mut T,
            FormatForComparison<*mut normal_page::NormalPage, *mut T>,
            normal_page::NormalPage,
        >(ret, value, p2)
    }
}

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut OldLargeObjectSpace, *const *mut rt::c_void, *mut OldLargeObjectSpace, *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut OldLargeObjectSpace, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *mut OldLargeObjectSpace, *const *mut rt::c_void, FormatForComparison<*mut OldLargeObjectSpace, *mut rt::c_void>, OldLargeObjectSpace>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut OldSpace, *const *mut rt::c_void, *mut OldSpace, *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut OldSpace, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *mut OldSpace, *const *mut rt::c_void, FormatForComparison<*mut OldSpace, *mut rt::c_void>, OldSpace>);

impl<T: Copy> FormatForComparisonFailureMessage<*const *mut BasicBlock, *const *mut T, *mut BasicBlock, *mut T, ()>
    for *mut string
{
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *mut BasicBlock, p2: *const *mut T) {
        format_for_comparison_failure_message::<
            *const *mut BasicBlock,
            *const *mut T,
            FormatForComparison<*mut BasicBlock, *mut T>,
            BasicBlock,
        >(ret, value, p2)
    }
}

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut CallDescriptor, *const *mut rt::c_void, *mut CallDescriptor, *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut CallDescriptor, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *mut CallDescriptor, *const *mut rt::c_void, FormatForComparison<*mut CallDescriptor, *mut rt::c_void>, CallDescriptor>);

impl<T: Copy> FormatForComparisonFailureMessage<*const *mut LiveRange, *const *mut T, *mut LiveRange, *mut T, ()>
    for *mut string
{
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *mut LiveRange, p2: *const *mut T) {
        format_for_comparison_failure_message::<
            *const *mut LiveRange,
            *const *mut T,
            FormatForComparison<*mut LiveRange, *mut T>,
            LiveRange,
        >(ret, value, p2)
    }
}

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut LoopTreeLoop, *const *mut rt::c_void, *mut LoopTreeLoop, *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut LoopTreeLoop, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *mut LoopTreeLoop, *const *mut rt::c_void, FormatForComparison<*mut LoopTreeLoop, *mut rt::c_void>, LoopTreeLoop>);

impl<T: Copy> FormatForComparisonFailureMessage<*const *mut Node, *const *mut T, *mut Node, *mut T, ()>
    for *mut string
{
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *mut Node, p2: *const *mut T) {
        format_for_comparison_failure_message::<
            *const *mut Node,
            *const *mut T,
            FormatForComparison<*mut Node, *mut T>,
            Node,
        >(ret, value, p2)
    }
}

impl<T: Copy> FormatForComparisonFailureMessage<*const *mut Operation, *const *const T, *mut Operation, *const T, ()>
    for *mut string
{
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *mut Operation, p2: *const *const T) {
        format_for_comparison_failure_message::<
            *const *mut Operation,
            *const *const T,
            FormatForComparison<*mut Operation, *const T>,
            Operation,
        >(ret, value, p2)
    }
}

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut AllocationBlock, *const *mut AllocationBlock, *mut AllocationBlock, *mut AllocationBlock, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut AllocationBlock, p2: *const *mut AllocationBlock) = format_for_comparison_failure_message::<*const *mut AllocationBlock, *const *mut AllocationBlock, FormatForComparison<*mut AllocationBlock, *mut AllocationBlock>, AllocationBlock>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut maglev_basic_block::BasicBlock, *const *mut maglev_basic_block::BasicBlock, *mut maglev_basic_block::BasicBlock, *mut maglev_basic_block::BasicBlock, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut maglev_basic_block::BasicBlock, p2: *const *mut maglev_basic_block::BasicBlock) = format_for_comparison_failure_message::<*const *mut maglev_basic_block::BasicBlock, *const *mut maglev_basic_block::BasicBlock, FormatForComparison<*mut maglev_basic_block::BasicBlock, *mut maglev_basic_block::BasicBlock>, maglev_basic_block::BasicBlock>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut Float64Add, *const *mut Float64Add, *mut Float64Add, *mut Float64Add, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut Float64Add, p2: *const *mut Float64Add) = format_for_comparison_failure_message::<*const *mut Float64Add, *const *mut Float64Add, FormatForComparison<*mut Float64Add, *mut Float64Add>, Float64Add>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut LoadDataViewByteLength, *const *mut LoadDataViewByteLength, *mut LoadDataViewByteLength, *mut LoadDataViewByteLength, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut LoadDataViewByteLength, p2: *const *mut LoadDataViewByteLength) = format_for_comparison_failure_message::<*const *mut LoadDataViewByteLength, *const *mut LoadDataViewByteLength, FormatForComparison<*mut LoadDataViewByteLength, *mut LoadDataViewByteLength>, LoadDataViewByteLength>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut regexp_nodes::Node, *const *mut rt::c_void, *mut regexp_nodes::Node, *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut regexp_nodes::Node, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *mut regexp_nodes::Node, *const *mut rt::c_void, FormatForComparison<*mut regexp_nodes::Node, *mut rt::c_void>, regexp_nodes::Node>);

impl<T: Copy> FormatForComparisonFailureMessage<*const nullopt_t, *const T, nullopt_t, T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const nullopt_t, p2: *const T) {
        format_for_comparison_failure_message_2::<nullopt_t, T, UniversalPrinterNulloptT>(ret, value, p2)
    }
}

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const AddressRegion, *const AddressRegion, AddressRegion, AddressRegion, ()>: format_for_comparison_failure_message(ret: Self, value: *const AddressRegion, p2: *const AddressRegion) = format_for_comparison_failure_message_2::<AddressRegion, AddressRegion, UniversalPrinter<AddressRegion>>);

impl<T: Copy, U: Copy, V: Copy>
    FormatForComparisonFailureMessage<*const Flags<T, U, U>, *const V, Flags<T, U, U>, V, ()> for *mut string
where
    Flags<T, U, U>: PrintTo<Flags<T, U, U>>,
{
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const Flags<T, U, U>, p2: *const V) {
        format_for_comparison_failure_message_2::<Flags<T, U, U>, V, UniversalPrinter<Flags<T, U, U>>>(ret, value, p2)
    }
}

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const AllocationSpace, *const AllocationSpace, AllocationSpace, AllocationSpace, ()>: format_for_comparison_failure_message(ret: Self, value: *const AllocationSpace, p2: *const AllocationSpace) = format_for_comparison_failure_message_2::<AllocationSpace, AllocationSpace, UniversalPrinter<AllocationSpace>>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const AtomicMemoryOrder, *const AtomicMemoryOrder, AtomicMemoryOrder, AtomicMemoryOrder, ()>: format_for_comparison_failure_message(ret: Self, value: *const AtomicMemoryOrder, p2: *const AtomicMemoryOrder) = format_for_comparison_failure_message_2::<AtomicMemoryOrder, AtomicMemoryOrder, UniversalPrinter<u8>>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const BranchHint, *const BranchHint, BranchHint, BranchHint, ()>: format_for_comparison_failure_message(ret: Self, value: *const BranchHint, p2: *const BranchHint) = format_for_comparison_failure_message_2::<BranchHint, BranchHint, UniversalPrinter<BranchHint>>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const ElementsKind, *const ElementsKind, ElementsKind, ElementsKind, ()>: format_for_comparison_failure_message(ret: Self, value: *const ElementsKind, p2: *const ElementsKind) = format_for_comparison_failure_message_2::<ElementsKind, ElementsKind, UniversalPrinter<ElementsKind>>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const ExtendedMapKind, *const ExtendedMapKind, ExtendedMapKind, ExtendedMapKind, ()>: format_for_comparison_failure_message(ret: Self, value: *const ExtendedMapKind, p2: *const ExtendedMapKind) = format_for_comparison_failure_message_2::<ExtendedMapKind, ExtendedMapKind, UniversalPrinter<ExtendedMapKind>>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const FunctionSyntaxKind, *const FunctionSyntaxKind, FunctionSyntaxKind, FunctionSyntaxKind, ()>: format_for_comparison_failure_message(ret: Self, value: *const FunctionSyntaxKind, p2: *const FunctionSyntaxKind) = format_for_comparison_failure_message_2::<FunctionSyntaxKind, FunctionSyntaxKind, UniversalPrinter<FunctionSyntaxKind>>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const InstanceType, *const InstanceType, InstanceType, InstanceType, ()>: format_for_comparison_failure_message(ret: Self, value: *const InstanceType, p2: *const InstanceType) = format_for_comparison_failure_message_2::<InstanceType, InstanceType, UniversalPrinter<u16>>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const LanguageMode, *const LanguageMode, LanguageMode, LanguageMode, ()>: format_for_comparison_failure_message(ret: Self, value: *const LanguageMode, p2: *const LanguageMode) = format_for_comparison_failure_message_2::<LanguageMode, LanguageMode, UniversalPrinter<LanguageMode>>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const MachineRepresentation, *const MachineRepresentation, MachineRepresentation, MachineRepresentation, ()>: format_for_comparison_failure_message(ret: Self, value: *const MachineRepresentation, p2: *const MachineRepresentation) = format_for_comparison_failure_message_2::<MachineRepresentation, MachineRepresentation, UniversalPrinter<MachineRepresentation>>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const MachineType, *const MachineType, MachineType, MachineType, ()>: format_for_comparison_failure_message(ret: Self, value: *const MachineType, p2: *const MachineType) = format_for_comparison_failure_message_2::<MachineType, MachineType, UniversalPrinter<MachineType>>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const FunctionId, *const FunctionId, FunctionId, FunctionId, ()>: format_for_comparison_failure_message(ret: Self, value: *const FunctionId, p2: *const FunctionId) = format_for_comparison_failure_message_2::<FunctionId, FunctionId, UniversalPrinter<FunctionId>>);

impl<T: Copy> FormatForComparisonFailureMessage<*const ScopeType, *const T, ScopeType, T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const ScopeType, p2: *const T) {
        format_for_comparison_failure_message_2::<ScopeType, T, UniversalPrinter<ScopeType>>(ret, value, p2)
    }
}

impl<T: Copy, U: Copy> FormatForComparisonFailureMessage<*const Tagged<T>, *const U, Tagged<T>, U, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const Tagged<T>, p2: *const U) {
        format_for_comparison_failure_message_2::<Tagged<T>, U, UniversalPrinter<Tagged<T>>>(ret, value, p2)
    }
}

impl<T: Copy, U: Copy>
    FormatForComparisonFailureMessage<
        *const TaggedReadOnly<ReadOnly<T>, Tagged<T>>,
        *const U,
        TaggedReadOnly<ReadOnly<T>, Tagged<T>>,
        U,
        (),
    > for *mut string
{
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(
        ret: Self,
        value: *const TaggedReadOnly<ReadOnly<T>, Tagged<T>>,
        p2: *const U,
    ) {
        format_for_comparison_failure_message_2::<
            TaggedReadOnly<ReadOnly<T>, Tagged<T>>,
            U,
            UniversalPrinter<TaggedReadOnly<ReadOnly<T>, Tagged<T>>>,
        >(ret, value, p2)
    }
}

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const VariableAllocationInfo, *const VariableAllocationInfo, VariableAllocationInfo, VariableAllocationInfo, ()>: format_for_comparison_failure_message(ret: Self, value: *const VariableAllocationInfo, p2: *const VariableAllocationInfo) = format_for_comparison_failure_message_2::<VariableAllocationInfo, VariableAllocationInfo, UniversalPrinter<VariableAllocationInfo>>);

impl<T: Copy> FormatForComparisonFailureMessage<*const IrOpcodeValue, *const T, IrOpcodeValue, T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const IrOpcodeValue, p2: *const T) {
        format_for_comparison_failure_message_2::<IrOpcodeValue, T, UniversalPrinter<IrOpcodeValue>>(ret, value, p2)
    }
}

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const NumberOperationHint, *const NumberOperationHint, NumberOperationHint, NumberOperationHint, ()>: format_for_comparison_failure_message(ret: Self, value: *const NumberOperationHint, p2: *const NumberOperationHint) = format_for_comparison_failure_message_2::<NumberOperationHint, NumberOperationHint, UniversalPrinter<NumberOperationHint>>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const StoreRepresentation, *const StoreRepresentation, StoreRepresentation, StoreRepresentation, ()>: format_for_comparison_failure_message(ret: Self, value: *const StoreRepresentation, p2: *const StoreRepresentation) = format_for_comparison_failure_message_2::<StoreRepresentation, StoreRepresentation, UniversalPrinter<StoreRepresentation>>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const WriteBarrierKind, *const WriteBarrierKind, WriteBarrierKind, WriteBarrierKind, ()>: format_for_comparison_failure_message(ret: Self, value: *const WriteBarrierKind, p2: *const WriteBarrierKind) = format_for_comparison_failure_message_2::<WriteBarrierKind, WriteBarrierKind, UniversalPrinter<WriteBarrierKind>>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const BlockIndex, *const BlockIndex, BlockIndex, BlockIndex, ()>: format_for_comparison_failure_message(ret: Self, value: *const BlockIndex, p2: *const BlockIndex) = format_for_comparison_failure_message_2::<BlockIndex, BlockIndex, UniversalPrinter<BlockIndex>>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const ComparisonOpKind, *const ComparisonOpKind, ComparisonOpKind, ComparisonOpKind, ()>: format_for_comparison_failure_message(ret: Self, value: *const ComparisonOpKind, p2: *const ComparisonOpKind) = format_for_comparison_failure_message_2::<ComparisonOpKind, ComparisonOpKind, UniversalPrinter<ComparisonOpKind>>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const MemoryRepresentation, *const MemoryRepresentation, MemoryRepresentation, MemoryRepresentation, ()>: format_for_comparison_failure_message(ret: Self, value: *const MemoryRepresentation, p2: *const MemoryRepresentation) = format_for_comparison_failure_message_2::<MemoryRepresentation, MemoryRepresentation, UniversalPrinter<MemoryRepresentation>>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const OpIndex, *const OpIndex, OpIndex, OpIndex, ()>: format_for_comparison_failure_message(ret: Self, value: *const OpIndex, p2: *const OpIndex) = format_for_comparison_failure_message_2::<OpIndex, OpIndex, UniversalPrinter<OpIndex>>);

rt::forward!(*mut string as FormatForComparisonFailureMessage<*const LiftoffRegList, *const LiftoffRegList, LiftoffRegList, LiftoffRegList, ()>: format_for_comparison_failure_message(ret: Self, value: *const LiftoffRegList, p2: *const LiftoffRegList) = format_for_comparison_failure_message_2::<LiftoffRegList, LiftoffRegList, UniversalPrinter<LiftoffRegList>>);

impl<T: Copy> FormatForComparisonFailureMessage<*const ValueType, *const T, ValueType, T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const ValueType, p2: *const T) {
        format_for_comparison_failure_message_2::<ValueType, T, UniversalPrinter<ValueType>>(ret, value, p2)
    }
}

impl<T2: Copy> FormatForComparisonFailureMessage<*const u32, *const T2, u32, T2, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const u32, p2: *const T2) {
        format_for_comparison_failure_message_7::<T2>(ret, value, p2)
    }
}

impl<T: Copy, U: Copy> PrintTo<BasicCrossThreadPersistent<T, U>> for *const BasicCrossThreadPersistent<T, U> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to_2::<BasicCrossThreadPersistent<T, U>, T>(value, os) }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> PrintTo<BasicMember<T, U, V, DisabledCheckingPolicy, W>>
    for *const BasicMember<T, U, V, DisabledCheckingPolicy, W>
where
    W: Load,
{
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) {
        print_to_2::<BasicMember<T, U, V, DisabledCheckingPolicy, W>, T>(value, os)
    }
}

impl<T: Copy, U: Copy> PrintTo<BasicPersistent<T, U>> for *const BasicPersistent<T, U> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to_2::<BasicPersistent<T, U>, T>(value, os) }
}

impl<T: Copy> PrintTo<StrongAlias<T, u32>> for *const StrongAlias<T, u32>
where
    *mut ostream: OpShl<StrongAlias<T, u32>, T, u32>,
{
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to_5::<StrongAlias<T, u32>, T, u32>(value, os) }
}

rt::forward!(*const SetI32Allocator as PrintTo<SetI32Allocator>: print_to(value: Self, os: *mut ostream) = print_to_set::<i32, __tree_node_2<i32>>);

rt::forward!(*const SetUsizeAllocator as PrintTo<SetUsizeAllocator>: print_to(value: Self, os: *mut ostream) = print_to_set::<usize, __tree_node<usize, usize>>);

rt::forward!(*const vector<i32, allocator<i32>> as PrintTo<vector<i32, allocator<i32>>>: print_to(value: Self, os: *mut ostream) = print_to::<vector<i32, allocator<i32>>, *const vector<i32, allocator<i32>>, ContainerPrinter>);

rt::forward!(*const vector<u32, allocator<u32>> as PrintTo<vector<u32, allocator<u32>>>: print_to(value: Self, os: *mut ostream) = print_to::<vector<u32, allocator<u32>>, *const vector<u32, allocator<u32>>, ContainerPrinter>);

rt::forward!(*const vector<u16, allocator<u16>> as PrintTo<vector<u16, allocator<u16>>>: print_to(value: Self, os: *mut ostream) = print_to::<vector<u16, allocator<u16>>, *const vector<u16, allocator<u16>>, ContainerPrinter>);

rt::forward!(AddressRegion as PrintTo<AddressRegion>: print_to(value: Self, os: *mut ostream) = print_to::<AddressRegion, AddressRegion, StreamPrinter>);

rt::forward!(SharedFlag as PrintTo<SharedFlag>: print_to(value: Self, os: *mut ostream) = print_to::<SharedFlag, SharedFlag, StreamPrinter>);

rt::forward!(*const Time as PrintTo<Time>: print_to(value: Self, os: *mut ostream) = print_to::<Time, *const Time, StreamPrinter>);

rt::forward!(AllocationSpace as PrintTo<AllocationSpace>: print_to(value: Self, os: *mut ostream) = print_to::<AllocationSpace, AllocationSpace, StreamPrinter>);

impl<T: Copy> PrintTo<u8> for T
where
    *mut ostream: operator::OpShl<Self>,
{
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to::<u8, T, StreamPrinter>(value, os) }
}

rt::forward!(BranchHint as PrintTo<BranchHint>: print_to(value: Self, os: *mut ostream) = print_to::<BranchHint, BranchHint, StreamPrinter>);

rt::forward!(ElementsKind as PrintTo<ElementsKind>: print_to(value: Self, os: *mut ostream) = print_to::<ElementsKind, ElementsKind, StreamPrinter>);

rt::forward!(ExtendedMapKind as PrintTo<ExtendedMapKind>: print_to(value: Self, os: *mut ostream) = print_to::<ExtendedMapKind, ExtendedMapKind, StreamPrinter>);

rt::forward!(ExternalReference as PrintTo<ExternalReference>: print_to(value: Self, os: *mut ostream) = print_to::<ExternalReference, ExternalReference, StreamPrinter>);

rt::forward!(FunctionSyntaxKind as PrintTo<FunctionSyntaxKind>: print_to(value: Self, os: *mut ostream) = print_to::<FunctionSyntaxKind, FunctionSyntaxKind, StreamPrinter>);

rt::forward!(InstanceType as PrintTo<InstanceType>: print_to(value: Self, os: *mut ostream) = print_to::<InstanceType, InstanceType, StreamPrinter>);

rt::forward!(LanguageMode as PrintTo<LanguageMode>: print_to(value: Self, os: *mut ostream) = print_to::<LanguageMode, LanguageMode, StreamPrinter>);

rt::forward!(MachineRepresentation as PrintTo<MachineRepresentation>: print_to(value: Self, os: *mut ostream) = print_to::<MachineRepresentation, MachineRepresentation, StreamPrinter>);

rt::forward!(MachineType as PrintTo<MachineType>: print_to(value: Self, os: *mut ostream) = print_to::<MachineType, MachineType, StreamPrinter>);

rt::forward!(FunctionId as PrintTo<FunctionId>: print_to(value: Self, os: *mut ostream) = print_to::<FunctionId, FunctionId, StreamPrinter>);

rt::forward!(ScopeType as PrintTo<ScopeType>: print_to(value: Self, os: *mut ostream) = print_to::<ScopeType, ScopeType, StreamPrinter>);

rt::forward!(VariableAllocationInfo as PrintTo<VariableAllocationInfo>: print_to(value: Self, os: *mut ostream) = print_to::<VariableAllocationInfo, VariableAllocationInfo, StreamPrinter>);

rt::forward!(*const AddressingMode as PrintTo<AddressingMode>: print_to(value: Self, os: *mut ostream) = print_to::<AddressingMode, *const AddressingMode, StreamPrinter>);

rt::forward!(*const ArchOpcode as PrintTo<ArchOpcode>: print_to(value: Self, os: *mut ostream) = print_to::<ArchOpcode, *const ArchOpcode, StreamPrinter>);

rt::forward!(*const ElementAccess as PrintTo<ElementAccess>: print_to(value: Self, os: *mut ostream) = print_to::<ElementAccess, *const ElementAccess, StreamPrinter>);

rt::forward!(*const FieldAccess as PrintTo<FieldAccess>: print_to(value: Self, os: *mut ostream) = print_to::<FieldAccess, *const FieldAccess, StreamPrinter>);

rt::forward!(*const FlagsCondition as PrintTo<FlagsCondition>: print_to(value: Self, os: *mut ostream) = print_to::<FlagsCondition, *const FlagsCondition, StreamPrinter>);

rt::forward!(*const FlagsMode as PrintTo<FlagsMode>: print_to(value: Self, os: *mut ostream) = print_to::<FlagsMode, *const FlagsMode, StreamPrinter>);

rt::forward!(*const FrameStateInfo as PrintTo<FrameStateInfo>: print_to(value: Self, os: *mut ostream) = print_to::<FrameStateInfo, *const FrameStateInfo, StreamPrinter>);

rt::forward!(*const IfValueParameters as PrintTo<IfValueParameters>: print_to(value: Self, os: *mut ostream) = print_to::<IfValueParameters, *const IfValueParameters, StreamPrinter>);

rt::forward!(IrOpcodeValue as PrintTo<IrOpcodeValue>: print_to(value: Self, os: *mut ostream) = print_to::<IrOpcodeValue, IrOpcodeValue, StreamPrinter>);

rt::forward!(NumberOperationHint as PrintTo<NumberOperationHint>: print_to(value: Self, os: *mut ostream) = print_to::<NumberOperationHint, NumberOperationHint, StreamPrinter>);

rt::forward!(StoreRepresentation as PrintTo<StoreRepresentation>: print_to(value: Self, os: *mut ostream) = print_to::<StoreRepresentation, StoreRepresentation, StreamPrinter>);

rt::forward!(*const WasmTypeCheckConfig as PrintTo<WasmTypeCheckConfig>: print_to(value: Self, os: *mut ostream) = print_to::<WasmTypeCheckConfig, *const WasmTypeCheckConfig, StreamPrinter>);

rt::forward!(WriteBarrierKind as PrintTo<WriteBarrierKind>: print_to(value: Self, os: *mut ostream) = print_to::<WriteBarrierKind, WriteBarrierKind, StreamPrinter>);

rt::forward!(BlockIndex as PrintTo<BlockIndex>: print_to(value: Self, os: *mut ostream) = print_to::<BlockIndex, BlockIndex, StreamPrinter>);

rt::forward!(ComparisonOpKind as PrintTo<ComparisonOpKind>: print_to(value: Self, os: *mut ostream) = print_to::<ComparisonOpKind, ComparisonOpKind, StreamPrinter>);

rt::forward!(MemoryRepresentation as PrintTo<MemoryRepresentation>: print_to(value: Self, os: *mut ostream) = print_to::<MemoryRepresentation, MemoryRepresentation, StreamPrinter>);

rt::forward!(OpIndex as PrintTo<OpIndex>: print_to(value: Self, os: *mut ostream) = print_to::<OpIndex, OpIndex, StreamPrinter>);

rt::forward!(*const Type as PrintTo<Type>: print_to(value: Self, os: *mut ostream) = print_to::<Type, *const Type, StreamPrinter>);

rt::forward!(*const Bytecode as PrintTo<Bytecode>: print_to(value: Self, os: *mut ostream) = print_to::<Bytecode, *const Bytecode, StreamPrinter>);

rt::forward!(AddressType as PrintTo<AddressType>: print_to(value: Self, os: *mut ostream) = print_to::<AddressType, AddressType, StreamPrinter>);

rt::forward!(LiftoffRegList as PrintTo<LiftoffRegList>: print_to(value: Self, os: *mut ostream) = print_to::<LiftoffRegList, LiftoffRegList, StreamPrinter>);

rt::forward!(ValueType as PrintTo<ValueType>: print_to(value: Self, os: *mut ostream) = print_to::<ValueType, ValueType, StreamPrinter>);

impl<T: Copy> PrintTo<Flags<T, u32, u32>> for Flags<T, u32, u32> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to_flags::<T>(value, os) }
}

impl<T: Copy> PrintTo<TNode<T>> for TNode<T> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to_t_node::<T>(value, os) }
}

impl<T: Copy> PrintTo<Tagged<T>> for Tagged<T> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to_tagged::<T>(value, os) }
}

impl<T: Copy> PrintTo<TaggedReadOnly<ReadOnly<T>, Tagged<T>>> for TaggedReadOnly<ReadOnly<T>, Tagged<T>> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to_read_only::<T>(value, os) }
}

impl<T: Copy> PrintTo<ZoneVector<*mut T>> for *const ZoneVector<*mut T> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to_6::<ZoneVector<*mut T>, T>(value, os) }
}

rt::forward!(*const BasicBlock as PrintTo<BasicBlock>: print_to(value: Self, os: *mut ostream) = print_to_6::<BasicBlock, Node>);

rt::forward!(*const DeoptimizeParameters as PrintTo<DeoptimizeParameters>: print_to(value: Self, os: *mut ostream) = print_to_7::<DeoptimizeParameters>);

rt::forward!(*const NodeInputs as PrintTo<NodeInputs>: print_to(value: Self, os: *mut ostream) = print_to_8::<NodeInputs, InputsConstIterator>);

rt::forward!(*const NodeUses as PrintTo<NodeUses>: print_to(value: Self, os: *mut ostream) = print_to_8::<NodeUses, UsesConstIterator>);

impl<const N: usize> PrintTo<FloatType<N>> for *const FloatType<N> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to_3::<FloatType<N>>(value, os) }
}

impl<const N: usize> PrintTo<WordType<N>> for *const WordType<N> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to_3::<WordType<N>>(value, os) }
}

impl<T: Copy, const N: i32, const M: i32> PrintTo<BitMask<T, N, M>> for *const BitMask<T, N, M>
where
    BitMask<T, N, M>: gmock_matchers::End + NeWithValue + TrailingZeros + Inc,
{
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to_bit_mask::<T, N, M>(value, os) }
}

rt::forward!(*const u32 as PrintTo<u32>: print_to(value: Self, os: *mut ostream) = print_to_9::<u32>);

rt::forward!(*const usize as PrintTo<usize>: print_to(value: Self, os: *mut ostream) = print_to_9::<usize>);

pub unsafe fn print_tuple_to<T: Copy, U: Copy, V: Copy>(t: *const T, p2: integral_constant<usize>, os: *mut ostream)
where
    *const T: Get<*mut U, 0, *mut U, V>,
{
    UniversalPrinter::print_ptr::<U>(*<*const T as Get<*mut U, 0, *mut U, V>>::get(t), os);
}

pub unsafe fn print_tuple_to_ptr<T: Copy>(t: *const tuple_1_2<*mut T>, p2: integral_constant<usize>, os: *mut ostream) {
    UniversalPrinter::print_ptr::<T>(*get_copy_tuple_7(t), os);
}

pub unsafe fn print_to_pair<T1: Copy>(value: *const pair<T1, i32>, os: *mut ostream)
where
    T1: PrintTo<T1>,
{
    print_i8(os, b'(' as i8);
    // We cannot use universal_print(value.first, os) here, as T1 may be
    // a reference type.  The same for printing value.second.
    UniversalPrinter::<T1>::print_3::<T1>((*value).first, os);
    print_str(os, c", ".as_ptr());
    UniversalPrinter::print((*value).second, os);
    print_i8(os, b')' as i8);
}

/// Implements printing a non-reference type T by letting the compiler
/// pick the right overload of PrintTo() for T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

pub type UniversalPrinterNode = UniversalPrinter<tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>>;

pub type UniversalPrinterMap = UniversalPrinter<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>;

pub type UniversalPrinterWeakArrayList =
    UniversalPrinter<TaggedReadOnly<ReadOnly<WeakArrayList>, Tagged<WeakArrayList>>>;

pub type UniversalPrinterMaybeObject =
    UniversalPrinter<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>;

pub type UniversalPrinterI32 = UniversalPrinter<SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>>;

impl<T: Copy> UniversalPrinter<T> {
    /// Note: we deliberately don't call this PrintTo(), as that name
    /// conflicts with ::testing::internal::PrintTo in the body of the
    /// function.
    #[inline]
    pub unsafe fn print_ptr<U: Copy>(value: T, os: *mut ostream)
    where
        PointerPrinter: PrintValueTestBodyElem<T, U>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_ptr::<_, U>(value, os);
    }

    #[inline]
    pub unsafe fn print_3<U: Copy>(value: U, os: *mut ostream)
    where
        U: PrintTo<T>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        <U as PrintTo<T>>::print_to(value, os);
    }

    #[inline]
    pub unsafe fn print_6<U: Copy>(value: U, os: *mut ostream)
    where
        U: PrintWithFallback<T>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_13::<T, _>(value, os);
    }

    #[inline]
    pub unsafe fn print(value: T, os: *mut ostream)
    where
        ostream: Shl<T>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_11(value, os);
    }

    #[inline]
    pub unsafe fn print_4<U: Copy, V: Copy>(value: *const T, os: *mut ostream)
    where
        *const T: PrintToWithPtr<U, V>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        <*const T as PrintToWithPtr<U, V>>::print_to(value, os);
    }

    #[inline]
    pub unsafe fn print_tuple<const N: usize, U: Copy, V: Copy>(value: *const T, os: *mut ostream)
    where
        *const T: PrintTupleTo<N, U, V>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_tuple::<_, N, U, V>(value, os);
    }

    #[inline]
    pub unsafe fn print_5<U: Copy, V: Copy>(value: U, os: *mut ostream)
    where
        *mut ostream: string_format::OpShl<U, V>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_12::<_, V>(value, os);
    }
}

impl UniversalPrinter<u32> {
    #[inline]
    pub unsafe fn print_7(value: u32, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_14(value, os);
    }
}

impl<T: Copy> UniversalPrinter<Option<T>> {
    #[inline]
    pub unsafe fn print_fn(value: Option<T>, os: *mut ostream)
    where
        FunctionPointerPrinter: PrintValue<T>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_fn::<T>(value, os);
    }
}

pub trait PrintTo<T>: Sized {
    unsafe fn print_to(value: Self, os: *mut ostream);
}

impl<U: Copy, T: Copy> Print<U> for UniversalPrinter<T>
where
    U: PrintTo<T>,
{
    #[inline(always)]
    unsafe fn print(value: U, os: *mut ostream) { UniversalPrinter::<T>::print_3::<U>(value, os) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

pub type UniversalTersePrinterMap = UniversalTersePrinter<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>;

pub type UniversalTersePrinterWeakArrayList =
    UniversalTersePrinter<TaggedReadOnly<ReadOnly<WeakArrayList>, Tagged<WeakArrayList>>>;

pub type UniversalTersePrinterMaybeObject =
    UniversalTersePrinter<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>;

pub type UniversalTersePrinterI32SnapshotTableKey =
    UniversalTersePrinter<SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>>;

impl<T: Copy> UniversalTersePrinter<T> {
    #[inline]
    pub unsafe fn print_ptr<U: Copy>(value: T, os: *mut ostream)
    where
        PointerPrinter: PrintValueTestBodyElem<T, U>,
    {
        universal_print_ptr::<_, U>(value, os);
    }

    #[inline]
    pub unsafe fn print<U: Copy, V: Copy>(value: U, os: *mut ostream)
    where
        V: Print<U>,
    {
        universal_print_2::<_, V>(value, os);
    }

    #[inline]
    pub unsafe fn print_4<U: Copy>(value: U, os: *mut ostream)
    where
        U: PrintWithFallback<T>,
    {
        universal_print_6::<T, _>(value, os);
    }

    #[inline]
    pub unsafe fn print_2(value: T, os: *mut ostream)
    where
        ostream: Shl<T>,
    {
        universal_print(value, os);
    }

    #[inline]
    pub unsafe fn print_6<U: Copy, V: Copy>(value: *const T, os: *mut ostream)
    where
        *const T: PrintToWithPtr<U, V>,
    {
        universal_print_3::<_, U, V>(value, os);
    }

    #[inline]
    pub unsafe fn print_3<U: Copy, V: Copy>(value: U, os: *mut ostream)
    where
        *mut ostream: string_format::OpShl<U, V>,
    {
        universal_print_5::<T, _, V>(value, os);
    }
}

impl<T: Copy> UniversalTersePrinter<optional<T>> {
    #[inline]
    pub unsafe fn print_optional(value: *const optional<T>, os: *mut ostream)
    where
        ostream: Shl<T>,
    {
        universal_print_optional(value, os);
    }
}

impl UniversalTersePrinter<u32> {
    #[inline]
    pub unsafe fn print_7(value: u32, os: *mut ostream) { universal_print_7(value, os); }
}

impl<T: Copy> UniversalTersePrinter<Option<T>> {
    #[inline]
    pub unsafe fn print_fn(value: Option<T>, os: *mut ostream)
    where
        FunctionPointerPrinter: PrintValue<T>,
    {
        universal_print_fn::<T>(value, os);
    }
}

impl<U: Copy, T: Copy, V: Copy> Print_2<U, V> for UniversalTersePrinter<T>
where
    V: Print<U>,
{
    #[inline(always)]
    unsafe fn print(value: U, os: *mut ostream) { UniversalTersePrinter::<T>::print::<U, V>(value, os) }
}

/// Prints a value using the type inferred by the compiler.  The
/// difference between this and UniversalTersePrint() is that for a
/// (const) char pointer, this prints both the pointer and the
/// NUL-terminated string.
pub unsafe fn universal_print_ptr<T: Copy, U: Copy>(value: T, os: *mut ostream)
where
    PointerPrinter: PrintValueTestBodyElem<T, U>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::<T>::print_ptr::<U>(value, os);
}

pub unsafe fn universal_print_6<T_2: Copy, T: Copy>(value: T, os: *mut ostream)
where
    T: PrintWithFallback<T_2>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::<T_2>::print_6::<T>(value, os);
}

pub unsafe fn universal_print<T: Copy>(value: T, os: *mut ostream)
where
    ostream: Shl<T>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::<T>::print(value, os);
}

pub unsafe fn universal_print_3<T: Copy, U: Copy, V: Copy>(value: *const T, os: *mut ostream)
where
    *const T: PrintToWithPtr<U, V>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::<T>::print_4::<U, V>(value, os);
}

pub unsafe fn universal_print_tuple<T: Copy, const N: usize, U: Copy, V: Copy>(value: *const T, os: *mut ostream)
where
    *const T: PrintTupleTo<N, U, V>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::<T>::print_tuple::<N, U, V>(value, os);
}

pub unsafe fn universal_print_5<T_2: Copy, T: Copy, U: Copy>(value: T, os: *mut ostream)
where
    *mut ostream: string_format::OpShl<T, U>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::<T_2>::print_5::<_, U>(value, os);
}

pub unsafe fn universal_print_fn<T: Copy>(value: Option<T>, os: *mut ostream)
where
    FunctionPointerPrinter: PrintValue<T>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::<Option<T>>::print_fn(value, os);
}

pub unsafe fn print_to_string_ptr<T: Copy, U: Copy>(ret: *mut string, value: *const T)
where
    PointerPrinter: PrintValueTestBodyElem<T, U>,
{
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::<T>::print_ptr::<U>(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string<T: Copy, U: Copy>(ret: *mut string, value: *const T)
where
    U: Print<*const T>,
{
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::<T>::print::<_, U>(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_3<T: Copy>(ret: *mut string, value: *const T)
where
    ostream: Shl<T>,
{
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::<T>::print_2(*value, (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream);
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_optional<T: Copy>(ret: *mut string, value: *const optional<T>)
where
    ostream: Shl<T>,
{
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::<optional<T>>::print_optional(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_5<T: Copy, U: Copy, V: Copy>(ret: *mut string, value: *const T)
where
    *const T: PrintToWithPtr<U, V>,
{
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::<T>::print_6::<U, V>(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_6<T: Copy, U: Copy>(ret: *mut string, value: *const T)
where
    *mut ostream: string_format::OpShl<*const T, U>,
{
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::<T>::print_3::<_, U>(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_fn<T: Copy>(ret: *mut string, value: *const Option<T>)
where
    FunctionPointerPrinter: PrintValue<T>,
{
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::<Option<T>>::print_fn(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str(ret, ss);
}

impl<T: Copy, U: Copy> PrintToString<BasicCrossThreadPersistent<T, U>> for *mut string {
    #[inline(always)]
    unsafe fn print_to_string(ret: Self, value: *const BasicCrossThreadPersistent<T, U>) {
        print_to_string::<BasicCrossThreadPersistent<T, U>, UniversalPrinter<BasicCrossThreadPersistent<T, U>>>(
            ret, value,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> PrintToString<BasicMember<T, U, V, DisabledCheckingPolicy, W>> for *mut string
where
    W: Load,
{
    #[inline(always)]
    unsafe fn print_to_string(ret: Self, value: *const BasicMember<T, U, V, DisabledCheckingPolicy, W>) {
        print_to_string::<
            BasicMember<T, U, V, DisabledCheckingPolicy, W>,
            UniversalPrinter<BasicMember<T, U, V, DisabledCheckingPolicy, W>>,
        >(ret, value)
    }
}

impl<T: Copy, U: Copy> PrintToString<BasicPersistent<T, U>> for *mut string {
    #[inline(always)]
    unsafe fn print_to_string(ret: Self, value: *const BasicPersistent<T, U>) {
        print_to_string::<BasicPersistent<T, U>, UniversalPrinter<BasicPersistent<T, U>>>(ret, value)
    }
}

impl<T: Copy, const N: usize> PrintToString<array<T, N>> for *mut string
where
    *const array<T, N>: PrintTo<array<T, N>>,
{
    #[inline(always)]
    unsafe fn print_to_string(ret: Self, value: *const array<T, N>) {
        print_to_string::<array<T, N>, UniversalPrinter<array<T, N>>>(ret, value)
    }
}

impl<T: Copy> PrintToString<set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>> for *mut string
where
    *const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>:
        PrintTo<set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>>,
{
    #[inline(always)]
    unsafe fn print_to_string(
        ret: Self,
        value: *const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>,
    ) {
        print_to_string::<
            set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>,
            UniversalPrinter<set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>>,
        >(ret, value)
    }
}

impl<T: Copy> PrintToString<vector<T, allocator<T>>> for *mut string
where
    *const vector<T, allocator<T>>: PrintTo<vector<T, allocator<T>>>,
{
    #[inline(always)]
    unsafe fn print_to_string(ret: Self, value: *const vector<T, allocator<T>>) {
        print_to_string::<vector<T, allocator<T>>, UniversalPrinter<vector<T, allocator<T>>>>(ret, value)
    }
}

impl<T: Copy> PrintToString<StrongAlias<T, u32>> for *mut string
where
    *mut ostream: OpShl<StrongAlias<T, u32>, T, u32>,
{
    #[inline(always)]
    unsafe fn print_to_string(ret: Self, value: *const StrongAlias<T, u32>) {
        print_to_string::<StrongAlias<T, u32>, UniversalPrinter<StrongAlias<T, u32>>>(ret, value)
    }
}

rt::forward!(*mut string as PrintToString<Time>: print_to_string(ret: Self, value: *const Time) = print_to_string::<Time, UniversalPrinter<Time>>);

impl<T: Copy> PrintToString<ConstVector<T>> for *mut string
where
    *const ConstVector<T>: PrintTo<ConstVector<T>>,
{
    #[inline(always)]
    unsafe fn print_to_string(ret: Self, value: *const ConstVector<T>) {
        print_to_string::<ConstVector<T>, UniversalPrinter<ConstVector<T>>>(ret, value)
    }
}

rt::forward!(*mut string as PrintToString<AddressingMode>: print_to_string(ret: Self, value: *const AddressingMode) = print_to_string::<AddressingMode, UniversalPrinter<AddressingMode>>);

rt::forward!(*mut string as PrintToString<ArchOpcode>: print_to_string(ret: Self, value: *const ArchOpcode) = print_to_string::<ArchOpcode, UniversalPrinter<ArchOpcode>>);

rt::forward!(*mut string as PrintToString<DeoptimizeParameters>: print_to_string(ret: Self, value: *const DeoptimizeParameters) = print_to_string::<DeoptimizeParameters, UniversalPrinter<DeoptimizeParameters>>);

rt::forward!(*mut string as PrintToString<ElementAccess>: print_to_string(ret: Self, value: *const ElementAccess) = print_to_string::<ElementAccess, UniversalPrinter<ElementAccess>>);

rt::forward!(*mut string as PrintToString<FlagsCondition>: print_to_string(ret: Self, value: *const FlagsCondition) = print_to_string::<FlagsCondition, UniversalPrinter<FlagsCondition>>);

rt::forward!(*mut string as PrintToString<FlagsMode>: print_to_string(ret: Self, value: *const FlagsMode) = print_to_string::<FlagsMode, UniversalPrinter<FlagsMode>>);

rt::forward!(*mut string as PrintToString<FrameStateInfo>: print_to_string(ret: Self, value: *const FrameStateInfo) = print_to_string::<FrameStateInfo, UniversalPrinter<FrameStateInfo>>);

rt::forward!(*mut string as PrintToString<IfValueParameters>: print_to_string(ret: Self, value: *const IfValueParameters) = print_to_string::<IfValueParameters, UniversalPrinter<IfValueParameters>>);

rt::forward!(*mut string as PrintToString<WasmTypeCheckConfig>: print_to_string(ret: Self, value: *const WasmTypeCheckConfig) = print_to_string::<WasmTypeCheckConfig, UniversalPrinter<WasmTypeCheckConfig>>);

impl<const N: usize> PrintToString<FloatType<N>> for *mut string {
    #[inline(always)]
    unsafe fn print_to_string(ret: Self, value: *const FloatType<N>) {
        print_to_string::<FloatType<N>, UniversalPrinter<FloatType<N>>>(ret, value)
    }
}

rt::forward!(*mut string as PrintToString<Type>: print_to_string(ret: Self, value: *const Type) = print_to_string::<Type, UniversalPrinter<Type>>);

impl<const N: usize> PrintToString<WordType<N>> for *mut string {
    #[inline(always)]
    unsafe fn print_to_string(ret: Self, value: *const WordType<N>) {
        print_to_string::<WordType<N>, UniversalPrinter<WordType<N>>>(ret, value)
    }
}

rt::forward!(*mut string as PrintToString<Bytecode>: print_to_string(ret: Self, value: *const Bytecode) = print_to_string::<Bytecode, UniversalPrinter<Bytecode>>);

rt::forward!(*mut string as PrintToString<OperandScale>: print_to_string(ret: Self, value: *const OperandScale) = print_to_string::<OperandScale, UniversalPrinter<u8>>);

rt::forward!(*mut string as PrintToString<u32>: print_to_string(ret: Self, value: *const u32) = print_to_string::<u32, UniversalPrinter<u32>>);

rt::forward!(*mut string as PrintToString<usize>: print_to_string(ret: Self, value: *const usize) = print_to_string::<usize, UniversalPrinter<usize>>);

impl<T: Copy> PrintToString<MagicNumbersForDivision<T>> for *mut string
where
    *mut ostream: string_format::OpShl<*const MagicNumbersForDivision<T>, T>,
{
    #[inline(always)]
    unsafe fn print_to_string(ret: Self, value: *const MagicNumbersForDivision<T>) {
        print_to_string_6::<MagicNumbersForDivision<T>, T>(ret, value)
    }
}

impl<const N: usize> PrintToString<Slices<WordType<N>>> for *mut string
where
    *mut ostream: string_format::OpShl<*const Slices<WordType<N>>, WordType<N>>,
{
    #[inline(always)]
    unsafe fn print_to_string(ret: Self, value: *const Slices<WordType<N>>) {
        print_to_string_6::<Slices<WordType<N>>, WordType<N>>(ret, value)
    }
}
