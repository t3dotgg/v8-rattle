// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/access.h, third_party/libc++/src/include/__iterator/advance.h, third_party/libc++/src/include/__iterator/back_insert_iterator.h, third_party/libc++/src/include/__iterator/data.h, third_party/libc++/src/include/__iterator/distance.h, third_party/libc++/src/include/__iterator/erase_if_container.h, third_party/libc++/src/include/__iterator/insert_iterator.h, third_party/libc++/src/include/__iterator/istreambuf_iterator.h, third_party/libc++/src/include/__iterator/iter_move.h, third_party/libc++/src/include/__iterator/iter_swap.h, third_party/libc++/src/include/__iterator/iterator_traits.h, third_party/libc++/src/include/__iterator/move_iterator.h, third_party/libc++/src/include/__iterator/next.h, third_party/libc++/src/include/__iterator/ostreambuf_iterator.h, third_party/libc++/src/include/__iterator/prev.h, third_party/libc++/src/include/__iterator/reverse_access.h, third_party/libc++/src/include/__iterator/reverse_iterator.h, third_party/libc++/src/include/__iterator/size.h, third_party/libc++/src/include/__iterator/wrap_iter.h

use crate::copies::lib::istream::istream;
use crate::include::v8_maybe::{Destroy, New};
use crate::include::v8_platform::Task;
use crate::lib::{algorithm, format, split_buffer};
use crate::lib::absl::types::internal::span::Data;
use crate::lib::algorithm::{CallWithFirst, __in_out_result};
use crate::lib::array::{array, array_0};
use crate::lib::compare::strong_ordering;
use crate::lib::deque::__deque_iterator;
use crate::lib::format::Cmp;
use crate::lib::hash_table::{__hash_const_iterator, __hash_node};
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::ios;
use crate::lib::list::__list_iterator;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::ostream::ostream;
use crate::lib::span::span;
use crate::lib::split_buffer::__split_buffer;
use crate::lib::streambuf::streambuf;
use crate::lib::string::{BasicStringShortI8, CharTraitsI8, basic_string, string};
use crate::lib::string_view::string_view;
use crate::lib::tree::{__tree_const_iterator, __tree_node, __tree_node_2, ne_tree_const_iterator};
use crate::lib::type_traits::CallWithSeed;
use crate::lib::unordered_set::UnorderedSetString;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::{hashing, small_map, small_vector, unique_array};
use crate::src::base::iterator::{Dec, DerefPtrIterator, iterator_range};
use crate::src::base::logging::{EqString, NeWithX};
use crate::src::base::small_map::Inc_2;
use crate::src::handles::handles::Handle;
use crate::src::maglev::maglev_known_node_aspects::{Begin, End};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Inc;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::Size;
#[cfg(feature = "testing")]
use crate::lib::variant::UnionWasmValuePrintSymbol;
#[cfg(feature = "testing")]
use crate::test_::common::wasm::fuzzer_common::PrintSymbol;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::ParameterizedTestSuiteInfoTestInfo;
#[cfg(feature = "unittests")]
use crate::src::maglev::maglev_kna_map::KnaMap_2;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::backend::turboshaft_instruction_selector_unittest::TurboshaftInstructionSelectorTestWithParam;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::base::small_vector_unittest::NonTrivial;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::iterator::{begin_string_view, begin_u8, end_string_view, end_u8, size_i32};
#[cfg(feature = "unittests")]
use crate::test_::unittests::maglev::maglev_kna_map_unittest::KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_5;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::Isolate;
#[cfg(feature = "v8")]
use crate::include::v8_primitive::String;
#[cfg(feature = "v8")]
use crate::include::v8_profiler::EmbedderGraph;
#[cfg(feature = "v8")]
use crate::lib::concepts::SWAP;
#[cfg(feature = "v8")]
use crate::lib::map::MapConstIteratorPageMemoryRegion;
#[cfg(feature = "v8")]
use crate::lib::ranges::{eq_iterator, transform_view_iterator};
#[cfg(feature = "v8")]
use crate::lib::set::SetHeapObjectHeader;
#[cfg(feature = "v8")]
use crate::lib::utility::PairDefaultForegroundTaskRunnerNestability;
#[cfg(feature = "v8")]
use crate::src::base::small_vector::SmallVectorZoneAllocator;
#[cfg(feature = "v8")]
use crate::src::base::vector::{ConstVector, Vector};
#[cfg(feature = "v8")]
use crate::src::codegen::handler_table::LookupReturnIterator;
#[cfg(feature = "v8")]
use crate::src::codegen::reglist_base::{RegListBase, RegListBaseReverseIterator};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::simd_shuffle::CanonicalShuffle;
#[cfg(feature = "v8")]
use crate::src::compiler::bytecode_analysis::LoopInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::OperationIterator;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::LogEntry;
#[cfg(feature = "v8")]
use crate::src::copies::lib::iterator;
#[cfg(feature = "v8")]
use crate::src::copies::lib::iterator::{data_string_view, rbegin_register_repeat_iterator, rend_register_repeat_iterator};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_assembler::RepeatIterator;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::Input;
#[cfg(feature = "v8")]
use crate::src::objects::abstract_code::AbstractCode;
#[cfg(feature = "v8")]
use crate::src::objects::contexts::NativeContext;
#[cfg(feature = "v8")]
use crate::src::objects::module::{InState2, ModuleStatus};
#[cfg(feature = "v8")]
use crate::src::objects::objects::Object;
#[cfg(feature = "v8")]
use crate::src::objects::shared_function_info::SharedFunctionInfo;
#[cfg(feature = "v8")]
use crate::src::objects::source_text_module::SourceTextModule;
#[cfg(feature = "v8")]
use crate::src::objects::struct_::AccessorPair;
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::CpuProfile;
#[cfg(feature = "v8")]
use crate::src::sandbox::segmented_table::{SegmentedTableSegment, WriteIterator};
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::SmallZoneVector;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::btree::btree_iterator_2;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::NewWithZone;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::map;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::algorithm::Assign;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::array::{array_0_2, array_0_3};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::map::{MapI32I32Allocator, MapIteratorI32I32};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::shared_ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tree::TreeNodeI32I32ValueType;
#[cfg(not(feature = "libv8.so"))]
use crate::src::handles::handles::DirectHandle;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_script::Module;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::bit_reference::__bit_iterator;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::variant::{UnionGenericKind, __traits_2, variant_2};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::machine_type::MachineType;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::x64::register_x64::Register;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::snapshot_table::{NoKeyData, SnapshotTableEntryNoKeyData};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::lib::vector::VectorBool;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::value_type::GenericKind;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_value::WasmValue;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;

#[inline]
pub unsafe fn begin_const<_Tp: Copy, const NP: usize>(__array: *const [_Tp; NP]) -> *const _Tp { __array as *const _Tp }

#[inline]
pub unsafe fn begin<_Tp: Copy, const NP: usize>(__array: *mut [_Tp; NP]) -> *mut _Tp { __array as *mut _Tp }

#[inline]
pub unsafe fn end_const<_Tp: Copy, const NP: usize>(__array: *const [_Tp; NP]) -> *const _Tp {
    (__array as *const _Tp).add(NP)
}

#[inline]
pub unsafe fn end<_Tp: Copy, const NP: usize>(__array: *mut [_Tp; NP]) -> *mut _Tp { (__array as *mut _Tp).add(NP) }

#[inline]
pub unsafe fn begin_mut_u8<T: Copy>(__c: span<u8, T>) -> __wrap_iter<T> {
    // --------
    __c.begin()
}

