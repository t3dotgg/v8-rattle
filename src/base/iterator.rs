// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/iterator.h

use crate::lib::iterator;
use crate::lib::iterator::{
    __wrap_iter, begin_ref_iterator_range, end_ref_iterator_range, make_reverse_iterator, rbegin, rbegin_ref_2, rend,
    rend_ref_2, reverse_iterator,
};
use crate::lib::map::__map_iterator;
use crate::lib::tuple::{apply_2, tuple_2};
use crate::lib::utility::IntegerSequence0;
use crate::lib::vector::VectorI32Allocator;
#[cfg(feature = "torque_base")]
use crate::lib::tree::TreeIteratorSymbolString;
#[cfg(feature = "torque_base")]
use crate::src::torque::types::Type;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::free_list_unittest::Block;
#[cfg(feature = "v8")]
use crate::experimental::redline::mutators::explore;
#[cfg(feature = "v8")]
use crate::include::v8_script::FlexibleExternalSourceStreamChunk;
#[cfg(feature = "v8")]
use crate::lib::ranges::transform_view_iterator;
#[cfg(feature = "v8")]
use crate::lib::tree::TreeConstIteratorBlock;
#[cfg(feature = "v8")]
use crate::lib::tuple::TupleOptionalObjectRef;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::{MapRef, ObjectRef, OptionalRef};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::{graph, types};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::{Graph, OperationIterator};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::MapMaskAndOr;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{SnapshotTableLogEntry, SnapshotTableSnapshotData};
#[cfg(feature = "v8")]
use crate::src::debug::debug_evaluate::ContextChainElement;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{
    CallWithSpreadArgsNoSpreadClosure, ConstructWithSpreadArgsNoSpreadClosure, StackArgsClosure, ValueNode,
};
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::{CodeEntry, CodeEntryAndPosition};
#[cfg(feature = "v8")]
use crate::src::utils::allocation::VirtualMemory;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;

/// The intention of the base::iterator_range class is to encapsulate two
/// iterators so that the range defined by the iterators can be used like
/// a regular STL container (actually only a subset of the full container
/// functionality is available usually).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range<ForwardIterator> {
    pub begin: ForwardIterator,
    pub end: ForwardIterator,
}

#[cfg(feature = "torque_base")]
pub type IteratorRangeString = iterator_range<reverse_iterator<__map_iterator<TreeIteratorSymbolString>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeCodeEntryAndPosition = iterator_range<reverse_iterator<__wrap_iter<*const CodeEntryAndPosition>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeVirtualMemory = iterator_range<reverse_iterator<__wrap_iter<*const VirtualMemory>>>;

#[cfg(feature = "torque_base")]
pub type IteratorRangeType = iterator_range<reverse_iterator<__wrap_iter<*const *const Type>>>;

#[cfg(feature = "unittests")]
pub type IteratorRangeBlockPtrWrapIterReverseIterator = iterator_range<reverse_iterator<__wrap_iter<*mut Block>>>;

pub type IteratorRangeI32 = iterator_range<reverse_iterator<__wrap_iter<*mut VectorI32Allocator>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeFlexibleExternalSourceStreamChunk =
    iterator_range<reverse_iterator<__wrap_iter<*mut FlexibleExternalSourceStreamChunk>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeCodeEntry = iterator_range<reverse_iterator<__wrap_iter<*const *mut CodeEntry>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeContextChainElement = iterator_range<reverse_iterator<__wrap_iter<*mut ContextChainElement>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeIterator = iterator_range<reverse_iterator<transform_view_iterator<StackArgsClosure>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeIterator_2 =
    iterator_range<reverse_iterator<transform_view_iterator<CallWithSpreadArgsNoSpreadClosure>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeIterator_3 =
    iterator_range<reverse_iterator<transform_view_iterator<ConstructWithSpreadArgsNoSpreadClosure>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeBlockDerefPtrIteratorReverseIteratorBlockConst =
    iterator_range<reverse_iterator<DerefPtrIterator<*const graph::Block>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeBlockDerefPtrIteratorReverseIteratorBlock =
    iterator_range<reverse_iterator<DerefPtrIterator<*mut graph::Block>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeOperationOperationConst = iterator_range<reverse_iterator<OperationIterator<*const Graph>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeOperationOperation = iterator_range<reverse_iterator<OperationIterator<*mut Graph>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeLogEntry = iterator_range<reverse_iterator<*mut SnapshotTableLogEntry<bool>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeSnapshotData = iterator_range<reverse_iterator<*mut *mut SnapshotTableSnapshotData<bool>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeLogEntry_2 = iterator_range<reverse_iterator<*mut SnapshotTableLogEntry<*const ValueNode>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeSnapshotData_2 =
    iterator_range<reverse_iterator<*mut *mut SnapshotTableSnapshotData<*const ValueNode>>>;

