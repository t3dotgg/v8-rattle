// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/iterator.h

use std::marker::PhantomData;
use crate::lib::iterator;
use crate::lib::algorithm::CallWithOps;
use crate::lib::iterator::{
    Rbegin_2, Rend_2, __wrap_iter, begin_mut_iterator_range, end_mut_iterator_range, make_reverse_iterator, rbegin,
    rbegin_mut_2, rbegin_mut_3, rbegin_value, rbegin_value_2, rend, rend_mut_2, rend_mut_3, rend_value, rend_value_2,
    reverse_iterator,
};
use crate::lib::tree::{__tree_const_iterator, __tree_node};
use crate::lib::tuple::{GetBlock, GetBlock_2, apply_2, tuple_2_2, tuple_2_3};
use crate::lib::type_traits::CallWith2Ops_2;
use crate::lib::utility::{integer_sequence_2, pair};
use crate::src::base::hashing::{Begin, End};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::Deref;
#[cfg(feature = "v8")]
use crate::lib::ranges::transform_view_iterator;
#[cfg(feature = "v8")]
use crate::src::codegen::reglist_base::{RegListBase, RegListBaseReverseIterator};
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::{MapRef, OptionalObjectRef};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::copies::lib::tuple::TupleBlockTreeConstIterator;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{
    ArgsFromToClosure, Call, CallForwardVarargs, CallKnownApiFunction, CallKnownBuiltin, CallKnownJSFunction, CallSelf,
    Construct, ConstructForwardVarargs,
};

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

pub type IteratorRangeStr = iterator_range<reverse_iterator<__wrap_iter<*const pair<*const i8, i32>>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeIterator_5 =
    iterator_range<reverse_iterator<transform_view_iterator<ArgsFromToClosure<4, CallSelf>>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeIterator_7 =
    iterator_range<reverse_iterator<transform_view_iterator<ArgsFromToClosure<4, CallKnownBuiltin>>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeIterator_6 =
    iterator_range<reverse_iterator<transform_view_iterator<ArgsFromToClosure<1, CallKnownApiFunction>>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeIterator_3 =
    iterator_range<reverse_iterator<transform_view_iterator<ArgsFromToClosure<3, ConstructForwardVarargs>>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeIterator_4 =
    iterator_range<reverse_iterator<transform_view_iterator<ArgsFromToClosure<4, CallKnownJSFunction>>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeIterator =
    iterator_range<reverse_iterator<transform_view_iterator<ArgsFromToClosure<2, CallForwardVarargs>>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeIterator_8 =
    iterator_range<reverse_iterator<transform_view_iterator<ArgsFromToClosure<3, Construct>>>>;

#[cfg(feature = "v8")]
pub type IteratorRangeIterator_2 =
    iterator_range<reverse_iterator<transform_view_iterator<ArgsFromToClosure<2, Call>>>>;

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
    pub unsafe fn rbegin(this: *const Self) -> reverse_iterator<ForwardIterator> { make_reverse_iterator((*this).end) }

    #[inline]
    pub unsafe fn rbegin_2(self) -> reverse_iterator<ForwardIterator> { make_reverse_iterator(self.end) }

    #[inline]
    pub unsafe fn rend(this: *const Self) -> reverse_iterator<ForwardIterator> { make_reverse_iterator((*this).begin) }

    #[inline]
    pub unsafe fn rend_2(self) -> reverse_iterator<ForwardIterator> { make_reverse_iterator(self.begin) }
}

impl<T: Copy> iterator_range<*mut T> {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.cbegin() == self.cend() }

    #[inline]
    pub unsafe fn size(self) -> isize { rt::ptr_diff(self.cend(), self.cbegin()) }
}

impl<ForwardIterator: Copy> Begin<ForwardIterator> for iterator_range<ForwardIterator> {
    #[inline(always)]
    unsafe fn begin(this: Self) -> ForwardIterator { iterator_range::<ForwardIterator>::begin(this) }
}

impl<ForwardIterator: Copy> End<ForwardIterator> for iterator_range<ForwardIterator> {
    #[inline(always)]
    unsafe fn end(this: Self) -> ForwardIterator { iterator_range::<ForwardIterator>::end(this) }
}

impl<ForwardIterator: Copy> iterator::Rbegin<ForwardIterator> for iterator_range<ForwardIterator> {
    #[inline(always)]
    unsafe fn rbegin(this: *const Self) -> reverse_iterator<ForwardIterator> {
        iterator_range::<ForwardIterator>::rbegin(this)
    }
}

impl<ForwardIterator: Copy> Rbegin_2<reverse_iterator<ForwardIterator>> for iterator_range<ForwardIterator> {
    #[inline(always)]
    unsafe fn rbegin(this: Self) -> reverse_iterator<ForwardIterator> {
        iterator_range::<ForwardIterator>::rbegin_2(this)
    }
}

impl<ForwardIterator: Copy> iterator::Rend<ForwardIterator> for iterator_range<ForwardIterator> {
    #[inline(always)]
    unsafe fn rend(this: *const Self) -> reverse_iterator<ForwardIterator> {
        iterator_range::<ForwardIterator>::rend(this)
    }
}

