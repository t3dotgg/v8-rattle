// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/iterator.h

use std::marker::PhantomData;
use crate::lib::iterator::{__wrap_iter, make_reverse_iterator, rbegin, rbegin_value, rend, rend_value, reverse_iterator};
use crate::lib::memory::allocator;
use crate::lib::tree::{__tree_const_iterator, __tree_node};
use crate::lib::tuple::{GetMapRef, GetMapRef_2, apply_5, tuple_2};
use crate::lib::type_traits::{CallWith2Iterators, CallWith2ThisIterators};
use crate::lib::utility::{integer_sequence_2, pair};
use crate::lib::vector::vector;
#[cfg(feature = "v8")]
use crate::lib::ranges::transform_view_iterator;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::{MapRef, OptionalObjectRef};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::{Block, OpIndexIterator, OperationIterator};
#[cfg(feature = "v8")]
use crate::src::copies::base::iterator::{iterate_without_last_op_index_iterator, iterate_without_last_operation};
#[cfg(feature = "v8")]
use crate::src::copies::lib::tuple::TupleBlockTreeConstIterator;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{
    ArgsFromToClosure, Call, CallForwardVarargs, CallKnownApiFunction, CallKnownBuiltin, CallKnownJSFunction, CallSelf,
    Construct, ConstructForwardVarargs,
};
use rt::{Place as _, Ptr, Text as _};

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

pub type IteratorRangeStr = iterator_range<reverse_iterator<__wrap_iter<Ptr<pair<Ptr<i8>, i32>>>>>;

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
    pub unsafe fn begin_2(self) -> ForwardIterator { self.begin }

    #[inline]
    pub unsafe fn begin(&self) -> ForwardIterator { self.begin }

    #[inline]
    pub unsafe fn end_2(self) -> ForwardIterator { self.end }

    #[inline]
    pub unsafe fn end(&self) -> ForwardIterator { self.end }

    #[inline]
    pub unsafe fn cbegin(self) -> ForwardIterator { self.begin }

    #[inline]
    pub unsafe fn cend(self) -> ForwardIterator { self.end }

    #[inline]
    pub unsafe fn rbegin(&self) -> reverse_iterator<ForwardIterator> { make_reverse_iterator(self.end) }

    #[inline]
    pub unsafe fn rbegin_2(self) -> reverse_iterator<ForwardIterator> { make_reverse_iterator(self.end) }

    #[inline]
    pub unsafe fn rend(&self) -> reverse_iterator<ForwardIterator> { make_reverse_iterator(self.begin) }

    #[inline]
    pub unsafe fn rend_2(self) -> reverse_iterator<ForwardIterator> { make_reverse_iterator(self.begin) }
}

impl<T: Copy> iterator_range<Ptr<T>> {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.cbegin() == self.cend() }

    #[inline]
    pub unsafe fn size(self) -> isize { rt::ptr_diff(self.cend(), self.cbegin()) }
}