#[cfg(feature = "unittests")]
pub type IteratorRangeSnapshotData_3 = iterator_range<reverse_iterator<*mut *mut SnapshotTableSnapshotData<i32>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeLogEntry_3 = iterator_range<reverse_iterator<*mut SnapshotTableLogEntry<MapMaskAndOr>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeSnapshotData_4 =
    iterator_range<reverse_iterator<*mut *mut SnapshotTableSnapshotData<MapMaskAndOr>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeLogEntry_4 = iterator_range<reverse_iterator<*mut SnapshotTableLogEntry<types::Type>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeSnapshotData_5 =
    iterator_range<reverse_iterator<*mut *mut SnapshotTableSnapshotData<types::Type>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeLogEntry_5 = iterator_range<reverse_iterator<*mut SnapshotTableLogEntry<*mut ValueNode>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeSnapshotData_6 =
    iterator_range<reverse_iterator<*mut *mut SnapshotTableSnapshotData<*mut ValueNode>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeLogEntry_6 = iterator_range<reverse_iterator<*mut SnapshotTableLogEntry<ValueType>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeSnapshotData_7 = iterator_range<reverse_iterator<*mut *mut SnapshotTableSnapshotData<ValueType>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeBlockPtrTreeConstIteratorTupleIterator =
    iterator_range<TupleIterator<TreeConstIteratorBlock, *mut *mut graph::Block>>;

impl<ForwardIterator: Copy> iterator_range<ForwardIterator> {
    #[inline]
    pub unsafe fn with_begin(begin: ForwardIterator, end: ForwardIterator) -> Self { Self { begin, end } }

    #[inline]
    pub unsafe fn begin(self) -> ForwardIterator { self.begin }

    #[inline]
    pub unsafe fn begin_2(this: *const Self) -> ForwardIterator { (*this).begin }

    #[inline]
    pub unsafe fn end(self) -> ForwardIterator { self.end }

    #[inline]
    pub unsafe fn end_2(this: *const Self) -> ForwardIterator { (*this).end }

    #[inline]
    pub unsafe fn cbegin(self) -> ForwardIterator { self.begin }

    #[inline]
    pub unsafe fn cend(self) -> ForwardIterator { self.end }

    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> reverse_iterator<ForwardIterator> {
        make_reverse_iterator::<ForwardIterator>((*this).end)
    }

    #[inline]
    pub unsafe fn rbegin_2(self) -> reverse_iterator<ForwardIterator> {
        make_reverse_iterator::<ForwardIterator>(self.end)
    }

    #[inline]
    pub unsafe fn rend_2(this: *const Self) -> reverse_iterator<ForwardIterator> {
        make_reverse_iterator::<ForwardIterator>((*this).begin)
    }

    #[inline]
    pub unsafe fn rend(self) -> reverse_iterator<ForwardIterator> {
        make_reverse_iterator::<ForwardIterator>(self.begin)
    }
}