impl<ForwardIterator: Copy> Rend_2<reverse_iterator<ForwardIterator>> for iterator_range<ForwardIterator> {
    #[inline(always)]
    unsafe fn rend(this: Self) -> reverse_iterator<ForwardIterator> { iterator_range::<ForwardIterator>::rend_2(this) }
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

impl<T: Copy> Deref<T, 0> for DerefPtrIterator<T> {
    #[inline(always)]
    unsafe fn deref(this: Self) -> T { DerefPtrIterator::<T>::deref(this) }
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
pub unsafe fn reversed<T: Copy, U: Copy, V: Copy>(t: T) -> iterator_range<reverse_iterator<U>>
where
    T: Rbegin<U, V> + Rend<U, V>,
{
    make_iterator_range::<reverse_iterator<U>>(<T as Rbegin<U, V>>::rbegin(t), <T as Rend<U, V>>::rend(t))
}

#[cfg(feature = "v8")]
pub unsafe fn reversed_reg_list_base<T: Copy>(t: RegListBase<T>) -> iterator_range<RegListBaseReverseIterator<T>> {
    make_iterator_range::<RegListBaseReverseIterator<T>>(rbegin_value_2(t), rend_value_2(t))
}

pub unsafe fn reversed_array<T: Copy>(t: *const [T; 6]) -> iterator_range<reverse_iterator<*const T>> {
    make_iterator_range(rbegin(t), rend(t))
}

pub unsafe fn reversed_ref_2<T: Copy, U: Copy>(t: *mut T) -> iterator_range<reverse_iterator<U>>
where
    T: iterator::Rbegin<U> + iterator::Rend<U>,
{
    make_iterator_range(rbegin_mut_3::<_, U>(t), rend_mut_3::<_, U>(t))
}

pub unsafe fn reversed_ref<T: Copy, U: Copy>(t: T) -> iterator_range<U>
where
    T: Rbegin_2<U> + Rend_2<U>,
{
    make_iterator_range(rbegin_mut_2::<_, U>(t), rend_mut_2::<_, U>(t))
}

pub trait Rbegin<T, _Cp>: Sized {
    unsafe fn rbegin(__c: Self) -> reverse_iterator<T>;
}

pub trait Rend<T, _Cp>: Sized {
    unsafe fn rend(__c: Self) -> reverse_iterator<T>;
}

/// This overload of `reversed` is safe even when the argument is a temporary,
/// because we rely on the wrapped iterators instead of the `iterator_range`
/// object itself.
pub unsafe fn reversed_iterator_range_block<T: Copy>(
    t: iterator_range<DerefPtrIterator<T>>,
) -> iterator_range<reverse_iterator<DerefPtrIterator<T>>> {
    make_iterator_range::<reverse_iterator<DerefPtrIterator<T>>>(rbegin_value_2(t), rend_value_2(t))
}

pub unsafe fn reversed_iterator_range<T: Copy>(t: *const iterator_range<T>) -> iterator_range<reverse_iterator<T>> {
    make_iterator_range::<reverse_iterator<T>>(rbegin_value(t), rend_value(t))
}

pub trait Dec: Sized {
    unsafe fn dec(this: *mut Self) -> *mut Self;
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
pub unsafe fn iterate_without_last_mut<T: Copy>(t: *mut iterator_range<T>) -> iterator_range<T>
where
    T: Dec,
{
    // DCHECK_NE(std::begin(t), std::end(t));
    let mut new_end = end_mut_iterator_range(t);
    make_iterator_range(begin_mut_iterator_range(t), *<T as Dec>::dec(&raw mut new_end))
}

pub unsafe fn iterate_without_last<T: Copy>(t: *const iterator_range<T>) -> iterator_range<T>
where
    T: Dec,
{
    let mut range_copy = iterator_range::with_begin(iterator_range::begin_2(t), iterator_range::end_2(t));
    iterate_without_last_mut(&raw mut range_copy)
}

/// TupleIterator is an iterator wrapping around multiple iterators. It is use by
/// the `zip` function below to iterate over multiple containers at once.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleIterator<Iterators0, Iterators1, T = TupleBlockTreeConstIterator> {
    pub its: T,
    pub _of: PhantomData<(Iterators0, Iterators1)>,
}

#[cfg(feature = "v8")]
pub type TupleIteratorMapRef =
    TupleIterator<*const MapRef, *const OptionalObjectRef, tuple_2_2<*const MapRef, *const OptionalObjectRef>>;

#[cfg(feature = "v8")]
pub type TupleIteratorBlock =
    TupleIterator<__tree_const_iterator<*const Block, *mut __tree_node<*const Block, *const Block>>, *mut *mut Block>;

#[cfg(feature = "v8")]
impl<Iterators0: Copy, Iterators1: Copy, T: Copy> TupleIterator<Iterators0, Iterators1, T> {
    #[inline]
    pub unsafe fn new(its: Iterators0, its_2: Iterators1) -> Self
    where
        T: New<Iterators0, Iterators1, *mut Iterators0, *mut Iterators1>,
    {
        Self {
            its: <T as New<Iterators0, Iterators1, *mut Iterators0, *mut Iterators1>>::new(its, its_2),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self
    where
        IncClosure<Iterators0, Iterators1>:
            CallWith2Ops_2<*mut Iterators0, *mut Iterators1, Iterators0, Iterators1, 0, 0, 0, 0, 0, 0, ()>,
        *mut T: GetBlock<Iterators0, Iterators1> + GetBlock_2<Iterators1, Iterators0>,
    {
        apply_2::<
            _,
            _,
            *mut IncClosure<Iterators0, Iterators1>,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            Iterators0,
            Iterators1,
            Iterators0,
            Iterators1,
        >(&mut IncClosure::<Iterators0, Iterators1> { _empty: 0, _of: PhantomData }, &raw mut (*this).its);
        this
    }

    #[inline]
    pub unsafe fn ne(this: *const Self, other: *const Self) -> bool
    where
        Self: NotEqualImpl,
    {
        <Self as NotEqualImpl>::not_equal_impl(this, other, integer_sequence_2::<usize> { _empty: 0, _of: PhantomData })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncClosure<Iterators0, Iterators1> {
    pub _empty: u8,
    pub _of: PhantomData<(Iterators0, Iterators1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DerefClosure<Iterators0, Iterators1> {
    pub _empty: u8,
    pub _of: PhantomData<(Iterators0, Iterators1)>,
}

pub trait New<T, U, _Up0, _Up1>: Sized {
    unsafe fn new(__u: T, __u_2: U) -> Self;
}

#[cfg(feature = "v8")]
pub type IncClosureBlock =
    IncClosure<__tree_const_iterator<*const Block, *mut __tree_node<*const Block, *const Block>>, *mut *mut Block>;

#[cfg(feature = "v8")]
rt::forward!(IncClosure<*const MapRef, *const OptionalObjectRef> as CallWith2Ops_2<*mut *const MapRef, *mut *const OptionalObjectRef, *const MapRef, *const OptionalObjectRef, 0, 0, 0, 0, 0, 0, ()>: call(this: *const Self, iterators: *mut *const MapRef, iterators_2: *mut *const OptionalObjectRef) = Self::call);
#[cfg(feature = "v8")]
rt::forward!(IncClosureBlock as CallWith2Ops_2<*mut __tree_const_iterator<*const Block, *mut __tree_node<*const Block, *const Block>>, *mut *mut *mut Block, __tree_const_iterator<*const Block, *mut __tree_node<*const Block, *const Block>>, *mut *mut Block, 0, 0, 0, 0, 0, 0, ()>: call(this: *const Self, iterators: *mut __tree_const_iterator<*const Block, *mut __tree_node<*const Block, *const Block>>, iterators_2: *mut *mut *mut Block) = Self::call);

pub trait NotEqualImpl: Sized {
    unsafe fn not_equal_impl(this: *const Self, other: *const Self, p2: integer_sequence_2<usize>) -> bool;
}

#[cfg(feature = "v8")]
pub type DerefClosureBlock =
    DerefClosure<__tree_const_iterator<*const Block, *mut __tree_node<*const Block, *const Block>>, *mut *mut Block>;

#[cfg(feature = "v8")]
rt::forward!(DerefClosure<*const MapRef, *const OptionalObjectRef> as CallWithOps<*const MapRef, *const OptionalObjectRef, tuple_2_2<*const MapRef, *const OptionalObjectRef>, *const MapRef, *const OptionalObjectRef, (), 0, 0, 0, 0, 0, 0, ()>: call(this: *const Self, this_iterators: *const MapRef, this_iterators_2: *const OptionalObjectRef) -> tuple_2_2<*const MapRef, *const OptionalObjectRef> = Self::call);
#[cfg(feature = "v8")]
rt::forward!(DerefClosureBlock as CallWithOps<*const __tree_const_iterator<*const Block, *mut __tree_node<*const Block, *const Block>>, *mut *mut Block, tuple_2_3<*const *const Block, *mut *mut Block>, __tree_const_iterator<*const Block, *mut __tree_node<*const Block, *const Block>>, *mut *mut Block, (), 0, 0, 0, 0, 0, 0, ()>: call(this: *const Self, this_iterators: *const __tree_const_iterator<*const Block, *mut __tree_node<*const Block, *const Block>>, this_iterators_2: *mut *mut Block) -> tuple_2_3<*const *const Block, *mut *mut Block> = Self::call);
#[cfg(feature = "v8")]
rt::forward!(TupleIteratorMapRef as NotEqualImpl: not_equal_impl(this: *const Self, other: *const Self, p2: integer_sequence_2<usize>) -> bool = Self::not_equal_impl);
#[cfg(feature = "v8")]
rt::forward!(TupleIteratorBlock as NotEqualImpl: not_equal_impl(this: *const Self, other: *const Self, p2: integer_sequence_2<usize>) -> bool = Self::not_equal_impl);
