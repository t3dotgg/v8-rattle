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
use crate::lib::tuple::{get_copy_0_tuple, tuple_4};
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

impl ContainerPrinter {
    #[inline]
    pub unsafe fn print_value<T: Copy, U: Copy>(container: *const T, os: *mut ostream)
    where
        T: Begin<*const T, __wrap_iter<*const U>> + End<*const T, __wrap_iter<*const U>>,
        U: PrintToWithT,
    {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each(
            <T as Begin<*const T, __wrap_iter<*const U>>>::begin(container).__i,
            <T as End<*const T, __wrap_iter<*const U>>>::end(container).__i,
        ) {
            if count > 0 {
                print_i8(os, b',' as i8);
                if count == max_count {
                    // Enough has been printed.
                    print_str(os, c" ...".as_ptr());
                    break;
                }
            }
            print_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            universal_print_tuple::<U, U>(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_i8_vector<T: Copy>(container: *const ConstVector<T>, os: *mut ostream)
    where
        T: PrintToWithT,
    {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each((*container).begin(), (*container).end()) {
            if count > 0 {
                print_i8(os, b',' as i8);
                if count == max_count {
                    // Enough has been printed.
                    print_str(os, c" ...".as_ptr());
                    break;
                }
            }
            print_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            universal_print_tuple::<T, T>(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_2<T: Copy, U: Copy>(container: *const T, os: *mut ostream)
    where
        T: Begin<*const T, *const *mut U> + End<*const T, *const *mut U>,
        *mut U: PrintTo<*mut U>,
    {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each(
            <T as Begin<*const T, *const *mut U>>::begin(container),
            <T as End<*const T, *const *mut U>>::end(container),
        ) {
            if count > 0 {
                print_i8(os, b',' as i8);
                if count == max_count {
                    // Enough has been printed.
                    print_str(os, c" ...".as_ptr());
                    break;
                }
            }
            print_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            universal_print_2::<*mut U, UniversalPrinter<*mut U>>(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }
}

impl<T: Copy, U: Copy> PrintValueWithValue<*const T, T, U> for ContainerPrinter
where
    T: Begin<*const T, __wrap_iter<*const U>> + End<*const T, __wrap_iter<*const U>>,
    U: PrintToWithT,
{
    #[inline(always)]
    unsafe fn print_value(container: *const T, os: *mut ostream) {
        ContainerPrinter::print_value::<T, U>(container, os)
    }
}

impl<T: Copy, U: Copy> PrintValueWithValue<T, U, ()> for StreamPrinter
where
    *mut ostream: PrintOpcode<T>,
{
    #[inline(always)]
    unsafe fn print_value(value: T, os: *mut ostream) { StreamPrinter::print_value::<T>(value, os) }
}

pub trait PrintValueWithValue<T, T_2, U>: Sized {
    unsafe fn print_value(value: T, os: *mut ostream);
}

pub unsafe fn print_with_fallback_2<T: Copy, U: Copy, T_2: Copy, V: Copy>(value: T, os: *mut ostream)
where
    U: PrintValueWithValue<T, T_2, V>,
{
    <U as PrintValueWithValue<T, T_2, V>>::print_value(value, os);
}

pub unsafe fn print_with_fallback_vector_2<T: Copy>(value: *const vector<T, allocator<T>>, os: *mut ostream)
where
    ostream: Shl<T>,
{
    ContainerPrinter::print_value_vector::<T>(value, os);
}

pub unsafe fn print_with_fallback_i8_vector<T: Copy>(value: *const ConstVector<T>, os: *mut ostream)
where
    T: PrintToWithT,
{
    ContainerPrinter::print_value_i8_vector::<T>(value, os);
}

pub unsafe fn print_with_fallback_10<T: Copy, U: Copy>(value: *const T, os: *mut ostream)
where
    T: Begin<*const T, *const *mut U> + End<*const T, *const *mut U>,
    *mut U: PrintTo<*mut U>,
{
    ContainerPrinter::print_value_2::<T, U>(value, os);
}

/// The default case.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison<ToPrint, OtherOperand> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(ToPrint, OtherOperand)>,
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
        T: Print<ToPrint>,
    {
        print_to_string_ptr::<ToPrint, UniversalTersePrinter<ToPrint>, T>(ret, value);
    }

    #[inline]
    pub unsafe fn format_3(ret: *mut string, value: *const ToPrint) { print_to_string_4::<ToPrint>(ret, value); }

    #[inline]
    pub unsafe fn format_str(ret: *mut string, value: *const ToPrint)
    where
        ToPrint: PrintToWithT,
    {
        print_to_string_smi::<ToPrint>(ret, value);
    }

    #[inline]
    pub unsafe fn format_2<T: Copy>(ret: *mut string, value: *const ToPrint)
    where
        T: Print<*const ToPrint>,
    {
        print_to_string::<ToPrint, T>(ret, value);
    }

    #[inline]
    pub unsafe fn format_5(ret: *mut string, value: *const ToPrint)
    where
        ostream: Shl<ToPrint>,
    {
        print_to_string_2::<ToPrint>(ret, value);
    }

    #[inline]
    pub unsafe fn format_6<T: Copy, U: Copy>(ret: *mut string, value: *const ToPrint)
    where
        *const ToPrint: PrintToWithPtr<T, U>,
    {
        print_to_string_5::<ToPrint, T, U>(ret, value);
    }

    #[inline]
    pub unsafe fn format_7<T: Copy>(ret: *mut string, value: *const ToPrint)
    where
        *mut ostream: PrintArrayType<*const ToPrint, T>,
    {
        print_to_string_6::<ToPrint, T>(ret, value);
    }
}

impl<T: Copy, OtherOperand: Copy> FormatForComparison<optional<T>, OtherOperand> {
    #[inline]
    pub unsafe fn format_optional(ret: *mut string, value: *const optional<T>)
    where
        ostream: Shl<T>,
    {
        print_to_string_optional::<T>(ret, value);
    }
}

impl<T: Copy, OtherOperand: Copy> FormatForComparison<Option<T>, OtherOperand> {
    #[inline]
    pub unsafe fn format_fn(ret: *mut string, value: *const Option<T>)
    where
        FunctionPointerPrinter: PrintValue<T>,
    {
        print_to_string_fn::<T>(ret, value);
    }
}

impl<ToPrint: Copy, OtherOperand: Copy, T: Copy> Format<*const ToPrint, T>
    for FormatForComparison<ToPrint, OtherOperand>
where
    T: Print<ToPrint>,
{
    #[inline(always)]
    unsafe fn format(ret: *mut string, value: *const ToPrint) {
        FormatForComparison::<ToPrint, OtherOperand>::format::<T>(ret, value)
    }
}

impl<OtherOperand: Copy> FormatForComparisonArray<[i32; 3], OtherOperand> {
    #[inline]
    pub unsafe fn format(ret: *mut string, value: *const i32) {
        FormatForComparison::<*const i32, OtherOperand>::format::<UniversalPrinter<*const i32>>(ret, &raw const value);
    }
}

pub unsafe fn format_for_comparison_failure_message_5<T1: Copy, T2: Copy>(
    ret: *mut string,
    value: *const T1,
    p2: *const T2,
) {
    FormatForComparison::<T1, T2>::format_3(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_str<T1: Copy, T2: Copy>(
    ret: *mut string,
    value: *const T1,
    p2: *const T2,
) where
    T1: PrintToWithT,
{
    FormatForComparison::<T1, T2>::format_str(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_3<T1: Copy, T: Copy, T2: Copy, U: Copy>(
    ret: *mut string,
    value: *const T1,
    p2: T,
) where
    U: Print<*const T1>,
{
    FormatForComparison::<T1, T2>::format_2::<U>(ret, value);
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

pub unsafe fn format_for_comparison_failure_message_optional<T: Copy, U: Copy, T2: Copy>(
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

pub unsafe fn format_for_comparison_failure_message_7<T1: Copy, T2: Copy, T: Copy>(
    ret: *mut string,
    value: *const T1,
    p2: *const T2,
) where
    *mut ostream: PrintArrayType<*const T1, T>,
{
    FormatForComparison::<T1, T2>::format_7::<T>(ret, value);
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

pub unsafe fn print_to<T: Copy, U: Copy, T_2: Copy, V: Copy>(value: T, os: *mut ostream)
where
    U: PrintValueWithValue<T, T_2, V>,
{
    print_with_fallback_2::<T, U, T_2, V>(value, os);
}

pub unsafe fn print_to_vector_2<T: Copy>(value: *const vector<T, allocator<T>>, os: *mut ostream)
where
    ostream: Shl<T>,
{
    print_with_fallback_vector_2::<T>(value, os);
}

pub unsafe fn print_to_i8_vector<T: Copy>(value: *const ConstVector<T>, os: *mut ostream)
where
    T: PrintToWithT,
{
    print_with_fallback_i8_vector::<T>(value, os);
}

pub unsafe fn print_to_7<T: Copy, U: Copy>(value: *const T, os: *mut ostream)
where
    T: Begin<*const T, *const *mut U> + End<*const T, *const *mut U>,
    *mut U: PrintTo<*mut U>,
{
    print_with_fallback_10::<T, U>(value, os);
}

impl<T: Copy> PrintTo<*mut *mut T> for *mut *mut T {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to_ptr::<*mut *mut T, *mut T>(value, os) }
}

rt::forward!(*const BaseSpace as PrintTo<*const BaseSpace>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*const BaseSpace, BaseSpace>);

rt::forward!(*const HeapObjectHeader as PrintTo<*const HeapObjectHeader>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*const HeapObjectHeader, HeapObjectHeader>);

rt::forward!(*const i32 as PrintTo<*const i32>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*const i32, i32>);

rt::forward!(*const HeapEntry as PrintTo<*const HeapEntry>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*const HeapEntry, HeapEntry>);

rt::forward!(*const HeapGraphEdge as PrintTo<*const HeapGraphEdge>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*const HeapGraphEdge, HeapGraphEdge>);

rt::forward!(*const MemoryChunk as PrintTo<*const MemoryChunk>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*const MemoryChunk, MemoryChunk>);

rt::forward!(*const Instruction as PrintTo<*const Instruction>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*const Instruction, Instruction>);

rt::forward!(*const Operator as PrintTo<*const Operator>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*const Operator, Operator>);

rt::forward!(*const ParallelMove as PrintTo<*const ParallelMove>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*const ParallelMove, ParallelMove>);

rt::forward!(*const ChangeOp as PrintTo<*const ChangeOp>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*const ChangeOp, ChangeOp>);

rt::forward!(*const ComparisonOp as PrintTo<*const ComparisonOp>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*const ComparisonOp, ComparisonOp>);

rt::forward!(*const ConstantOp as PrintTo<*const ConstantOp>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*const ConstantOp, ConstantOp>);

rt::forward!(*const LoadOp as PrintTo<*const LoadOp>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*const LoadOp, LoadOp>);

rt::forward!(*const ReturnOp as PrintTo<*const ReturnOp>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*const ReturnOp, ReturnOp>);

rt::forward!(*const SelectOp as PrintTo<*const SelectOp>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*const SelectOp, SelectOp>);

rt::forward!(*const ShiftOp as PrintTo<*const ShiftOp>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*const ShiftOp, ShiftOp>);

rt::forward!(*const StructGetOp as PrintTo<*const StructGetOp>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*const StructGetOp, StructGetOp>);

rt::forward!(*mut BasePage as PrintTo<*mut BasePage>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut BasePage, BasePage>);

rt::forward!(*mut BaseSpace as PrintTo<*mut BaseSpace>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut BaseSpace, BaseSpace>);

rt::forward!(*mut HeapBase as PrintTo<*mut HeapBase>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut HeapBase, HeapBase>);

rt::forward!(*mut HeapObjectHeader as PrintTo<*mut HeapObjectHeader>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut HeapObjectHeader, HeapObjectHeader>);

rt::forward!(*mut LargePage as PrintTo<*mut LargePage>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut LargePage, LargePage>);

rt::forward!(*mut NormalPage as PrintTo<*mut NormalPage>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut NormalPage, NormalPage>);

rt::forward!(*mut PageMemoryRegion as PrintTo<*mut PageMemoryRegion>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut PageMemoryRegion, PageMemoryRegion>);

rt::forward!(*mut RawHeap as PrintTo<*mut RawHeap>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut RawHeap, RawHeap>);

rt::forward!(*mut i32 as PrintTo<*mut i32>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut i32, i32>);

rt::forward!(*mut string as PrintTo<*mut string>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut string, string>);

rt::forward!(*mut usize as PrintTo<*mut usize>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut usize, usize>);

rt::forward!(*mut Isolate as PrintTo<*mut Isolate>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut Isolate, Isolate>);

rt::forward!(*mut Task as PrintTo<*mut Task>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut Task, Task>);

rt::forward!(*mut AtomicValue<*mut rt::c_void> as PrintTo<*mut AtomicValue<*mut rt::c_void>>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut AtomicValue<*mut rt::c_void>, AtomicValue<*mut rt::c_void>>);

rt::forward!(*mut BitVector as PrintTo<*mut BitVector>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut BitVector, BitVector>);

rt::forward!(*mut HeapEntry as PrintTo<*mut HeapEntry>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut HeapEntry, HeapEntry>);

rt::forward!(*mut HeapSnapshot as PrintTo<*mut HeapSnapshot>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut HeapSnapshot, HeapSnapshot>);

rt::forward!(*mut large_page::LargePage as PrintTo<*mut large_page::LargePage>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut large_page::LargePage, large_page::LargePage>);

rt::forward!(*mut MemoryChunk as PrintTo<*mut MemoryChunk>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut MemoryChunk, MemoryChunk>);

rt::forward!(*mut MicrotaskQueue as PrintTo<*mut MicrotaskQueue>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut MicrotaskQueue, MicrotaskQueue>);

rt::forward!(*mut MutablePage as PrintTo<*mut MutablePage>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut MutablePage, MutablePage>);

rt::forward!(*mut normal_page::NormalPage as PrintTo<*mut normal_page::NormalPage>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut normal_page::NormalPage, normal_page::NormalPage>);

rt::forward!(*mut OldLargeObjectSpace as PrintTo<*mut OldLargeObjectSpace>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut OldLargeObjectSpace, OldLargeObjectSpace>);

rt::forward!(*mut OldSpace as PrintTo<*mut OldSpace>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut OldSpace, OldSpace>);

rt::forward!(*mut BasicBlock as PrintTo<*mut BasicBlock>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut BasicBlock, BasicBlock>);

rt::forward!(*mut CallDescriptor as PrintTo<*mut CallDescriptor>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut CallDescriptor, CallDescriptor>);

rt::forward!(*mut LiveRange as PrintTo<*mut LiveRange>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut LiveRange, LiveRange>);

rt::forward!(*mut LoopTreeLoop as PrintTo<*mut LoopTreeLoop>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut LoopTreeLoop, LoopTreeLoop>);

rt::forward!(*mut Node as PrintTo<*mut Node>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut Node, Node>);

rt::forward!(*mut Operation as PrintTo<*mut Operation>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut Operation, Operation>);

rt::forward!(*mut AllocationBlock as PrintTo<*mut AllocationBlock>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut AllocationBlock, AllocationBlock>);

rt::forward!(*mut maglev_basic_block::BasicBlock as PrintTo<*mut maglev_basic_block::BasicBlock>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut maglev_basic_block::BasicBlock, maglev_basic_block::BasicBlock>);

rt::forward!(*mut Float64Add as PrintTo<*mut Float64Add>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut Float64Add, Float64Add>);

rt::forward!(*mut LoadDataViewByteLength as PrintTo<*mut LoadDataViewByteLength>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut LoadDataViewByteLength, LoadDataViewByteLength>);

rt::forward!(*mut regexp_nodes::Node as PrintTo<*mut regexp_nodes::Node>: print_to(value: Self, os: *mut ostream) = print_to_ptr::<*mut regexp_nodes::Node, regexp_nodes::Node>);

impl<T: Copy, U: Copy, V: Copy> PrintTo<BasicMember<T, U, V>> for *const BasicMember<T, U, V> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to_2::<BasicMember<T, U, V>, T>(value, os) }
}

impl<T: Copy, const N: usize> PrintTo<array<T, N>> for *const array<T, N>
where
    T: PrintToWithT,
{
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) {
        print_to::<*const array<T, N>, ContainerPrinter, array<T, N>, T>(value, os)
    }
}

rt::forward!(AddressRegion as PrintTo<AddressRegion>: print_to(value: Self, os: *mut ostream) = print_to::<AddressRegion, StreamPrinter, AddressRegion, ()>);

rt::forward!(SharedFlag as PrintTo<SharedFlag>: print_to(value: Self, os: *mut ostream) = print_to::<SharedFlag, StreamPrinter, SharedFlag, ()>);

rt::forward!(*const Time as PrintTo<Time>: print_to(value: Self, os: *mut ostream) = print_to::<*const Time, StreamPrinter, Time, ()>);

rt::forward!(AllocationSpace as PrintTo<AllocationSpace>: print_to(value: Self, os: *mut ostream) = print_to::<AllocationSpace, StreamPrinter, AllocationSpace, ()>);

impl<T: Copy> PrintTo<u8> for T
where
    *mut ostream: PrintOpcode<Self>,
{
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to::<T, StreamPrinter, u8, ()>(value, os) }
}

rt::forward!(BranchHint as PrintTo<BranchHint>: print_to(value: Self, os: *mut ostream) = print_to::<BranchHint, StreamPrinter, BranchHint, ()>);

rt::forward!(ElementsKind as PrintTo<ElementsKind>: print_to(value: Self, os: *mut ostream) = print_to::<ElementsKind, StreamPrinter, ElementsKind, ()>);

rt::forward!(ExtendedMapKind as PrintTo<ExtendedMapKind>: print_to(value: Self, os: *mut ostream) = print_to::<ExtendedMapKind, StreamPrinter, ExtendedMapKind, ()>);

rt::forward!(ExternalReference as PrintTo<ExternalReference>: print_to(value: Self, os: *mut ostream) = print_to::<ExternalReference, StreamPrinter, ExternalReference, ()>);

rt::forward!(FunctionSyntaxKind as PrintTo<FunctionSyntaxKind>: print_to(value: Self, os: *mut ostream) = print_to::<FunctionSyntaxKind, StreamPrinter, FunctionSyntaxKind, ()>);

rt::forward!(InstanceType as PrintTo<InstanceType>: print_to(value: Self, os: *mut ostream) = print_to::<InstanceType, StreamPrinter, InstanceType, ()>);

rt::forward!(LanguageMode as PrintTo<LanguageMode>: print_to(value: Self, os: *mut ostream) = print_to::<LanguageMode, StreamPrinter, LanguageMode, ()>);

rt::forward!(MachineRepresentation as PrintTo<MachineRepresentation>: print_to(value: Self, os: *mut ostream) = print_to::<MachineRepresentation, StreamPrinter, MachineRepresentation, ()>);

rt::forward!(MachineType as PrintTo<MachineType>: print_to(value: Self, os: *mut ostream) = print_to::<MachineType, StreamPrinter, MachineType, ()>);

rt::forward!(FunctionId as PrintTo<FunctionId>: print_to(value: Self, os: *mut ostream) = print_to::<FunctionId, StreamPrinter, FunctionId, ()>);

rt::forward!(ScopeType as PrintTo<ScopeType>: print_to(value: Self, os: *mut ostream) = print_to::<ScopeType, StreamPrinter, ScopeType, ()>);

rt::forward!(VariableAllocationInfo as PrintTo<VariableAllocationInfo>: print_to(value: Self, os: *mut ostream) = print_to::<VariableAllocationInfo, StreamPrinter, VariableAllocationInfo, ()>);

rt::forward!(*const AddressingMode as PrintTo<AddressingMode>: print_to(value: Self, os: *mut ostream) = print_to::<*const AddressingMode, StreamPrinter, AddressingMode, ()>);

rt::forward!(*const ArchOpcode as PrintTo<ArchOpcode>: print_to(value: Self, os: *mut ostream) = print_to::<*const ArchOpcode, StreamPrinter, ArchOpcode, ()>);

rt::forward!(*const ElementAccess as PrintTo<ElementAccess>: print_to(value: Self, os: *mut ostream) = print_to::<*const ElementAccess, StreamPrinter, ElementAccess, ()>);

rt::forward!(*const FieldAccess as PrintTo<FieldAccess>: print_to(value: Self, os: *mut ostream) = print_to::<*const FieldAccess, StreamPrinter, FieldAccess, ()>);

rt::forward!(*const FlagsCondition as PrintTo<FlagsCondition>: print_to(value: Self, os: *mut ostream) = print_to::<*const FlagsCondition, StreamPrinter, FlagsCondition, ()>);

rt::forward!(*const FlagsMode as PrintTo<FlagsMode>: print_to(value: Self, os: *mut ostream) = print_to::<*const FlagsMode, StreamPrinter, FlagsMode, ()>);

rt::forward!(*const FrameStateInfo as PrintTo<FrameStateInfo>: print_to(value: Self, os: *mut ostream) = print_to::<*const FrameStateInfo, StreamPrinter, FrameStateInfo, ()>);

rt::forward!(*const IfValueParameters as PrintTo<IfValueParameters>: print_to(value: Self, os: *mut ostream) = print_to::<*const IfValueParameters, StreamPrinter, IfValueParameters, ()>);

rt::forward!(IrOpcodeValue as PrintTo<IrOpcodeValue>: print_to(value: Self, os: *mut ostream) = print_to::<IrOpcodeValue, StreamPrinter, IrOpcodeValue, ()>);

rt::forward!(NumberOperationHint as PrintTo<NumberOperationHint>: print_to(value: Self, os: *mut ostream) = print_to::<NumberOperationHint, StreamPrinter, NumberOperationHint, ()>);

rt::forward!(StoreRepresentation as PrintTo<StoreRepresentation>: print_to(value: Self, os: *mut ostream) = print_to::<StoreRepresentation, StreamPrinter, StoreRepresentation, ()>);

rt::forward!(*const WasmTypeCheckConfig as PrintTo<WasmTypeCheckConfig>: print_to(value: Self, os: *mut ostream) = print_to::<*const WasmTypeCheckConfig, StreamPrinter, WasmTypeCheckConfig, ()>);

rt::forward!(WriteBarrierKind as PrintTo<WriteBarrierKind>: print_to(value: Self, os: *mut ostream) = print_to::<WriteBarrierKind, StreamPrinter, WriteBarrierKind, ()>);

rt::forward!(BlockIndex as PrintTo<BlockIndex>: print_to(value: Self, os: *mut ostream) = print_to::<BlockIndex, StreamPrinter, BlockIndex, ()>);

rt::forward!(ComparisonOpKind as PrintTo<ComparisonOpKind>: print_to(value: Self, os: *mut ostream) = print_to::<ComparisonOpKind, StreamPrinter, ComparisonOpKind, ()>);

rt::forward!(MemoryRepresentation as PrintTo<MemoryRepresentation>: print_to(value: Self, os: *mut ostream) = print_to::<MemoryRepresentation, StreamPrinter, MemoryRepresentation, ()>);

rt::forward!(OpIndex as PrintTo<OpIndex>: print_to(value: Self, os: *mut ostream) = print_to::<OpIndex, StreamPrinter, OpIndex, ()>);

rt::forward!(*const Type as PrintTo<Type>: print_to(value: Self, os: *mut ostream) = print_to::<*const Type, StreamPrinter, Type, ()>);

rt::forward!(*const Bytecode as PrintTo<Bytecode>: print_to(value: Self, os: *mut ostream) = print_to::<*const Bytecode, StreamPrinter, Bytecode, ()>);

rt::forward!(AddressType as PrintTo<AddressType>: print_to(value: Self, os: *mut ostream) = print_to::<AddressType, StreamPrinter, AddressType, ()>);

rt::forward!(LiftoffRegList as PrintTo<LiftoffRegList>: print_to(value: Self, os: *mut ostream) = print_to::<LiftoffRegList, StreamPrinter, LiftoffRegList, ()>);

rt::forward!(ValueType as PrintTo<ValueType>: print_to(value: Self, os: *mut ostream) = print_to::<ValueType, StreamPrinter, ValueType, ()>);

impl<T: Copy> PrintTo<StrongAlias<T, u32>> for *const StrongAlias<T, u32> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to_6::<StrongAlias<T, u32>, T, u32>(value, os) }
}

rt::forward!(*const SetI32Allocator as PrintTo<SetI32Allocator>: print_to(value: Self, os: *mut ostream) = print_to_set::<i32, __tree_node_2<i32>>);

rt::forward!(*const SetUsizeAllocator as PrintTo<SetUsizeAllocator>: print_to(value: Self, os: *mut ostream) = print_to_set::<usize, __tree_node<usize, usize>>);

rt::forward!(*const vector<i32, allocator<i32>> as PrintTo<vector<i32, allocator<i32>>>: print_to(value: Self, os: *mut ostream) = print_to_vector_2::<i32>);

rt::forward!(*const vector<u32, allocator<u32>> as PrintTo<vector<u32, allocator<u32>>>: print_to(value: Self, os: *mut ostream) = print_to_vector_2::<u32>);

rt::forward!(*const vector<u16, allocator<u16>> as PrintTo<vector<u16, allocator<u16>>>: print_to(value: Self, os: *mut ostream) = print_to_vector_2::<u16>);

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

impl<T: Copy> PrintTo<ZoneVector<*mut T>> for *const ZoneVector<*mut T>
where
    *mut T: PrintTo<*mut T>,
{
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to_7::<ZoneVector<*mut T>, T>(value, os) }
}

rt::forward!(*const BasicBlock as PrintTo<BasicBlock>: print_to(value: Self, os: *mut ostream) = print_to_7::<BasicBlock, Node>);

rt::forward!(*const DeoptimizeParameters as PrintTo<DeoptimizeParameters>: print_to(value: Self, os: *mut ostream) = print_to_8::<DeoptimizeParameters>);

impl<const N: usize> PrintTo<FloatType<N>> for *const FloatType<N> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to_4::<FloatType<N>>(value, os) }
}

impl<const N: usize> PrintTo<WordType<N>> for *const WordType<N> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to_4::<WordType<N>>(value, os) }
}

impl PrintTo<u32> for u32 {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to_14(value, os) }
}

rt::forward!(*const u32 as PrintTo<u32>: print_to(value: Self, os: *mut ostream) = print_to_9::<u32>);

rt::forward!(*const usize as PrintTo<usize>: print_to(value: Self, os: *mut ostream) = print_to_9::<usize>);

rt::forward!(bool as PrintToWithT: print_to(x: Self, os: *mut ostream) = print_to_bool);

pub unsafe fn print_smart_pointer<T: Copy, U: Copy>(ptr: *const unique_ptr<T, U>, os: *mut ostream, p3: i32) {
    if eq_unique_ptr::<T, U>(*ptr, std::ptr::null_mut::<rt::c_void>()) {
        print_str(os, c"(nullptr)".as_ptr());
    } else {
        print_str(
            ostream::shl_void(print_str(os, c"(ptr = ".as_ptr()), (*ptr).get() as *const rt::c_void),
            c", value = ".as_ptr(),
        );
        UniversalPrinter::<T>::print_2((*ptr).deref(), os);
        print_str(os, c")".as_ptr());
    }
}

pub unsafe fn print_tuple_to_tuple_1_2<T: Copy, U: Copy>(t: *const T, p2: integral_constant<usize>, os: *mut ostream)
where
    *const T: GetOperation<*const U, U>,
{
    UniversalPrinter::<U>::print_2(<*const T as GetOperation<*const U, U>>::get(t), os);
}

pub unsafe fn print_tuple_to_ptr<T: Copy>(t: *const tuple_1_2<*mut T>, p2: integral_constant<usize>, os: *mut ostream)
where
    *mut T: PrintTo<*mut T>,
{
    UniversalPrinter::<*mut T>::print_3::<*mut T>(*get_copy_tuple_7::<T>(t), os);
}

pub unsafe fn print_tuple_to_value_type_1<T: Copy, U: Copy, V: Copy>(
    t: *const tuple<T, U, V>,
    p2: integral_constant<usize>,
    os: *mut ostream,
) where
    T: PrintTo<T>,
{
    UniversalPrinter::<T>::print_3::<T>(*get_copy_0_tuple::<T, U, V>(t), os);
}

impl<T: Copy> PrintTupleTo<1, (), ()> for *const tuple_1_2<*mut T>
where
    *mut T: PrintTo<*mut T>,
{
    #[inline(always)]
    unsafe fn print_tuple_to(t: Self, p2: integral_constant<usize>, os: *mut ostream) {
        print_tuple_to_ptr::<T>(t, p2, os)
    }
}

impl<T: Copy> PrintToWithT for *const tuple_1_2<*mut T>
where
    *mut T: PrintTo<*mut T>,
{
    #[inline(always)]
    unsafe fn print_to(t: Self, os: *mut ostream) { print_to_tuple::<tuple_1_2<*mut T>, 1, (), ()>(t, os) }
}

/// Overload for std::pair.
pub unsafe fn print_to_pair_i32(value: *const pair<i32, i32>, os: *mut ostream) {
    print_i8(os, b'(' as i8);
    // We cannot use universal_print(value.first, os) here, as T1 may be
    // a reference type.  The same for printing value.second.
    UniversalPrinter::<i32>::print((*value).first, os);
    print_str(os, c", ".as_ptr());
    UniversalPrinter::<i32>::print((*value).second, os);
    print_i8(os, b')' as i8);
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
    UniversalPrinter::<i32>::print((*value).second, os);
    print_i8(os, b')' as i8);
}

/// Implements printing a non-reference type T by letting the compiler
/// pick the right overload of PrintTo() for T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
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
    pub unsafe fn print_2(value: *const T, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_10::<T>(value, os);
    }