impl<T: Copy> iterator_range<*mut T> {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.cbegin() == self.cend() }

    #[inline]
    pub unsafe fn size(self) -> isize { rt::ptr_diff(self.cend(), self.cbegin()) }
}

pub trait Rbegin<T>: Sized {
    unsafe fn rbegin(this: *const Self) -> reverse_iterator<T>;
}

impl<ForwardIterator: Copy> Rbegin<ForwardIterator> for iterator_range<ForwardIterator> {
    #[inline(always)]
    unsafe fn rbegin(this: *const Self) -> reverse_iterator<ForwardIterator> {
        iterator_range::<ForwardIterator>::rbegin(this)
    }
}

pub trait Rend<T>: Sized {
    unsafe fn rend(this: *const Self) -> reverse_iterator<T>;
}

impl<ForwardIterator: Copy> Rend<ForwardIterator> for iterator_range<ForwardIterator> {
    #[inline(always)]
    unsafe fn rend(this: *const Self) -> reverse_iterator<ForwardIterator> {
        iterator_range::<ForwardIterator>::rend_2(this)
    }
}

pub unsafe fn make_iterator_range<ForwardIterator: Copy>(
    begin: ForwardIterator,
    end: ForwardIterator,
) -> iterator_range<ForwardIterator> {
    iterator_range::with_begin(begin, end)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DerefPtrIterator<T> {
    pub ptr: *const T,
}

impl<T: Copy> DerefPtrIterator<T> {
    #[inline]
    pub unsafe fn new(ptr: *const T) -> Self { Self { ptr } }

    #[inline]
    pub unsafe fn deref(self) -> T { *self.ptr }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).ptr = (*this).ptr.add(1);
        this
    }

    #[inline]
    pub unsafe fn dec(this: *mut Self) -> *mut Self {
        (*this).ptr = (*this).ptr.sub(1);
        this
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.ptr == other.ptr }
}

pub trait Dec: Sized {
    unsafe fn dec(this: *mut Self) -> *mut Self;
}

impl<T: Copy> Dec for DerefPtrIterator<T> {
    #[inline(always)]
    unsafe fn dec(this: *mut Self) -> *mut Self { DerefPtrIterator::<T>::dec(this) }
}

/// {Reversed} returns a container adapter usable in a range-based "for"
/// statement for iterating a reversible container in reverse order.
///
/// Example:
///
///   std::vector<int> v = ...;
///   for (int i : base::reversed(v)) {
///     // iterates through v from back to front
///   }
///
/// The signature avoids binding to temporaries (T&& / const T&) on purpose. The
/// lifetime of a temporary would not extend to a range-based for loop using it.
pub unsafe fn reversed<T: Copy, U: Copy, V: Copy>(t: T) -> iterator_range<U>
where
    T: iterator::Rbegin<U, V> + iterator::Rend<U, V>,
{
    make_iterator_range::<U>(<T as iterator::Rbegin<U, V>>::rbegin(t), <T as iterator::Rend<U, V>>::rend(t))
}

pub unsafe fn reversed_array<T: Copy>(t: *const [T; 6]) -> iterator_range<reverse_iterator<*const T>> {
    make_iterator_range::<reverse_iterator<*const T>>(rbegin::<T>(t), rend::<T>(t))
}

pub unsafe fn reversed_ref<T: Copy, U: Copy>(t: *mut T) -> iterator_range<reverse_iterator<U>>
where
    T: Rbegin<U> + Rend<U>,
{
    make_iterator_range::<reverse_iterator<U>>(rbegin_ref_2::<T, U>(t), rend_ref_2::<T, U>(t))
}