pub unsafe fn make_iterator_range<ForwardIterator: Copy>(
    begin: ForwardIterator,
    end: ForwardIterator,
) -> iterator_range<ForwardIterator> {
    iterator_range::with_begin(begin, end)
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DerefPtrIterator {
    pub ptr: Ptr<Ptr<Block>>,
}

#[cfg(feature = "v8")]
impl DerefPtrIterator {
    #[inline]
    pub unsafe fn new(ptr: Ptr<Ptr<Block>>) -> Self { Self { ptr } }

    #[inline]
    pub unsafe fn deref(self) -> Ptr<Block> { *self.ptr }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.m().ptr = self.ptr.add(1);
        self.p()
    }

    #[inline]
    pub unsafe fn dec(&self) -> Ptr<Self> {
        self.m().ptr = self.ptr.sub(1);
        self.p()
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.ptr == other.ptr }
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
    T: Rbegin<U, V> + Rend<U, V>,
{
    make_iterator_range::<U>(<T as Rbegin<U, V>>::rbegin(t), <T as Rend<U, V>>::rend(t))
}

pub unsafe fn reversed_vector<T: Copy>(
    t: Ptr<vector<T, allocator<T>>>,
) -> iterator_range<reverse_iterator<__wrap_iter<Ptr<T>>>> {
    make_iterator_range::<reverse_iterator<__wrap_iter<Ptr<T>>>>(rbegin_value(t), rend_value(t))
}

pub unsafe fn reversed_array<T: Copy>(t: Ptr<[T; 6]>) -> iterator_range<reverse_iterator<Ptr<T>>> {
    make_iterator_range(rbegin(t), rend(t))
}

pub trait Rbegin<T, _Cp>: Sized {
    unsafe fn rbegin(__c: Self) -> T;
}

pub trait Rend<T, _Cp>: Sized {
    unsafe fn rend(__c: Self) -> T;
}

/// This overload of `reversed` is safe even when the argument is a temporary,
/// because we rely on the wrapped iterators instead of the `iterator_range`
/// object itself.
pub unsafe fn reversed_iterator_range<T_2: Copy, T: Copy>(t: T) -> iterator_range<reverse_iterator<T_2>>
where
    T: RbeginOpIndexIterator<T_2, iterator_range<T_2>> + RendOpIndexIterator<T_2, iterator_range<T_2>>,
{
    make_iterator_range(
        <T as RbeginOpIndexIterator<T_2, iterator_range<T_2>>>::rbegin(t),
        <T as RendOpIndexIterator<T_2, iterator_range<T_2>>>::rend(t),
    )
}

pub trait RbeginOpIndexIterator<T, _Cp>: Sized {
    unsafe fn rbegin(__c: Self) -> reverse_iterator<T>;
}

pub trait RendOpIndexIterator<T, _Cp>: Sized {
    unsafe fn rend(__c: Self) -> reverse_iterator<T>;
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<iterator_range<OpIndexIterator>> as IterateWithoutLast<OpIndexIterator>: iterate_without_last(t: Self) -> iterator_range<OpIndexIterator> = iterate_without_last_op_index_iterator);
#[cfg(feature = "v8")]
rt::forward!(Ptr<iterator_range<OperationIterator>> as IterateWithoutLast<OperationIterator>: iterate_without_last(t: Self) -> iterator_range<OperationIterator> = iterate_without_last_operation);

pub trait IterateWithoutLast<T>: Sized {
    unsafe fn iterate_without_last(t: Self) -> iterator_range<T>;
}

pub unsafe fn iterate_without_last<T: Copy>(t: Ptr<iterator_range<T>>) -> iterator_range<T>
where
    Ptr<iterator_range<T>>: IterateWithoutLast<T>,
{
    let mut range_copy = iterator_range::with_begin(t.begin(), t.end());
    <Ptr<iterator_range<T>> as IterateWithoutLast<T>>::iterate_without_last(range_copy.p())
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
    TupleIterator<Ptr<MapRef>, Ptr<OptionalObjectRef>, tuple_2<Ptr<MapRef>, Ptr<OptionalObjectRef>>>;

#[cfg(feature = "v8")]
pub type TupleIteratorBlock =
    TupleIterator<__tree_const_iterator<Ptr<Block>, Ptr<__tree_node<Ptr<Block>, Ptr<Block>>>>, Ptr<Ptr<Block>>>;

#[cfg(feature = "v8")]
impl<Iterators0: Copy, T: Copy, U: Copy> TupleIterator<Iterators0, Ptr<T>, U> {
    #[inline]
    pub unsafe fn new(its: Iterators0, its_2: Ptr<T>) -> Self
    where
        U: New<Iterators0, Ptr<T>, Ptr<Iterators0>, Ptr<Ptr<T>>>,
    {
        Self { its: <U as New<Iterators0, Ptr<T>, Ptr<Iterators0>, Ptr<Ptr<T>>>>::new(its, its_2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self>
    where
        IncClosure<Iterators0, Ptr<T>>: CallWith2Iterators<Iterators0, T>,
        Ptr<U>: GetMapRef<Iterators0, Ptr<T>> + GetMapRef_2<Ptr<T>, Iterators0>,
    {
        apply_5::<_, _, Ptr<IncClosure<Iterators0, Ptr<T>>>, _, _, _, _, _, _, _, _, _>(
            Ptr::to(&mut IncClosure::<Iterators0, Ptr<T>> { _empty: 0, _of: PhantomData }),
            self.its.p(),
        );
        self.p()
    }

    #[inline]
    pub unsafe fn ne(&self, other: Ptr<Self>) -> bool
    where
        Self: NotEqualImpl,
    {
        <Self as NotEqualImpl>::not_equal_impl(self, other, integer_sequence_2::<usize> { _empty: 0, _of: PhantomData })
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

pub trait New<T, U, _U1, _U2>: Sized {
    unsafe fn new(__u1: T, __u2: U) -> Self;
}

#[cfg(feature = "v8")]
pub type IncClosureBlock =
    IncClosure<__tree_const_iterator<Ptr<Block>, Ptr<__tree_node<Ptr<Block>, Ptr<Block>>>>, Ptr<Ptr<Block>>>;

#[cfg(feature = "v8")]
rt::forward!(IncClosure<Ptr<MapRef>, Ptr<OptionalObjectRef>> as CallWith2Iterators<Ptr<MapRef>, OptionalObjectRef>: call(&self, iterators: Ptr<Ptr<MapRef>>, iterators_2: Ptr<Ptr<OptionalObjectRef>>) = Self::call);
#[cfg(feature = "v8")]
rt::forward!(IncClosureBlock as CallWith2Iterators<__tree_const_iterator<Ptr<Block>, Ptr<__tree_node<Ptr<Block>, Ptr<Block>>>>, Ptr<Block>>: call(&self, iterators: Ptr<__tree_const_iterator<Ptr<Block>, Ptr<__tree_node<Ptr<Block>, Ptr<Block>>>>>, iterators_2: Ptr<Ptr<Ptr<Block>>>) = Self::call);

pub trait NotEqualImpl: Sized {
    unsafe fn not_equal_impl(&self, other: Ptr<Self>, p2: integer_sequence_2<usize>) -> bool;
}

#[cfg(feature = "v8")]
pub type DerefClosureBlock =
    DerefClosure<__tree_const_iterator<Ptr<Block>, Ptr<__tree_node<Ptr<Block>, Ptr<Block>>>>, Ptr<Ptr<Block>>>;

#[cfg(feature = "v8")]
rt::forward!(DerefClosure<Ptr<MapRef>, Ptr<OptionalObjectRef>> as CallWith2ThisIterators<MapRef, OptionalObjectRef, MapRef>: call(&self, this_iterators: Ptr<MapRef>, this_iterators_2: Ptr<OptionalObjectRef>) -> tuple_2<Ptr<MapRef>, Ptr<OptionalObjectRef>> = Self::call);
#[cfg(feature = "v8")]
rt::forward!(DerefClosureBlock as CallWith2ThisIterators<__tree_const_iterator<Ptr<Block>, Ptr<__tree_node<Ptr<Block>, Ptr<Block>>>>, Ptr<Block>, Ptr<Block>>: call(&self, this_iterators: Ptr<__tree_const_iterator<Ptr<Block>, Ptr<__tree_node<Ptr<Block>, Ptr<Block>>>>>, this_iterators_2: Ptr<Ptr<Block>>) -> tuple_2<Ptr<Ptr<Block>>, Ptr<Ptr<Block>>> = Self::call);
#[cfg(feature = "v8")]
rt::forward!(TupleIteratorMapRef as NotEqualImpl: not_equal_impl(&self, other: Ptr<TupleIteratorMapRef>, p2: integer_sequence_2<usize>) -> bool = Self::not_equal_impl);
#[cfg(feature = "v8")]
rt::forward!(TupleIteratorBlock as NotEqualImpl: not_equal_impl(&self, other: Ptr<TupleIteratorBlock>, p2: integer_sequence_2<usize>) -> bool = Self::not_equal_impl);