#[inline]
pub unsafe fn begin_mut<_Cp: Copy, T: Copy>(__c: *mut _Cp) -> T
where
    _Cp: Begin<*mut _Cp, T>,
{
    // --------
    <_Cp as Begin<*mut _Cp, T>>::begin(__c)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn begin_mut_vector<T: Copy>(__c: ConstVector<T>) -> *const T {
    // --------
    __c.begin()
}

#[inline]
pub unsafe fn begin_mut_iterator_range<T: Copy>(__c: *mut iterator_range<T>) -> T {
    // --------
    iterator_range::<T>::begin_2(__c)
}

#[cfg(feature = "v8")]
impl<T: Copy> hashing::Begin<T> for ConstVector<T> {
    #[inline(always)]
    unsafe fn begin(__c: Self) -> *const T { begin_mut_vector::<T>(__c) }
}

#[cfg(feature = "v8")]
rt::forward!(iterator_range<*const bool> as hashing::Begin<bool>: begin(__c: Self) -> *const bool = iterator::begin);

#[inline]
pub unsafe fn begin_2<_Cp: Copy, T: Copy>(__c: *const _Cp) -> T
where
    _Cp: Begin<*const _Cp, T>,
{
    // --------
    <_Cp as Begin<*const _Cp, T>>::begin(__c)
}

#[inline]
pub unsafe fn begin_initializer_list<T: Copy>(__c: initializer_list<T>) -> *const T {
    // --------
    __c.begin()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn begin_vector<T: Copy>(__c: ConstVector<T>) -> *const T {
    // --------
    __c.begin()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn begin_vector_2<T: Copy>(__c: Vector<T>) -> *mut T {
    // --------
    __c.begin()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn begin_small_zone_vector<T: Copy, const N: usize>(__c: *const SmallZoneVector<T, N>) -> *const T {
    // --------
    SmallVectorZoneAllocator::<T, N>::begin(__c as *const SmallVectorZoneAllocator<T, N>)
}

impl<T: Copy, _Cp: Copy> small_vector::Begin<T, _Cp> for *const _Cp
where
    _Cp: Begin<Self, T>,
{
    #[inline(always)]
    unsafe fn begin(__c: Self) -> T { begin_2::<_Cp, T>(__c) }
}

#[cfg(feature = "unittests")]
rt::forward!(array_0<u8, 1> as small_vector::Begin<__wrap_iter<*const u8>, array_0<u8, 1>>: begin(__c: Self) -> __wrap_iter<*const u8> = begin_u8);

impl<T: Copy> small_vector::Begin<*const T, initializer_list<T>> for initializer_list<T> {
    #[inline(always)]
    unsafe fn begin(__c: Self) -> *const T { begin_initializer_list::<T>(__c) }
}

#[cfg(feature = "unittests")]
rt::forward!(string_view as small_vector::Begin<__wrap_iter<*const i8>, string_view>: begin(__c: Self) -> __wrap_iter<*const i8> = begin_string_view);

#[cfg(feature = "v8")]
impl<T: Copy> small_vector::Begin<*const T, ConstVector<T>> for ConstVector<T> {
    #[inline(always)]
    unsafe fn begin(__c: Self) -> *const T { begin_vector::<T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> small_vector::Begin<*mut T, Vector<T>> for Vector<T> {
    #[inline(always)]
    unsafe fn begin(__c: Self) -> *mut T { begin_vector_2::<T>(__c) }
}

#[inline]
pub unsafe fn end_mut<_Cp: Copy, T: Copy>(__c: *mut _Cp) -> T
where
    _Cp: End<*mut _Cp, T>,
{
    // --------
    <_Cp as End<*mut _Cp, T>>::end(__c)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn end_mut_vector<T: Copy>(__c: ConstVector<T>) -> *const T {
    // --------
    __c.end()
}

#[inline]
pub unsafe fn end_mut_iterator_range<T: Copy>(__c: *mut iterator_range<T>) -> T {
    // --------
    iterator_range::<T>::end_2(__c)
}

#[cfg(feature = "v8")]
impl<T: Copy> hashing::End<T> for ConstVector<T> {
    #[inline(always)]
    unsafe fn end(__c: Self) -> *const T { end_mut_vector::<T>(__c) }
}

#[cfg(feature = "v8")]
rt::forward!(iterator_range<*const bool> as hashing::End<bool>: end(__c: Self) -> *const bool = iterator::end);

#[inline]
pub unsafe fn end_2<_Cp: Copy, T: Copy>(__c: *const _Cp) -> T
where
    _Cp: End<*const _Cp, T>,
{
    // --------
    <_Cp as End<*const _Cp, T>>::end(__c)
}

#[inline]
pub unsafe fn end_initializer_list<T: Copy>(__c: initializer_list<T>) -> *const T {
    // --------
    __c.end()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn end_vector<T: Copy>(__c: ConstVector<T>) -> *const T {
    // --------
    __c.end()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn end_vector_2<T: Copy>(__c: Vector<T>) -> *mut T {
    // --------
    __c.end()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn end_small_zone_vector<T: Copy, const N: usize>(__c: *const SmallZoneVector<T, N>) -> *const T {
    // --------
    SmallVectorZoneAllocator::<T, N>::end(__c as *const SmallVectorZoneAllocator<T, N>)
}

impl<T: Copy, _Cp: Copy> small_vector::End<T, _Cp> for *const _Cp
where
    _Cp: End<Self, T>,
{
    #[inline(always)]
    unsafe fn end(__c: Self) -> T { end_2::<_Cp, T>(__c) }
}

#[cfg(feature = "unittests")]
rt::forward!(array_0<u8, 1> as small_vector::End<__wrap_iter<*const u8>, array_0<u8, 1>>: end(__c: Self) -> __wrap_iter<*const u8> = end_u8);

impl<T: Copy> small_vector::End<*const T, initializer_list<T>> for initializer_list<T> {
    #[inline(always)]
    unsafe fn end(__c: Self) -> *const T { end_initializer_list::<T>(__c) }
}

#[cfg(feature = "unittests")]
rt::forward!(string_view as small_vector::End<__wrap_iter<*const i8>, string_view>: end(__c: Self) -> __wrap_iter<*const i8> = end_string_view);

#[cfg(feature = "v8")]
impl<T: Copy> small_vector::End<*const T, ConstVector<T>> for ConstVector<T> {
    #[inline(always)]
    unsafe fn end(__c: Self) -> *const T { end_vector::<T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> small_vector::End<*mut T, Vector<T>> for Vector<T> {
    #[inline(always)]
    unsafe fn end(__c: Self) -> *mut T { end_vector_2::<T>(__c) }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn cbegin<T: Copy>(__c: ConstVector<T>) -> *const T { begin_vector::<T>(__c) }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn cend<T: Copy>(__c: ConstVector<T>) -> *const T { end_vector::<T>(__c) }

#[inline]
pub unsafe fn __advance<_InputIter: Copy>(__i: *mut _InputIter, mut __n: isize, p3: input_iterator_tag)
where
    _InputIter: Inc,
{
    while __n > 0 {
        <_InputIter as Inc>::inc(__i);
        __n -= 1;
    }
}

#[inline]
pub unsafe fn __advance_bidirectional_iterator_tag<_BiDirIter: Copy>(
    __i: *mut _BiDirIter,
    mut __n: isize,
    p3: bidirectional_iterator_tag,
) where
    _BiDirIter: small_map::Inc + Dec,
{
    if __n >= 0 {
        while __n > 0 {
            <_BiDirIter as small_map::Inc>::inc(__i);
            __n -= 1;
        }
    } else {
        while __n < 0 {
            <_BiDirIter as Dec>::dec(__i);
            __n += 1;
        }
    }
}

impl<_BiDirIter: Copy> Advance<bidirectional_iterator_tag, 0> for *mut _BiDirIter
where
    _BiDirIter: small_map::Inc + Dec,
{
    #[inline(always)]
    unsafe fn __advance(__i: Self, __n: isize, p3: bidirectional_iterator_tag) {
        __advance_bidirectional_iterator_tag::<_BiDirIter>(__i, __n, p3)
    }
}

pub trait AddAssign<const N: isize>: Sized {
    unsafe fn add_assign(this: *mut Self, __n: isize) -> *mut Self;
}

#[inline]
pub unsafe fn __advance_random_access_iterator_tag<_RandIter: Copy, const N: isize>(
    __i: *mut _RandIter,
    __n: isize,
    p3: random_access_iterator_tag,
) where
    _RandIter: AddAssign<N>,
{
    <_RandIter as AddAssign<N>>::add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_random_access_iterator_tag_ptr<T: Copy>(
    __i: *mut *mut T,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __advance_random_access_iterator_tag_2<T: Copy>(
    __i: *mut *const T,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    *__i = (*__i).offset(__n);
}

impl<_RandIter: Copy, const N: isize> Advance<random_access_iterator_tag, N> for *mut _RandIter
where
    _RandIter: AddAssign<N>,
{
    #[inline(always)]
    unsafe fn __advance(__i: Self, __n: isize, p3: random_access_iterator_tag) {
        __advance_random_access_iterator_tag::<_RandIter, N>(__i, __n, p3)
    }
}

pub trait Advance<T, const N: isize>: Sized {
    unsafe fn __advance(__i: Self, __n: isize, p3: T);
}

#[inline]
pub unsafe fn advance<_InputIter: Copy, T: Copy, const N: isize>(__i: *mut _InputIter, __orig_n: isize)
where
    *mut _InputIter: Advance<T, N>,
{
    let n = __orig_n;
    <*mut _InputIter as Advance<T, N>>::__advance(__i, n, rt::zeroed::<T>());
}

#[inline]
pub unsafe fn advance_ptr<T: Copy>(__i: *mut *mut T, __orig_n: isize) {
    let n = __orig_n;
    __advance_random_access_iterator_tag_ptr::<T>(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_2<T: Copy>(__i: *mut *const T, __orig_n: isize) {
    let n = __orig_n;
    __advance_random_access_iterator_tag_2::<T>(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[cfg(feature = "v8")]
rt::forward!(*mut LookupReturnIterator as algorithm::Advance: advance(__i: Self, __orig_n: isize) = advance::<LookupReturnIterator, random_access_iterator_tag, 0>);
#[cfg(feature = "v8")]
rt::forward!(*mut btree_iterator_2 as algorithm::Advance: advance(__i: Self, __orig_n: isize) = advance::<btree_iterator_2, bidirectional_iterator_tag, 0>);
#[cfg(feature = "v8")]
rt::forward!(*mut __deque_iterator<PairDefaultForegroundTaskRunnerNestability, *mut PairDefaultForegroundTaskRunnerNestability, *mut *mut PairDefaultForegroundTaskRunnerNestability> as algorithm::Advance: advance(__i: Self, __orig_n: isize) = advance::<__deque_iterator<PairDefaultForegroundTaskRunnerNestability, *mut PairDefaultForegroundTaskRunnerNestability, *mut *mut PairDefaultForegroundTaskRunnerNestability>, random_access_iterator_tag, 32>);

impl<T: Copy> algorithm::Advance for *mut __list_iterator<T> {
    #[inline(always)]
    unsafe fn advance(__i: Self, __orig_n: isize) {
        advance::<__list_iterator<T>, bidirectional_iterator_tag, 0>(__i, __orig_n)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut MapConstIteratorPageMemoryRegion as algorithm::Advance: advance(__i: Self, __orig_n: isize) = advance::<MapConstIteratorPageMemoryRegion, bidirectional_iterator_tag, 0>);

impl<T: Copy, U: Copy> algorithm::Advance for *mut __tree_const_iterator<T, *mut U> {
    #[inline(always)]
    unsafe fn advance(__i: Self, __orig_n: isize) {
        advance::<__tree_const_iterator<T, *mut U>, bidirectional_iterator_tag, 0>(__i, __orig_n)
    }
}

impl<T: Copy> algorithm::Advance for *mut __wrap_iter<T>
where
    __wrap_iter<T>: AddAssign<0>,
{
    #[inline(always)]
    unsafe fn advance(__i: Self, __orig_n: isize) {
        advance::<__wrap_iter<T>, random_access_iterator_tag, 0>(__i, __orig_n)
    }
}

impl<T: Copy> algorithm::Advance for *mut move_iterator<__wrap_iter<*mut T>> {
    #[inline(always)]
    unsafe fn advance(__i: Self, __orig_n: isize) {
        advance::<move_iterator<__wrap_iter<*mut T>>, random_access_iterator_tag, 0>(__i, __orig_n)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(*mut reverse_iterator<__wrap_iter<*mut string>> as algorithm::Advance: advance(__i: Self, __orig_n: isize) = advance::<reverse_iterator<__wrap_iter<*mut string>>, random_access_iterator_tag, 0>);

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> algorithm::Advance for *mut WriteIterator<T, N> {
    #[inline(always)]
    unsafe fn advance(__i: Self, __orig_n: isize) {
        advance::<WriteIterator<T, N>, bidirectional_iterator_tag, 0>(__i, __orig_n)
    }
}

impl<T: Copy> algorithm::Advance for *mut *mut T {
    #[inline(always)]
    unsafe fn advance(__i: Self, __orig_n: isize) { advance_ptr::<T>(__i, __orig_n) }
}

impl<T: Copy> algorithm::Advance for *mut *const T {
    #[inline(always)]
    unsafe fn advance(__i: Self, __orig_n: isize) { advance_2::<T>(__i, __orig_n) }
}

// [range.iter.op.advance]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __advance {
    pub _empty: u8,
}

impl __advance {
    /// Preconditions: Either `assignable_from<I&, S> || sized_sentinel_for<S, I>` is modeled, or [i, bound_sentinel)
    /// denotes a range.
    #[inline]
    pub unsafe fn call_ptr<T: Copy>(self, __i: *mut *mut T, __bound_sentinel: *mut T) {
        // If `I` and `S` model `assignable_from<I&, S>`, equivalent to `i = std::move(bound_sentinel)`.
        // Otherwise, if `S` and `I` model `sized_sentinel_for<S, I>`, equivalent to `ranges::advance(i, bound_sentinel -
        // i)`.
        *__i = __bound_sentinel;
    }
}

pub const ADVANCE: __advance = __advance { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct back_insert_iterator<_Container> {
    pub container: *mut _Container,
}

impl<_Container: Copy> back_insert_iterator<_Container> {
    #[inline]
    pub unsafe fn new(__x: *mut _Container) -> Self { Self { container: __x } }

    #[inline]
    pub unsafe fn assign_copy<T: Copy>(this: *mut Self, __value: T) -> *mut Self
    where
        _Container: PushBack<T, 0>,
    {
        <_Container as PushBack<T, 0>>::push_back((*this).container, __value);
        this
    }

    #[inline]
    pub unsafe fn assign_move<T: Copy>(this: *mut Self, __value: T) -> *mut Self
    where
        _Container: PushBack<T, 0>,
    {
        <_Container as PushBack<T, 0>>::push_back((*this).container, __value);
        this
    }

    #[inline]
    pub unsafe fn deref(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn post_inc(this: *mut Self, p1: i32) -> Self { *this }
}

impl<T: Copy> back_insert_iterator<vector<T, allocator<T>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn assign_copy_3(this: *mut Self, __value: T) -> *mut Self
    where
        __split_buffer<T>: rt::Destroy,
    {
        vector::<T, allocator<T>>::push_back_copy_4((*this).container, __value);
        this
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn assign_copy_2(this: *mut Self, __value: T) -> *mut Self
    where
        __split_buffer<T>: rt::Destroy,
    {
        vector::<T, allocator<T>>::push_back_copy((*this).container, __value);
        this
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn assign(this: *mut Self, __value: *mut T) -> *mut Self
    where
        __split_buffer<T>: rt::Destroy,
        T: NewWithZone<*mut T, (), false, (), (), false> + Destroy<(), (), (), 0, 0, 0>,
    {
        vector::<T, allocator<T>>::push_back_move_6((*this).container, __value);
        this
    }
}

pub trait PushBack<T, const N: usize>: Sized {
    unsafe fn push_back(this: *mut Self, __x: T);
}

#[inline]
pub unsafe fn back_inserter<_Container: Copy>(__x: *mut _Container) -> back_insert_iterator<_Container> {
    back_insert_iterator::<_Container>::new(__x)
}

#[inline]
pub unsafe fn data_mut<_Cont: Copy, T: Copy>(__c: *mut _Cont) -> *mut T
where
    _Cont: Data<*mut _Cont, *mut T>,
{
    <_Cont as Data<*mut _Cont, *mut T>>::data(__c)
}

#[inline]
pub unsafe fn data_mut_2<_Cont: Copy, T: Copy>(__c: *mut _Cont) -> T
where
    _Cont: Data<*const _Cont, T>,
{
    <_Cont as Data<*const _Cont, T>>::data(__c)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn data_mut_small_zone_vector<T: Copy, const N: usize>(__c: *mut SmallZoneVector<T, N>) -> *mut T {
    SmallVectorZoneAllocator::<T, N>::data(__c as *mut SmallVectorZoneAllocator<T, N>)
}

#[inline]
pub unsafe fn data_array<T: Copy>(__c: array_0<T, 1>) -> *const T { __c.data() }

#[inline]
pub unsafe fn data<_Cont: Copy, T: Copy>(__c: *const _Cont) -> T
where
    _Cont: Data<*const _Cont, T>,
{
    <_Cont as Data<*const _Cont, T>>::data(__c)
}

#[inline]
pub unsafe fn data_span<T: Copy>(__c: span<T, *const T>) -> *const T { __c.data() }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn data_vector<T: Copy>(__c: ConstVector<T>) -> *const T { __c.data() }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn data_vector_2<T: Copy>(__c: Vector<T>) -> *mut T { __c.data() }

impl<T: Copy> unique_array::Data<*const T, array_0<T, 1>> for array_0<T, 1> {
    #[inline(always)]
    unsafe fn data(__c: Self) -> *const T { data_array::<T>(__c) }
}

impl<T: Copy, _Cont: Copy> unique_array::Data<T, _Cont> for *const _Cont
where
    _Cont: Data<Self, T>,
{
    #[inline(always)]
    unsafe fn data(__c: Self) -> T { data::<_Cont, T>(__c) }
}

impl<T: Copy> unique_array::Data<*const T, span<T, *const T>> for span<T, *const T> {
    #[inline(always)]
    unsafe fn data(__c: Self) -> *const T { data_span::<T>(__c) }
}

#[cfg(feature = "v8")]
rt::forward!(string_view as unique_array::Data<*const i8, string_view>: data(__c: Self) -> *const i8 = data_string_view);

#[cfg(feature = "v8")]
impl<T: Copy> unique_array::Data<*const T, ConstVector<T>> for ConstVector<T> {
    #[inline(always)]
    unsafe fn data(__c: Self) -> *const T { data_vector::<T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> unique_array::Data<*mut T, Vector<T>> for Vector<T> {
    #[inline(always)]
    unsafe fn data(__c: Self) -> *mut T { data_vector_2::<T>(__c) }
}

#[inline]
pub unsafe fn data_const<_Tp: Copy, const SZ: usize>(__array: *const [_Tp; SZ]) -> *const _Tp { __array as *const _Tp }

#[inline]
pub unsafe fn data_2<_Tp: Copy, const SZ: usize>(__array: *mut [_Tp; SZ]) -> *mut _Tp { __array as *mut _Tp }

#[inline]
pub unsafe fn __distance_ptr<T: Copy>(__first: *mut T, __last: *mut T) -> isize { rt::ptr_diff(__last, __first) }

#[inline]
pub unsafe fn __distance_3<T: Copy>(__first: *const T, __last: *const T) -> isize { rt::ptr_diff(__last, __first) }

#[inline]
pub unsafe fn __distance_2<_RandIter: Copy, T: Copy>(__first: _RandIter, __last: _RandIter) -> isize
where
    _RandIter: format::Sub<T>,
{
    <_RandIter as format::Sub<T>>::sub(__last, __first)
}

#[inline]
pub unsafe fn __distance<T: Copy>(__first: move_iterator<T>, __last: move_iterator<T>) -> isize
where
    *const move_iterator<T>: Sub,
{
    <*const move_iterator<T> as Sub>::sub(&raw const __last, &raw const __first)
}

pub trait Sub: Sized {
    unsafe fn sub(__x: Self, __y: Self) -> isize;
}

#[cfg(feature = "v8")]
rt::forward!(LookupReturnIterator as Distance: __distance(__first: Self, __last: Self) -> isize = iterator::__distance);

impl<T: Copy> Distance for *mut T {
    #[inline(always)]
    unsafe fn __distance(__first: Self, __last: Self) -> isize { __distance_ptr::<T>(__first, __last) }
}

impl<T: Copy> Distance for *const T {
    #[inline(always)]
    unsafe fn __distance(__first: Self, __last: Self) -> isize { __distance_3::<T>(__first, __last) }
}

#[cfg(feature = "unittests")]
rt::forward!(__bit_iterator<VectorBool, true> as Distance: __distance(__first: Self, __last: Self) -> isize = crate::test_::unittests::copies::lib::iterator::__distance);
#[cfg(feature = "redline")]
rt::forward!(__deque_iterator<string, *mut string, *mut *mut string> as Distance: __distance(__first: Self, __last: Self) -> isize = crate::experimental::redline::copies::lib::iterator::__distance);

impl<T: Copy> Distance for move_iterator<T>
where
    *const Self: Sub,
{
    #[inline(always)]
    unsafe fn __distance(__first: Self, __last: Self) -> isize { __distance::<T>(__first, __last) }
}

pub trait Ne: Sized {
    unsafe fn ne(a: Self, b: Self) -> bool;
}

#[inline]
pub unsafe fn __distance_4<_InputIter: Copy>(mut __first: _InputIter, __last: _InputIter) -> isize
where
    *const _InputIter: Ne,
    _InputIter: Inc,
{
    let mut r: isize = 0;
    while <*const _InputIter as Ne>::ne(&raw const __first, &raw const __last) {
        r = r.wrapping_add(1);
        <_InputIter as Inc>::inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __distance_5<_InputIter: Copy, T: Copy>(mut __first: _InputIter, __last: _InputIter) -> isize
where
    _InputIter: NeWithX<T> + Inc_2,
{
    let mut r: isize = 0;
    while <_InputIter as NeWithX<T>>::ne(__first, __last) {
        r = r.wrapping_add(1);
        <_InputIter as Inc_2>::inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __distance_tree_const_iterator<T: Copy, U: Copy>(
    mut __first: __tree_const_iterator<T, *mut U>,
    __last: __tree_const_iterator<T, *mut U>,
) -> isize {
    let mut r: isize = 0;
    while ne_tree_const_iterator::<T, U>(__first, __last) {
        r = r.wrapping_add(1);
        __tree_const_iterator::<T, *mut U>::inc(&raw mut __first);
    }
    r
}

pub trait Distance: Sized {
    unsafe fn __distance(__first: Self, __last: Self) -> isize;
}

#[inline]
pub unsafe fn distance<_InputIter: Copy>(__first: _InputIter, __last: _InputIter) -> isize
where
    _InputIter: Distance,
{
    <_InputIter as Distance>::__distance(__first, __last)
}

#[inline]
pub unsafe fn distance_3<_InputIter: Copy>(__first: _InputIter, __last: _InputIter) -> isize
where
    *const _InputIter: Ne,
    _InputIter: Inc,
{
    __distance_4::<_InputIter>(__first, __last)
}

#[inline]
pub unsafe fn distance_4<_InputIter: Copy, T: Copy>(__first: _InputIter, __last: _InputIter) -> isize
where
    _InputIter: NeWithX<T> + Inc_2,
{
    __distance_5::<_InputIter, T>(__first, __last)
}

#[inline]
pub unsafe fn distance_tree_const_iterator<T: Copy, U: Copy>(
    __first: __tree_const_iterator<T, *mut U>,
    __last: __tree_const_iterator<T, *mut U>,
) -> isize {
    __distance_tree_const_iterator::<T, U>(__first, __last)
}

#[inline]
pub unsafe fn distance_2<_InputIter: Copy, T: Copy>(__first: _InputIter, __last: _InputIter) -> isize
where
    _InputIter: format::Sub<T>,
{
    __distance_2::<_InputIter, T>(__first, __last)
}

#[cfg(feature = "v8")]
rt::forward!(LookupReturnIterator as small_vector::Distance: distance(__first: Self, __last: Self) -> isize = distance::<LookupReturnIterator>);

impl<T: Copy> small_vector::Distance for *mut T {
    #[inline(always)]
    unsafe fn distance(__first: Self, __last: Self) -> isize { distance::<*mut T>(__first, __last) }
}

impl<T: Copy> small_vector::Distance for *const T {
    #[inline(always)]
    unsafe fn distance(__first: Self, __last: Self) -> isize { distance::<*const T>(__first, __last) }
}

#[cfg(feature = "unittests")]
rt::forward!(__bit_iterator<VectorBool, true> as small_vector::Distance: distance(__first: Self, __last: Self) -> isize = distance::<__bit_iterator<VectorBool, true>>);
#[cfg(feature = "redline")]
rt::forward!(__deque_iterator<string, *mut string, *mut *mut string> as small_vector::Distance: distance(__first: Self, __last: Self) -> isize = distance::<__deque_iterator<string, *mut string, *mut *mut string>>);

impl<T: Copy> small_vector::Distance for move_iterator<T>
where
    *const Self: Sub,
{
    #[inline(always)]
    unsafe fn distance(__first: Self, __last: Self) -> isize { distance::<move_iterator<T>>(__first, __last) }
}

impl<T: Copy> small_vector::Distance for __wrap_iter<T>
where
    Self: format::Sub<T>,
{
    #[inline(always)]
    unsafe fn distance(__first: Self, __last: Self) -> isize { distance_2::<__wrap_iter<T>, T>(__first, __last) }
}

#[cfg(feature = "torque_base")]
rt::forward!(reverse_iterator<__wrap_iter<*mut string>> as small_vector::Distance: distance(__first: Self, __last: Self) -> isize = distance_2::<reverse_iterator<__wrap_iter<*mut string>>, __wrap_iter<*mut string>>);

// [range.iter.op.distance]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __distance {
    pub _empty: u8,
}

pub const DISTANCE: __distance = __distance { _empty: 0 };

#[cfg(feature = "unittests")]
pub unsafe fn __libcpp_erase_if_container<const N: usize, const M: usize>(
    __c: *mut MapI32I32Allocator,
    __pred: *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_5<KnaMap_2<i32, i32, N, M>>,
) -> usize {
    let old_size = MapI32I32Allocator::size(__c);
    let last = MapI32I32Allocator::end_mut_3(__c);
    let mut iter = MapI32I32Allocator::begin_mut_2(__c);
    while map::ne::<i32, i32, TreeNodeI32I32ValueType>(iter, last) {
        if KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_5::<KnaMap_2<i32, i32, N, M>>::call(
            __pred,
            MapIteratorI32I32::deref(&raw const iter),
        ) {
            iter = MapI32I32Allocator::erase_tree_iterator::<TreeNodeI32I32ValueType>(__c, iter);
        } else {
            MapIteratorI32I32::inc(&raw mut iter);
        }
    }
    old_size.wrapping_sub(MapI32I32Allocator::size(__c))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct insert_iterator<_Container, T = __wrap_iter<*mut basic_string<i8, CharTraitsI8, BasicStringShortI8>>> {
    pub container: *mut _Container,
    pub iter: T,
}

#[cfg(feature = "v8")]
pub type InsertIteratorHeapObjectHeader = insert_iterator<
    SetHeapObjectHeader,
    __tree_const_iterator<*mut HeapObjectHeader, *mut __tree_node<*mut HeapObjectHeader, *mut HeapObjectHeader>>,
>;

pub type InsertIteratorString =
    insert_iterator<UnorderedSetString, __hash_const_iterator<*mut __hash_node<string, string>>>;

impl<_Container: Copy, T: Copy> insert_iterator<_Container, T> {
    #[inline]
    pub unsafe fn new(__x: *mut _Container, __i: T) -> Self { Self { container: __x, iter: __i } }

    #[inline]
    pub unsafe fn deref(this: *mut Self) -> *mut Self { this }
}

#[cfg(feature = "testing")]
rt::forward!(InsertIteratorString as Assign: assign(this: *mut Self, __value: *mut string) -> *mut Self = Self::assign_string);
#[cfg(feature = "testing")]
rt::forward!(insert_iterator<vector<string, allocator<string>>> as Assign: assign(this: *mut Self, __value: *mut string) -> *mut Self = <insert_iterator<vector<string, allocator<string>>>>::assign_string);

#[inline]
pub unsafe fn inserter<_Container: Copy, T: Copy>(__x: *mut _Container, __i: T) -> insert_iterator<_Container, T> {
    insert_iterator::<_Container, T>::new(__x, __i)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct istreambuf_iterator {
    pub __sbuf: *mut streambuf,
}

impl istreambuf_iterator {
    #[inline]
    pub unsafe fn __test_for_eof(this: *const Self) -> bool {
        if !(*(this as *mut Self)).__sbuf.is_null()
            && CharTraitsI8::eq_int_type(streambuf::sgetc((*(this as *mut Self)).__sbuf), CharTraitsI8::eof())
        {
            (*(this as *mut Self)).__sbuf = std::ptr::null_mut::<streambuf>();
        }
        (*(this as *mut Self)).__sbuf.is_null()
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { __sbuf: std::ptr::null_mut::<streambuf>() } }

    #[inline]
    pub unsafe fn from_istream(__s: *mut istream) -> Self {
        Self { __sbuf: ios::rdbuf(rt::virtual_base_const::<istream, ios>(__s, -3)) }
    }

    #[inline]
    pub unsafe fn deref(this: *const Self) -> i8 { streambuf::sgetc((*(this as *mut Self)).__sbuf) as i8 }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        streambuf::sbumpc((*this).__sbuf);
        this
    }

    #[inline]
    pub unsafe fn equal(this: *const Self, __b: *const Self) -> bool {
        Self::__test_for_eof(this) == Self::__test_for_eof(__b)
    }
}

#[inline]
pub unsafe fn eq(__a: *const istreambuf_iterator, __b: *const istreambuf_iterator) -> bool {
    istreambuf_iterator::equal(__a, __b)
}

// [iterator.cust.move]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __fn {
    pub _empty: u8,
}

impl __fn {
    // NOLINTEND(libcpp-robust-against-adl)

    #[inline]
    pub unsafe fn call<T: Copy>(self, __i: *mut T) -> *mut T { __i }

    #[inline]
    pub unsafe fn call_ptr___wrap_iter<T: Copy>(self, __i: __wrap_iter<*mut T>) -> *mut T { __i.deref() }
}

pub const ITER_MOVE: __fn = __fn { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterSwapFn {
    pub _empty: u8,
}

impl IterSwapFn {
    // NOLINTEND(libcpp-robust-against-adl)

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call(self, __x: *mut i32, __y: *mut i32) { SWAP.call_i32(__x, __y); }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_loop_info(self, __x: *mut LoopInfo, __y: *mut LoopInfo) { SWAP.call_loop_info(__x, __y); }
}

pub const ITER_SWAP: IterSwapFn = IterSwapFn { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct input_iterator_tag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct forward_iterator_tag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bidirectional_iterator_tag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct random_access_iterator_tag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator<_Iter> {
    pub __current: _Iter,
}

pub type MoveIteratorTask = move_iterator<__wrap_iter<*mut unique_ptr<Task, default_delete<Task>>>>;

#[cfg(feature = "v8")]
pub type MoveIteratorSourceTextModule = move_iterator<
    *mut *mut Handle<
        InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>,
    >,
>;

impl<_Iter: Copy> move_iterator<_Iter> {
    #[inline]
    pub unsafe fn new(__i: _Iter) -> Self { Self { __current: __i } }

    #[inline]
    pub unsafe fn base(this: *const Self) -> *const _Iter { &raw const (*this).__current }
}

impl<T: Copy> move_iterator<*mut T> {
    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).__current = (*this).__current.add(1);
        this
    }

    #[inline]
    pub unsafe fn deref(this: *const Self) -> *mut T { ITER_MOVE.call::<T>((*this).__current) }
}

impl<T: Copy> move_iterator<__wrap_iter<*mut T>> {
    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        __wrap_iter::<*mut T>::inc(&raw mut (*this).__current);
        this
    }

    #[inline]
    pub unsafe fn deref(this: *const Self) -> *mut T { ITER_MOVE.call_ptr___wrap_iter::<T>((*this).__current) }

    #[inline]
    pub unsafe fn add(self, __n: isize) -> Self { Self::new(self.__current.add(__n)) }

    #[inline]
    pub unsafe fn add_assign(this: *mut Self, __n: isize) -> *mut Self {
        __wrap_iter::<*mut T>::add_assign(&raw mut (*this).__current, __n);
        this
    }
}

impl<T: Copy> split_buffer::Inc for move_iterator<*mut T> {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Self { move_iterator::<*mut T>::inc(this) }
}

impl<T: Copy> split_buffer::Inc for move_iterator<__wrap_iter<*mut T>> {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Self { move_iterator::<__wrap_iter<*mut T>>::inc(this) }
}

impl<T: Copy> split_buffer::Deref<T> for move_iterator<*mut T> {
    #[inline(always)]
    unsafe fn deref(this: *const Self) -> *mut T { move_iterator::<*mut T>::deref(this) }
}

impl<T: Copy> split_buffer::Deref<T> for move_iterator<__wrap_iter<*mut T>> {
    #[inline(always)]
    unsafe fn deref(this: *const Self) -> *mut T { move_iterator::<__wrap_iter<*mut T>>::deref(this) }
}

impl<T: Copy> AddAssign<0> for move_iterator<__wrap_iter<*mut T>> {
    #[inline(always)]
    unsafe fn add_assign(this: *mut Self, __n: isize) -> *mut Self {
        move_iterator::<__wrap_iter<*mut T>>::add_assign(this, __n)
    }
}

#[inline]
pub unsafe fn eq_ptr<T: Copy>(
    __x: *const move_iterator<__wrap_iter<*mut T>>,
    __y: *const move_iterator<__wrap_iter<*mut T>>,
) -> bool {
    eq_wrap_iter::<T>(
        *move_iterator::<__wrap_iter<*mut T>>::base(__x),
        *move_iterator::<__wrap_iter<*mut T>>::base(__y),
    )
}

#[inline]
pub unsafe fn sub<T: Copy>(__x: *const move_iterator<*mut T>, __y: *const move_iterator<*mut T>) -> isize {
    rt::ptr_diff(*move_iterator::<*mut T>::base(__x), *move_iterator::<*mut T>::base(__y))
}

#[inline]
pub unsafe fn sub_ptr___wrap_iter<T: Copy>(
    __x: *const move_iterator<__wrap_iter<*mut T>>,
    __y: *const move_iterator<__wrap_iter<*mut T>>,
) -> isize {
    sub_wrap_iter_ptr_ptr::<T>(
        *move_iterator::<__wrap_iter<*mut T>>::base(__x),
        *move_iterator::<__wrap_iter<*mut T>>::base(__y),
    )
}

impl<T: Copy> Sub for *const move_iterator<*mut T> {
    #[inline(always)]
    unsafe fn sub(__x: Self, __y: Self) -> isize { sub::<T>(__x, __y) }
}

impl<T: Copy> Sub for *const move_iterator<__wrap_iter<*mut T>> {
    #[inline(always)]
    unsafe fn sub(__x: Self, __y: Self) -> isize { sub_ptr___wrap_iter::<T>(__x, __y) }
}

#[inline]
pub unsafe fn make_move_iterator<T: Copy>(__i: __wrap_iter<*mut T>) -> move_iterator<__wrap_iter<*mut T>> {
    move_iterator::<__wrap_iter<*mut T>>::new(__i)
}

#[inline]
pub unsafe fn next<_InputIter: Copy>(mut __x: _InputIter, __n: isize) -> _InputIter
where
    *mut _InputIter: algorithm::Advance,
{
    <*mut _InputIter as algorithm::Advance>::advance(&raw mut __x, __n);
    __x
}

// [range.iter.op.next]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __next {
    pub _empty: u8,
}

impl __next {
    #[inline]
    pub unsafe fn call<T: Copy>(self, mut __x: *mut T, __bound_sentinel: *mut T) -> *mut T {
        ADVANCE.call_ptr::<T>(&raw mut __x, __bound_sentinel);
        __x
    }
}

pub const NEXT: __next = __next { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ostreambuf_iterator {
    pub __sbuf: *mut streambuf,
}

impl ostreambuf_iterator {
    #[inline]
    pub unsafe fn new(__s: *mut ostream) -> Self {
        Self { __sbuf: ios::rdbuf(rt::virtual_base_const::<ostream, ios>(__s, -3)) }
    }

    #[inline]
    pub unsafe fn failed(self) -> bool { self.__sbuf.is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecializedAlgorithmStr {
    pub _empty: u8,
}

impl SpecializedAlgorithmStr {
    #[inline]
    pub unsafe fn call(
        __first: *const i8,
        __last: *const i8,
        mut __result: ostreambuf_iterator,
    ) -> __in_out_result<*const i8, ostreambuf_iterator> {
        let size: isize = rt::ptr_diff(__last, __first);
        if !__result.__sbuf.is_null() && size > 0 {
            if streambuf::sputn(__result.__sbuf, __first, rt::ptr_diff(__last, __first)) != size {
                __result.__sbuf = std::ptr::null_mut::<streambuf>();
            }
        }
        __in_out_result::<*const i8, ostreambuf_iterator> { __in: __last, __out: __result }
    }
}

impl CallWithFirst<*const i8, ostreambuf_iterator> for SpecializedAlgorithmStr {
    #[inline(always)]
    unsafe fn call(
        __first: *const i8,
        __last: *const i8,
        __result: ostreambuf_iterator,
    ) -> __in_out_result<*const i8, ostreambuf_iterator> {
        SpecializedAlgorithmStr::call(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn prev_with_n<_InputIter: Copy>(mut __x: _InputIter, __n: isize) -> _InputIter
where
    *mut _InputIter: algorithm::Advance,
{
    <*mut _InputIter as algorithm::Advance>::advance(&raw mut __x, __n.wrapping_neg());
    __x
}

/// LWG 3197
/// It is unclear what the implications of "BidirectionalIterator" in the standard are.
/// However, calling std::prev(non-bidi-iterator) is obviously an error and we should catch it at compile time.
#[inline]
pub unsafe fn prev<_InputIter: Copy>(__it: _InputIter) -> _InputIter
where
    *mut _InputIter: algorithm::Advance,
{
    prev_with_n::<_InputIter>(__it, 1)
}

#[inline]
pub unsafe fn rbegin<_Tp: Copy>(__array: *const [_Tp; 6]) -> reverse_iterator<*const _Tp> {
    reverse_iterator::<*const _Tp>::new((__array as *const _Tp).add(6))
}

#[inline]
pub unsafe fn rend<_Tp: Copy>(__array: *const [_Tp; 6]) -> reverse_iterator<*const _Tp> {
    reverse_iterator::<*const _Tp>::new(__array as *const _Tp)
}

#[cfg(feature = "builtins")]
rt::forward!(initializer_list<Register> as crate::src::base::iterator::Rbegin<reverse_iterator<*const Register>, Register>: rbegin(__il: Self) -> reverse_iterator<*const Register> = crate::src::builtins::copies::lib::iterator::rbegin);
#[cfg(feature = "builtins")]
rt::forward!(initializer_list<Register> as crate::src::base::iterator::Rend<reverse_iterator<*const Register>, Register>: rend(__il: Self) -> reverse_iterator<*const Register> = crate::src::builtins::copies::lib::iterator::rend);

pub trait Rbegin<T>: Sized {
    unsafe fn rbegin(this: *const Self) -> reverse_iterator<T>;
}

pub trait Rbegin_2<T>: Sized {
    unsafe fn rbegin(this: *mut Self) -> reverse_iterator<T>;
}

#[inline]
pub unsafe fn rbegin_mut<_Cp: Copy, T: Copy>(__c: *mut _Cp) -> reverse_iterator<T>
where
    _Cp: Rbegin_2<T>,
{
    // --------
    <_Cp as Rbegin_2<T>>::rbegin(__c)
}

#[inline]
pub unsafe fn rbegin_mut_2<_Cp: Copy, T: Copy>(__c: *mut _Cp) -> reverse_iterator<T>
where
    _Cp: Rbegin<T>,
{
    // --------
    <_Cp as Rbegin<T>>::rbegin(__c)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn rbegin_mut_vector<T: Copy>(__c: ConstVector<T>) -> reverse_iterator<*const T> {
    // --------
    __c.rbegin()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn rbegin_mut_log_entry<T: Copy, U: Copy, V: Copy>(
    __c: Vector<LogEntry<T, U, V>>,
) -> reverse_iterator<*mut LogEntry<T, U, V>> {
    // --------
    __c.rbegin()
}

impl<T: Copy, _Cp: Copy> crate::src::base::iterator::Rbegin<reverse_iterator<T>, _Cp> for *mut _Cp
where
    _Cp: Rbegin_2<T>,
{
    #[inline(always)]
    unsafe fn rbegin(__c: Self) -> reverse_iterator<T> { rbegin_mut::<_Cp, T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> crate::src::base::iterator::Rbegin<reverse_iterator<*const T>, ConstVector<T>> for ConstVector<T> {
    #[inline(always)]
    unsafe fn rbegin(__c: Self) -> reverse_iterator<*const T> { rbegin_mut_vector::<T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy>
    crate::src::base::iterator::Rbegin<reverse_iterator<*mut LogEntry<T, U, V>>, Vector<LogEntry<T, U, V>>>
    for Vector<LogEntry<T, U, V>>
{
    #[inline(always)]
    unsafe fn rbegin(__c: Self) -> reverse_iterator<*mut LogEntry<T, U, V>> { rbegin_mut_log_entry::<T, U, V>(__c) }
}

#[cfg(feature = "v8")]
rt::forward!(iterator_range<RepeatIterator> as crate::src::base::iterator::Rbegin<reverse_iterator<RepeatIterator>, iterator_range<RepeatIterator>>: rbegin(__c: Self) -> reverse_iterator<RepeatIterator> = rbegin_register_repeat_iterator);

#[inline]
pub unsafe fn rbegin_c<_Cp: Copy, T: Copy>(__c: *const _Cp) -> reverse_iterator<T>
where
    _Cp: Rbegin<T>,
{
    // --------
    <_Cp as Rbegin<T>>::rbegin(__c)
}

#[inline]
pub unsafe fn rbegin_c_block<T: Copy>(
    __c: iterator_range<DerefPtrIterator<T>>,
) -> reverse_iterator<DerefPtrIterator<T>> {
    // --------
    __c.rbegin_2()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn rbegin_c_reg_list_base<T: Copy>(__c: RegListBase<T>) -> RegListBaseReverseIterator<T> {
    // --------
    __c.rbegin()
}

impl<T: Copy, _Cp: Copy> crate::src::base::iterator::Rbegin<reverse_iterator<T>, _Cp> for *const _Cp
where
    _Cp: Rbegin<T>,
{
    #[inline(always)]
    unsafe fn rbegin(__c: Self) -> reverse_iterator<T> { rbegin_c::<_Cp, T>(__c) }
}

impl<T: Copy>
    crate::src::base::iterator::Rbegin<reverse_iterator<DerefPtrIterator<T>>, iterator_range<DerefPtrIterator<T>>>
    for iterator_range<DerefPtrIterator<T>>
{
    #[inline(always)]
    unsafe fn rbegin(__c: Self) -> reverse_iterator<DerefPtrIterator<T>> { rbegin_c_block::<T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> crate::src::base::iterator::Rbegin<RegListBaseReverseIterator<T>, RegListBase<T>> for RegListBase<T> {
    #[inline(always)]
    unsafe fn rbegin(__c: Self) -> RegListBaseReverseIterator<T> { rbegin_c_reg_list_base::<T>(__c) }
}

pub trait Rend<T>: Sized {
    unsafe fn rend(this: *const Self) -> reverse_iterator<T>;
}

pub trait Rend_2<T>: Sized {
    unsafe fn rend(this: *mut Self) -> reverse_iterator<T>;
}

#[inline]
pub unsafe fn rend_mut<_Cp: Copy, T: Copy>(__c: *mut _Cp) -> reverse_iterator<T>
where
    _Cp: Rend_2<T>,
{
    // --------
    <_Cp as Rend_2<T>>::rend(__c)
}

#[inline]
pub unsafe fn rend_mut_2<_Cp: Copy, T: Copy>(__c: *mut _Cp) -> reverse_iterator<T>
where
    _Cp: Rend<T>,
{
    // --------
    <_Cp as Rend<T>>::rend(__c)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn rend_mut_vector<T: Copy>(__c: ConstVector<T>) -> reverse_iterator<*const T> {
    // --------
    __c.rend()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn rend_mut_log_entry<T: Copy, U: Copy, V: Copy>(
    __c: Vector<LogEntry<T, U, V>>,
) -> reverse_iterator<*mut LogEntry<T, U, V>> {
    // --------
    __c.rend()
}

impl<T: Copy, _Cp: Copy> crate::src::base::iterator::Rend<reverse_iterator<T>, _Cp> for *mut _Cp
where
    _Cp: Rend_2<T>,
{
    #[inline(always)]
    unsafe fn rend(__c: Self) -> reverse_iterator<T> { rend_mut::<_Cp, T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> crate::src::base::iterator::Rend<reverse_iterator<*const T>, ConstVector<T>> for ConstVector<T> {
    #[inline(always)]
    unsafe fn rend(__c: Self) -> reverse_iterator<*const T> { rend_mut_vector::<T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy>
    crate::src::base::iterator::Rend<reverse_iterator<*mut LogEntry<T, U, V>>, Vector<LogEntry<T, U, V>>>
    for Vector<LogEntry<T, U, V>>
{
    #[inline(always)]
    unsafe fn rend(__c: Self) -> reverse_iterator<*mut LogEntry<T, U, V>> { rend_mut_log_entry::<T, U, V>(__c) }
}

#[cfg(feature = "v8")]
rt::forward!(iterator_range<RepeatIterator> as crate::src::base::iterator::Rend<reverse_iterator<RepeatIterator>, iterator_range<RepeatIterator>>: rend(__c: Self) -> reverse_iterator<RepeatIterator> = rend_register_repeat_iterator);

#[inline]
pub unsafe fn rend_c<_Cp: Copy, T: Copy>(__c: *const _Cp) -> reverse_iterator<T>
where
    _Cp: Rend<T>,
{
    // --------
    <_Cp as Rend<T>>::rend(__c)
}

#[inline]
pub unsafe fn rend_c_block<T: Copy>(__c: iterator_range<DerefPtrIterator<T>>) -> reverse_iterator<DerefPtrIterator<T>> {
    // --------
    __c.rend()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn rend_c_reg_list_base<T: Copy>(__c: RegListBase<T>) -> RegListBaseReverseIterator<T> {
    // --------
    __c.rend()
}

impl<T: Copy, _Cp: Copy> crate::src::base::iterator::Rend<reverse_iterator<T>, _Cp> for *const _Cp
where
    _Cp: Rend<T>,
{
    #[inline(always)]
    unsafe fn rend(__c: Self) -> reverse_iterator<T> { rend_c::<_Cp, T>(__c) }
}

impl<T: Copy>
    crate::src::base::iterator::Rend<reverse_iterator<DerefPtrIterator<T>>, iterator_range<DerefPtrIterator<T>>>
    for iterator_range<DerefPtrIterator<T>>
{
    #[inline(always)]
    unsafe fn rend(__c: Self) -> reverse_iterator<DerefPtrIterator<T>> { rend_c_block::<T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> crate::src::base::iterator::Rend<RegListBaseReverseIterator<T>, RegListBase<T>> for RegListBase<T> {
    #[inline(always)]
    unsafe fn rend(__c: Self) -> RegListBaseReverseIterator<T> { rend_c_reg_list_base::<T>(__c) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator<_Iter> {
    pub current: _Iter,
}

#[cfg(feature = "v8")]
pub type ReverseIteratorCpuProfile =
    reverse_iterator<__wrap_iter<*mut unique_ptr<CpuProfile, default_delete<CpuProfile>>>>;

pub type ReverseIteratorI32 = reverse_iterator<__wrap_iter<*mut vector<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type ReverseIteratorLogEntry = reverse_iterator<*mut LogEntry<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>>;

impl<_Iter: Copy> reverse_iterator<_Iter> {
    #[inline]
    pub unsafe fn new(__x: _Iter) -> Self { Self { current: __x } }

    #[inline]
    pub unsafe fn base(self) -> _Iter { self.current }

    #[inline]
    pub unsafe fn deref_2<T: Copy>(self) -> T
    where
        _Iter: Deref<T> + Dec,
    {
        let mut tmp = self.current;
        <_Iter as Deref<T>>::deref(<_Iter as Dec>::dec(&raw mut tmp))
    }

    #[inline]
    pub unsafe fn arrow_2<T: Copy>(self) -> T
    where
        _Iter: Dec + Arrow<T>,
    {
        let mut tmp = self.current;
        <_Iter as Dec>::dec(&raw mut tmp);
        <_Iter as Arrow<T>>::arrow(&raw const tmp)
    }

    #[inline]
    pub unsafe fn inc_2(this: *mut Self) -> *mut Self
    where
        _Iter: Dec,
    {
        <_Iter as Dec>::dec(&raw mut (*this).current);
        this
    }

    #[inline]
    pub unsafe fn post_inc(this: *mut Self, p1: i32) -> Self
    where
        _Iter: Dec,
    {
        let tmp = *this;
        <_Iter as Dec>::dec(&raw mut (*this).current);
        tmp
    }
}

impl<T: Copy> reverse_iterator<*const T> {
    #[inline]
    pub unsafe fn deref(self) -> *const T {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl<T: Copy> reverse_iterator<*mut T> {
    #[inline]
    pub unsafe fn deref(self) -> *mut T {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }

    #[inline]
    pub unsafe fn dec(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.add(1);
        this
    }
}

impl<T: Copy> reverse_iterator<__wrap_iter<T>> {
    #[inline]
    pub unsafe fn deref(self) -> T
    where
        __wrap_iter<T>: Dec,
    {
        let mut tmp = self.current;
        (*<__wrap_iter<T> as Dec>::dec(&raw mut tmp)).deref()
    }

    #[inline]
    pub unsafe fn arrow(self) -> T
    where
        __wrap_iter<T>: Dec,
    {
        let mut tmp = self.current;
        <__wrap_iter<T> as Dec>::dec(&raw mut tmp);
        tmp.arrow()
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> reverse_iterator<transform_view_iterator<T>> {
    #[inline]
    pub unsafe fn deref<const N: usize>(self) -> Input
    where
        T: CallWithSeed<i32, Input, N, 0>,
    {
        let mut tmp = self.current;
        (*transform_view_iterator::<T>::dec(&raw mut tmp)).deref::<Input, N>()
    }
}

impl<T: Copy> reverse_iterator<DerefPtrIterator<T>> {
    #[inline]
    pub unsafe fn deref(self) -> T {
        let mut tmp = self.current;
        (*DerefPtrIterator::<T>::dec(&raw mut tmp)).deref()
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> reverse_iterator<OperationIterator<T>> {
    #[inline]
    pub unsafe fn deref<U: Copy>(self) -> U
    where
        OperationIterator<T>: Deref_2<U> + Dec,
    {
        let mut tmp = self.current;
        <OperationIterator<T> as Deref_2<U>>::deref(<OperationIterator<T> as Dec>::dec(&raw mut tmp))
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> reverse_iterator<WriteIterator<T, N>> {
    #[inline]
    pub unsafe fn arrow(self) -> *mut T {
        let mut tmp = self.current;
        WriteIterator::<T, N>::dec(&raw mut tmp);
        tmp.arrow()
    }
}

pub trait Deref_2<T>: Sized {
    unsafe fn deref(this: *mut Self) -> T;
}

pub trait Deref<T>: Sized {
    unsafe fn deref(this: *const Self) -> T;
}

pub trait Arrow<T>: Sized {
    unsafe fn arrow(this: *const Self) -> T;
}

#[cfg(feature = "torque_base")]
rt::forward!(reverse_iterator<__wrap_iter<*mut string>> as AddAssign<0>: add_assign(this: *mut Self, __n: isize) -> *mut Self = reverse_iterator::<__wrap_iter<*mut string>>::add_assign);

#[inline]
pub unsafe fn eq_reverse_iterator_ptr<T: Copy>(__x: reverse_iterator<*mut T>, __y: reverse_iterator<*mut T>) -> bool {
    __x.base() == __y.base()
}

#[inline]
pub unsafe fn eq_reverse_iterator<T: Copy>(
    __x: reverse_iterator<__wrap_iter<*mut T>>,
    __y: reverse_iterator<__wrap_iter<*mut T>>,
) -> bool {
    eq_wrap_iter::<T>(__x.base(), __y.base())
}

#[inline]
pub unsafe fn ne_2<T: Copy>(__x: reverse_iterator<*const T>, __y: reverse_iterator<*const T>) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn ne<T: Copy>(__x: reverse_iterator<*mut T>, __y: reverse_iterator<*mut T>) -> bool {
    __x.base() != __y.base()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn ne_segmented_table_segment<T: Copy, const N: usize>(
    __x: reverse_iterator<
        __tree_const_iterator<SegmentedTableSegment<T, N>, *mut __tree_node_2<SegmentedTableSegment<T, N>>>,
    >,
    __y: reverse_iterator<
        __tree_const_iterator<SegmentedTableSegment<T, N>, *mut __tree_node_2<SegmentedTableSegment<T, N>>>,
    >,
) -> bool {
    ne_tree_const_iterator::<SegmentedTableSegment<T, N>, __tree_node_2<SegmentedTableSegment<T, N>>>(
        __x.base(),
        __y.base(),
    )
}

#[inline]
pub unsafe fn ne_wrap_iter<T: Copy>(
    __x: reverse_iterator<__wrap_iter<T>>,
    __y: reverse_iterator<__wrap_iter<T>>,
) -> bool
where
    __wrap_iter<T>: EqString<T>,
{
    !<__wrap_iter<T> as EqString<T>>::eq(__x.base(), __y.base())
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn ne_iterator<T: Copy>(
    __x: reverse_iterator<transform_view_iterator<T>>,
    __y: reverse_iterator<transform_view_iterator<T>>,
) -> bool {
    !eq_iterator::<T>(__x.base(), __y.base())
}

#[inline]
pub unsafe fn ne_block<T: Copy>(
    __x: reverse_iterator<DerefPtrIterator<T>>,
    __y: reverse_iterator<DerefPtrIterator<T>>,
) -> bool {
    !__x.base().eq(__y.base())
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn ne_write_iterator<T: Copy, const N: usize>(
    __x: reverse_iterator<WriteIterator<T, N>>,
    __y: reverse_iterator<WriteIterator<T, N>>,
) -> bool {
    __x.base().ne(__y.base())
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn ne_operation<T: Copy>(
    __x: reverse_iterator<OperationIterator<T>>,
    __y: reverse_iterator<OperationIterator<T>>,
) -> bool {
    __x.base().ne(__y.base())
}

#[cfg(feature = "torque_base")]
rt::forward!(reverse_iterator<__wrap_iter<*mut string>> as format::Sub<__wrap_iter<*mut string>>: sub(__x: Self, __y: Self) -> isize = crate::src::torque::copies::lib::iterator::sub);

#[inline]
pub unsafe fn make_reverse_iterator<_Iter: Copy>(__i: _Iter) -> reverse_iterator<_Iter> {
    reverse_iterator::<_Iter>::new(__i)
}

#[inline]
pub unsafe fn size<_Cont: Copy>(__c: *const _Cont) -> usize
where
    _Cont: Size,
{
    <_Cont as Size>::size(__c)
}

#[inline]
pub unsafe fn size_array<T: Copy, const N: usize>(__c: array<T, N>) -> usize { __c.size() }

#[inline]
pub unsafe fn size_array_2<T: Copy>(__c: array_0<T, 1>) -> usize { __c.size() }

#[inline]
pub unsafe fn size_span<T: Copy>(__c: span<T, *const T>) -> usize { __c.size() }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn size_vector<T: Copy>(__c: ConstVector<T>) -> usize { __c.size() }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn size_vector_2<T: Copy>(__c: Vector<T>) -> usize { __c.size() }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn size_small_zone_vector<T: Copy, const N: usize>(__c: *const SmallZoneVector<T, N>) -> usize {
    SmallVectorZoneAllocator::<T, N>::size(__c as *const SmallVectorZoneAllocator<T, N>)
}

impl<_Cont: Copy> unique_array::Size<_Cont> for *const _Cont
where
    _Cont: Size,
{
    #[inline(always)]
    unsafe fn size(__c: Self) -> usize { size::<_Cont>(__c) }
}

#[cfg(feature = "unittests")]
rt::forward!(array_0_3<NonTrivial, 8> as crate::src::base::vector::Size: size(__c: Self) -> usize = size_i32);
#[cfg(feature = "tests")]
rt::forward!(array_0_2<DirectHandle<Object>> as crate::src::base::vector::Size: size(__c: Self) -> usize = crate::test_::shared::copies::lib::iterator::size);

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> crate::src::base::vector::Size for array<T, N> {
    #[inline(always)]
    unsafe fn size(__c: Self) -> usize { size_array::<T, N>(__c) }
}

impl<T: Copy> unique_array::Size<array_0<T, 1>> for array_0<T, 1> {
    #[inline(always)]
    unsafe fn size(__c: Self) -> usize { size_array_2::<T>(__c) }
}

impl<T: Copy> unique_array::Size<span<T, *const T>> for span<T, *const T> {
    #[inline(always)]
    unsafe fn size(__c: Self) -> usize { size_span::<T>(__c) }
}

#[cfg(feature = "v8")]
rt::forward!(string_view as unique_array::Size<string_view>: size(__c: Self) -> usize = iterator::size);

#[cfg(feature = "v8")]
impl<T: Copy> unique_array::Size<ConstVector<T>> for ConstVector<T> {
    #[inline(always)]
    unsafe fn size(__c: Self) -> usize { size_vector::<T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> unique_array::Size<Vector<T>> for Vector<T> {
    #[inline(always)]
    unsafe fn size(__c: Self) -> usize { size_vector_2::<T>(__c) }
}

#[inline]
pub unsafe fn size_array_3<_Tp: Copy, const SZ: usize>(p1: *const [_Tp; SZ]) -> usize { SZ }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter<_Iter> {
    pub __i: _Iter,
}

#[cfg(feature = "unittests")]
pub type WrapIterI32 = __wrap_iter<*const DictionaryEntry<vector<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type WrapIterU8Vector = __wrap_iter<*const DictionaryEntry<vector<u8, allocator<u8>>>>;

#[cfg(feature = "unittests")]
pub type WrapIterU16 = __wrap_iter<*const DictionaryEntry<vector<u16, allocator<u16>>>>;

#[cfg(feature = "v8")]
pub type WrapIterU8Array = __wrap_iter<*const pair<array<u8, 16>, CanonicalShuffle>>;

pub type WrapIterU8Span = __wrap_iter<*const pair<span<u8, *const u8>, rt::MemberFn>>;

#[cfg(feature = "unittests")]
pub type WrapIterCanonicalShuffle = __wrap_iter<*const pair<CanonicalShuffle, array<u8, 16>>>;

#[cfg(feature = "unittests")]
pub type WrapIterCanonicalShuffle_2 = __wrap_iter<*const pair<CanonicalShuffle, array<u8, 8>>>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type WrapIterFn =
    __wrap_iter<*const pair<Option<unsafe fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>>;

#[cfg(feature = "unittests")]
pub type WrapIterGenericKind = __wrap_iter<*const variant_2<__traits_2<GenericKind, u32>, UnionGenericKind>>;

#[cfg(feature = "unittests")]
pub type WrapIterI32_2 = __wrap_iter<*mut DictionaryEntry<vector<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type WrapIterU8Vector_2 = __wrap_iter<*mut DictionaryEntry<vector<u8, allocator<u8>>>>;

#[cfg(feature = "unittests")]
pub type WrapIterU16_2 = __wrap_iter<*mut DictionaryEntry<vector<u16, allocator<u16>>>>;

#[cfg(feature = "shell")]
pub type WrapIterStringGlobal = __wrap_iter<*mut pair<Global<String>, Global<Module>>>;

#[cfg(feature = "v8")]
pub type WrapIterAccessorPair = __wrap_iter<*mut pair<Handle<AccessorPair>, Handle<NativeContext>>>;

#[cfg(feature = "v8")]
pub type WrapIterObject = __wrap_iter<*mut pair<Handle<Object>, Handle<Object>>>;

#[cfg(feature = "v8")]
pub type WrapIterSharedFunctionInfo = __wrap_iter<*mut pair<Handle<SharedFunctionInfo>, Handle<AbstractCode>>>;

#[cfg(feature = "v8")]
pub type WrapIterStringHandle = __wrap_iter<*mut pair<Handle<crate::src::objects::string::String>, Handle<Object>>>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type WrapIterFn_2 =
    __wrap_iter<*mut pair<Option<unsafe fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>>;

#[cfg(feature = "unittests")]
pub type WrapIterTestInfo = __wrap_iter<
    *mut shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType>,
    >,
>;

#[cfg(feature = "testing")]
pub type WrapIterWasmValue = __wrap_iter<*mut variant_2<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>>;

impl<T: Copy> __wrap_iter<*const T> {
    #[inline]
    pub unsafe fn from_ptr(__u: __wrap_iter<*mut T>) -> Self { Self { __i: __u.__i } }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).__i = (*this).__i.add(1);
        this
    }

    #[inline]
    pub unsafe fn dec(this: *mut Self) -> *mut Self {
        (*this).__i = (*this).__i.sub(1);
        this
    }

    #[inline]
    pub unsafe fn add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i = (*this).__i.offset(__n);
        this
    }

    #[inline]
    pub unsafe fn index(self, __n: isize) -> *const T { self.__i.offset(__n) }
}

impl<_Iter: Copy> __wrap_iter<_Iter> {
    #[inline]
    pub unsafe fn deref(self) -> _Iter { self.__i }

    #[inline]
    pub unsafe fn arrow(self) -> _Iter { self.__i }

    #[inline]
    pub unsafe fn post_inc(this: *mut Self, p1: i32) -> Self
    where
        Self: algorithm::Inc_2,
    {
        let tmp = *this;
        <Self as algorithm::Inc_2>::inc(this);
        tmp
    }

    #[inline]
    pub unsafe fn add(self, __n: isize) -> Self
    where
        Self: AddAssign<0>,
    {
        let mut w = self;
        <Self as AddAssign<0>>::add_assign(&raw mut w, __n);
        w
    }

    #[inline]
    pub unsafe fn sub(self, __n: isize) -> Self
    where
        Self: AddAssign<0>,
    {
        self.add(__n.wrapping_neg())
    }

    #[inline]
    pub unsafe fn with_x(__x: _Iter) -> Self { Self { __i: __x } }
}

impl<T: Copy> __wrap_iter<*mut T> {
    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).__i = (*this).__i.add(1);
        this
    }

    #[inline]
    pub unsafe fn dec(this: *mut Self) -> *mut Self {
        (*this).__i = (*this).__i.sub(1);
        this
    }

    #[inline]
    pub unsafe fn add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i = (*this).__i.offset(__n);
        this
    }

    #[inline]
    pub unsafe fn index(self, __n: isize) -> *mut T { self.__i.offset(__n) }
}

#[inline]
pub unsafe fn eq_wrap_iter<T: Copy>(p1: __wrap_iter<*mut T>, p2: __wrap_iter<*mut T>) -> bool { p1.__i == p2.__i }

#[inline]
pub unsafe fn eq_wrap_iter_wrap_iter<T: Copy>(p1: __wrap_iter<*const T>, p2: __wrap_iter<*const T>) -> bool {
    p1.__i == p2.__i
}

#[inline]
pub unsafe fn eq_wrap_iter_ptr<T: Copy>(__x: __wrap_iter<*const T>, __y: __wrap_iter<*mut T>) -> bool {
    __x.__i == __y.__i as *const T
}

#[inline]
pub unsafe fn cmp_ptr<T: Copy>(__x: __wrap_iter<*mut T>, __y: __wrap_iter<*mut T>) -> strong_ordering {
    if __x.__i < __y.__i {
        strong_ordering::LESS
    } else if __x.__i > __y.__i {
        strong_ordering::GREATER
    } else {
        strong_ordering::EQUAL
    }
}

#[inline]
pub unsafe fn cmp<T: Copy>(__x: __wrap_iter<*const T>, __y: __wrap_iter<*const T>) -> strong_ordering {
    if __x.__i < __y.__i {
        strong_ordering::LESS
    } else if __x.__i > __y.__i {
        strong_ordering::GREATER
    } else {
        strong_ordering::EQUAL
    }
}

#[inline]
pub unsafe fn sub_wrap_iter_ptr_wrap_iter<T: Copy>(__x: __wrap_iter<*const T>, __y: __wrap_iter<*mut T>) -> isize {
    rt::ptr_diff(__x.__i, __y.__i)
}

#[inline]
pub unsafe fn sub_wrap_iter_ptr_ptr<T: Copy>(__x: __wrap_iter<*mut T>, __y: __wrap_iter<*mut T>) -> isize {
    rt::ptr_diff(__x.__i, __y.__i)
}

#[inline]
pub unsafe fn sub_wrap_iter<T: Copy>(__x: __wrap_iter<*const T>, __y: __wrap_iter<*const T>) -> isize {
    rt::ptr_diff(__x.__i, __y.__i)
}

#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*const i8> as New: new() -> Self = __wrap_iter::<*const i8>::new);

impl<T: Copy> algorithm::Inc_2 for __wrap_iter<*mut T> {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Self { __wrap_iter::<*mut T>::inc(this) }
}

impl<T: Copy> algorithm::Inc_2 for __wrap_iter<*const T> {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Self { __wrap_iter::<*const T>::inc(this) }
}

impl<T: Copy> Dec for __wrap_iter<*mut T> {
    #[inline(always)]
    unsafe fn dec(this: *mut Self) -> *mut Self { __wrap_iter::<*mut T>::dec(this) }
}

impl<T: Copy> Dec for __wrap_iter<*const T> {
    #[inline(always)]
    unsafe fn dec(this: *mut Self) -> *mut Self { __wrap_iter::<*const T>::dec(this) }
}

impl<T: Copy> AddAssign<0> for __wrap_iter<*mut T> {
    #[inline(always)]
    unsafe fn add_assign(this: *mut Self, __n: isize) -> *mut Self { __wrap_iter::<*mut T>::add_assign(this, __n) }
}

impl<T: Copy> AddAssign<0> for __wrap_iter<*const T> {
    #[inline(always)]
    unsafe fn add_assign(this: *mut Self, __n: isize) -> *mut Self { __wrap_iter::<*const T>::add_assign(this, __n) }
}

impl<T: Copy> EqString<*mut T> for __wrap_iter<*mut T> {
    #[inline(always)]
    unsafe fn eq(p1: Self, p2: Self) -> bool { eq_wrap_iter::<T>(p1, p2) }
}

impl<T: Copy> EqString<*const T> for __wrap_iter<*const T> {
    #[inline(always)]
    unsafe fn eq(p1: Self, p2: Self) -> bool { eq_wrap_iter_wrap_iter::<T>(p1, p2) }
}

impl<T: Copy> Cmp for __wrap_iter<*mut T> {
    #[inline(always)]
    unsafe fn cmp(__x: Self, __y: Self) -> strong_ordering { cmp_ptr::<T>(__x, __y) }
}

impl<T: Copy> Cmp for __wrap_iter<*const T> {
    #[inline(always)]
    unsafe fn cmp(__x: Self, __y: Self) -> strong_ordering { cmp::<T>(__x, __y) }
}

impl<T: Copy> format::Sub<*mut T> for __wrap_iter<*mut T> {
    #[inline(always)]
    unsafe fn sub(__x: Self, __y: Self) -> isize { sub_wrap_iter_ptr_ptr::<T>(__x, __y) }
}

impl<T: Copy> format::Sub<*const T> for __wrap_iter<*const T> {
    #[inline(always)]
    unsafe fn sub(__x: Self, __y: Self) -> isize { sub_wrap_iter::<T>(__x, __y) }
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/lib/iterator.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