/// This overload of `reversed` is safe even when the argument is a temporary,
/// because we rely on the wrapped iterators instead of the `iterator_range`
/// object itself.
pub unsafe fn reversed_iterator_range<T: Copy, T_2: Copy>(t: T) -> iterator_range<reverse_iterator<T_2>>
where
    T: iterator::Rbegin<reverse_iterator<T_2>, iterator_range<T_2>>
        + iterator::Rend<reverse_iterator<T_2>, iterator_range<T_2>>,
{
    make_iterator_range::<reverse_iterator<T_2>>(
        <T as iterator::Rbegin<reverse_iterator<T_2>, iterator_range<T_2>>>::rbegin(t),
        <T as iterator::Rend<reverse_iterator<T_2>, iterator_range<T_2>>>::rend(t),
    )
}

/// {iterate_without_last} returns a container adapter usable in a range-based
/// "for" statement for iterating all elements without the last in a forward
/// order. It performs a check whether the container is empty.
///
/// Example:
///
///   std::vector<int> v = ...;
///   for (int i : base::iterate_without_last(v)) {
///     // iterates through v front to --back
///   }
///
/// The signature avoids binding to temporaries, see the remark in {Reversed}.
pub unsafe fn iterate_without_last<T: Copy>(t: *mut iterator_range<T>) -> iterator_range<T>
where
    T: Dec,
{
    let mut new_end = end_ref_iterator_range::<T>(t);
    make_iterator_range::<T>(begin_ref_iterator_range::<T>(t), *<T as Dec>::dec(&raw mut new_end))
}

pub unsafe fn iterate_without_last_t<T: Copy>(t: *const iterator_range<T>) -> iterator_range<T>
where
    T: Dec,
{
    let mut range_copy =
        iterator_range::<T>::with_begin(iterator_range::<T>::begin_2(t), iterator_range::<T>::end_2(t));
    iterate_without_last::<T>(&raw mut range_copy)
}

/// TupleIterator is an iterator wrapping around multiple iterators. It is use by
/// the `zip` function below to iterate over multiple containers at once.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleIterator<Iterators0, Iterators1> {
    pub its: tuple_2<Iterators0, Iterators1>,
}

#[cfg(feature = "v8")]
pub type TupleIteratorMapRef = TupleIterator<*const MapRef, *const OptionalRef<ObjectRef>>;

impl<Iterators0: Copy, Iterators1: Copy> TupleIterator<Iterators0, Iterators1> {
    #[inline]
    pub unsafe fn new(its: Iterators0, its_2: Iterators1) -> Self {
        Self { its: tuple_2::<Iterators0, Iterators1>::with_u(its, its_2) }
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self
    where
        TupleIteratorIncClosure<Iterators0, Iterators1>:
            Call<*mut Iterators0, *mut Iterators1, Iterators0, Iterators1, 0, 0, 0, 0>,
    {
        apply_2::<
            *mut TupleIteratorIncClosure<Iterators0, Iterators1>,
            *mut tuple_2<Iterators0, Iterators1>,
            TupleIteratorIncClosure<Iterators0, Iterators1>,
            *mut tuple_2<Iterators0, Iterators1>,
            0,
            0,
            0,
            0,
            Iterators0,
            Iterators1,
        >(
            &mut TupleIteratorIncClosure::<Iterators0, Iterators1> { _empty: 0, _of: std::marker::PhantomData },
            &raw mut (*this).its,
        );
        this
    }

    #[inline]
    pub unsafe fn ne(this: *const Self, other: *const Self) -> bool
    where
        Self: NotEqualImpl,
    {
        <Self as NotEqualImpl>::not_equal_impl(
            this,
            other,
            IntegerSequence0::<usize> { _empty: 0, _of: std::marker::PhantomData },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleIteratorIncClosure<Iterators0, Iterators1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Iterators0, Iterators1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleIteratorDerefClosure<Iterators0, Iterators1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Iterators0, Iterators1)>,
}

#[cfg(feature = "v8")]
pub type TupleIteratorIncClosureMapRef = TupleIteratorIncClosure<*const MapRef, *const OptionalRef<ObjectRef>>;

pub trait Call<T, U, ops_auto0, ops_auto1, const N: i32, const M: i32, const K: i32, const L: i32>: Sized {
    unsafe fn call(this: *const Self, ops: T, ops_2: U);
}

#[cfg(feature = "v8")]
impl
    Call<
        *mut *const MapRef,
        *mut *const OptionalRef<ObjectRef>,
        *const MapRef,
        *const OptionalRef<ObjectRef>,
        0,
        0,
        0,
        0,
    > for TupleIteratorIncClosureMapRef
{
    #[inline(always)]
    unsafe fn call(this: *const Self, iterators: *mut *const MapRef, iterators_2: *mut *const OptionalRef<ObjectRef>) {
        TupleIteratorIncClosureMapRef::call(this, iterators, iterators_2)
    }
}

#[cfg(feature = "v8")]
impl
    Call<
        *mut TreeConstIteratorBlock,
        *mut *mut *mut graph::Block,
        TreeConstIteratorBlock,
        *mut *mut graph::Block,
        0,
        0,
        0,
        0,
    > for TupleIteratorIncClosure<TreeConstIteratorBlock, *mut *mut graph::Block>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        iterators: *mut TreeConstIteratorBlock,
        iterators_2: *mut *mut *mut graph::Block,
    ) {
        TupleIteratorIncClosure::<TreeConstIteratorBlock, *mut *mut graph::Block>::call(this, iterators, iterators_2)
    }
}