    #[inline]
    pub unsafe fn print_tuple<U: Copy>(value: U, os: *mut ostream)
    where
        U: PrintToWithT,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        <U as PrintToWithT>::print_to(value, os);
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
        print_to_11::<T>(value, os);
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
    pub unsafe fn print_5<U: Copy, V: Copy>(value: U, os: *mut ostream)
    where
        *mut ostream: PrintArrayType<U, V>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_12::<U, V>(value, os);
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

pub trait PrintToWithT: Sized {
    unsafe fn print_to(t: Self, os: *mut ostream);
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
    pub _of: std::marker::PhantomData<T>,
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
    pub unsafe fn print<U: Copy, V: Copy>(value: U, os: *mut ostream)
    where
        V: Print<U>,
    {
        universal_print_2::<U, V>(value, os);
    }

    #[inline]
    pub unsafe fn print_5(value: *const T, os: *mut ostream) { universal_print_4::<T>(value, os); }

    #[inline]
    pub unsafe fn print_tuple<U: Copy>(value: U, os: *mut ostream)
    where
        U: PrintToWithT,
    {
        universal_print_tuple::<U, T>(value, os);
    }

    #[inline]
    pub unsafe fn print_2(value: T, os: *mut ostream)
    where
        ostream: Shl<T>,
    {
        universal_print::<T>(value, os);
    }

    #[inline]
    pub unsafe fn print_6<U: Copy, V: Copy>(value: *const T, os: *mut ostream)
    where
        *const T: PrintToWithPtr<U, V>,
    {
        universal_print_3::<T, U, V>(value, os);
    }

    #[inline]
    pub unsafe fn print_3<U: Copy, V: Copy>(value: U, os: *mut ostream)
    where
        *mut ostream: PrintArrayType<U, V>,
    {
        universal_print_5::<U, T, V>(value, os);
    }
}

impl<T: Copy> UniversalTersePrinter<optional<T>> {
    #[inline]
    pub unsafe fn print_optional(value: *const optional<T>, os: *mut ostream)
    where
        ostream: Shl<T>,
    {
        universal_print_optional::<T>(value, os);
    }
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

pub unsafe fn universal_terse_print_f32<T: Copy>(value: T, os: *mut ostream)
where
    T: PrintToWithT,
{
    UniversalTersePrinter::<T>::print_tuple::<T>(value, os);
}

/// Prints a value using the type inferred by the compiler.  The
/// difference between this and UniversalTersePrint() is that for a
/// (const) char pointer, this prints both the pointer and the
/// NUL-terminated string.
pub unsafe fn universal_print_2<T: Copy, U: Copy>(value: T, os: *mut ostream)
where
    U: Print<T>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    <U as Print<T>>::print(value, os);
}

pub unsafe fn universal_print_4<T: Copy>(value: *const T, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::<T>::print_2(value, os);
}

pub unsafe fn universal_print_tuple<T: Copy, T_2: Copy>(value: T, os: *mut ostream)
where
    T: PrintToWithT,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::<T_2>::print_tuple::<T>(value, os);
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

pub unsafe fn universal_print_5<T: Copy, T_2: Copy, U: Copy>(value: T, os: *mut ostream)
where
    *mut ostream: PrintArrayType<T, U>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::<T_2>::print_5::<T, U>(value, os);
}