#[cfg(feature = "v8")]
pub type TupleIteratorDerefClosureMapRef = TupleIteratorDerefClosure<*const MapRef, *const OptionalRef<ObjectRef>>;

#[cfg(feature = "v8")]
impl
    explore::Call<
        *const MapRef,
        *const OptionalRef<ObjectRef>,
        TupleOptionalObjectRef,
        *const MapRef,
        *const OptionalRef<ObjectRef>,
        0,
        0,
        0,
        0,
        0,
        0,
    > for TupleIteratorDerefClosureMapRef
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        this_iterators: *const MapRef,
        this_iterators_2: *const OptionalRef<ObjectRef>,
    ) -> TupleOptionalObjectRef {
        TupleIteratorDerefClosureMapRef::call(this, this_iterators, this_iterators_2)
    }
}

#[cfg(feature = "v8")]
impl
    explore::Call<
        *const TreeConstIteratorBlock,
        *mut *mut graph::Block,
        tuple_2<*const *const graph::Block, *mut *mut graph::Block>,
        TreeConstIteratorBlock,
        *mut *mut graph::Block,
        0,
        0,
        0,
        0,
        0,
        0,
    > for TupleIteratorDerefClosure<TreeConstIteratorBlock, *mut *mut graph::Block>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        this_iterators: *const TreeConstIteratorBlock,
        this_iterators_2: *mut *mut graph::Block,
    ) -> tuple_2<*const *const graph::Block, *mut *mut graph::Block> {
        TupleIteratorDerefClosure::<TreeConstIteratorBlock, *mut *mut graph::Block>::call(
            this,
            this_iterators,
            this_iterators_2,
        )
    }
}

pub trait NotEqualImpl: Sized {
    unsafe fn not_equal_impl(this: *const Self, other: *const Self, p2: IntegerSequence0<usize>) -> bool;
}

#[cfg(feature = "v8")]
impl NotEqualImpl for TupleIteratorMapRef {
    #[inline(always)]
    unsafe fn not_equal_impl(this: *const Self, other: *const Self, p2: IntegerSequence0<usize>) -> bool {
        TupleIteratorMapRef::not_equal_impl(this, other, p2)
    }
}

#[cfg(feature = "v8")]
impl NotEqualImpl for TupleIterator<TreeConstIteratorBlock, *mut *mut graph::Block> {
    #[inline(always)]
    unsafe fn not_equal_impl(this: *const Self, other: *const Self, p2: IntegerSequence0<usize>) -> bool {
        TupleIterator::<TreeConstIteratorBlock, *mut *mut graph::Block>::not_equal_impl(this, other, p2)
    }
}