pub unsafe fn universal_print_fn<T: Copy>(value: Option<T>, os: *mut ostream)
where
    FunctionPointerPrinter: PrintValue<T>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::<Option<T>>::print_fn(value, os);
}

pub unsafe fn print_to_string_ptr<T: Copy, U: Copy, V: Copy>(ret: *mut string, value: *const T)
where
    U: Print_2<T, V>,
{
    rt::object!(ss = stringstream::construct());
    <U as Print_2<T, V>>::print(*value, (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream);
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_4<T: Copy>(ret: *mut string, value: *const T) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::<T>::print_5(value, (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream);
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_smi<T: Copy>(ret: *mut string, value: *const T)
where
    T: PrintToWithT,
{
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::<T>::print_tuple::<T>(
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
    UniversalTersePrinter::<T>::print::<*const T, U>(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_2<T: Copy>(ret: *mut string, value: *const T)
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

pub unsafe fn print_to_string_tuple<T: Copy>(ret: *mut string, value: *const T)
where
    *const T: PrintToWithT,
{
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::<T>::print_tuple::<*const T>(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_6<T: Copy, U: Copy>(ret: *mut string, value: *const T)
where
    *mut ostream: PrintArrayType<*const T, U>,
{
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::<T>::print_3::<*const T, U>(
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
