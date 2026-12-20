// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/iterator.h

use crate::lib::iterator;
use crate::lib::algorithm::CallWithOps;
use crate::lib::iterator::{
    __wrap_iter, begin_mut_iterator_range, end_mut_iterator_range, make_reverse_iterator, rbegin, rbegin_mut_2, rend,
    rend_mut_2, reverse_iterator,
};
use crate::lib::tree::{__tree_const_iterator, __tree_node};
use crate::lib::tuple::{GetBlock, GetBlock_2, apply_2, tuple_2_2, tuple_2_3};
use crate::lib::type_traits::CallWith2Ops_2;
use crate::lib::utility::{integer_sequence_2, pair};
#[cfg(feature = "v8")]
use crate::lib::ranges::transform_view_iterator;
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

impl<ForwardIterator: Copy> iterator::Rbegin<ForwardIterator> for iterator_range<ForwardIterator> {
    #[inline(always)]
    unsafe fn rbegin(this: *const Self) -> reverse_iterator<ForwardIterator> {
        iterator_range::<ForwardIterator>::rbegin(this)
    }
}

impl<ForwardIterator: Copy> iterator::Rend<ForwardIterator> for iterator_range<ForwardIterator> {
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
    T: Rbegin<U, V> + Rend<U, V>,
{
    make_iterator_range::<U>(<T as Rbegin<U, V>>::rbegin(t), <T as Rend<U, V>>::rend(t))
}

pub unsafe fn reversed_array<T: Copy>(t: *const [T; 6]) -> iterator_range<reverse_iterator<*const T>> {
    make_iterator_range::<reverse_iterator<*const T>>(rbegin::<T>(t), rend::<T>(t))
}

pub unsafe fn reversed_ref<T: Copy, U: Copy>(t: *mut T) -> iterator_range<reverse_iterator<U>>
where
    T: iterator::Rbegin<U> + iterator::Rend<U>,
{
    make_iterator_range::<reverse_iterator<U>>(rbegin_mut_2::<T, U>(t), rend_mut_2::<T, U>(t))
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
pub unsafe fn reversed_iterator_range<T: Copy, T_2: Copy>(t: T) -> iterator_range<reverse_iterator<T_2>>
where
    T: Rbegin<reverse_iterator<T_2>, iterator_range<T_2>> + Rend<reverse_iterator<T_2>, iterator_range<T_2>>,
{
    make_iterator_range::<reverse_iterator<T_2>>(
        <T as Rbegin<reverse_iterator<T_2>, iterator_range<T_2>>>::rbegin(t),
        <T as Rend<reverse_iterator<T_2>, iterator_range<T_2>>>::rend(t),
    )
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
    let mut new_end = end_mut_iterator_range::<T>(t);
    make_iterator_range::<T>(begin_mut_iterator_range::<T>(t), *<T as Dec>::dec(&raw mut new_end))
}

pub unsafe fn iterate_without_last<T: Copy>(t: *const iterator_range<T>) -> iterator_range<T>
where
    T: Dec,
{
    let mut range_copy =
        iterator_range::<T>::with_begin(iterator_range::<T>::begin_2(t), iterator_range::<T>::end_2(t));
    iterate_without_last_mut::<T>(&raw mut range_copy)
}

/// TupleIterator is an iterator wrapping around multiple iterators. It is use by
/// the `zip` function below to iterate over multiple containers at once.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleIterator<Iterators0, Iterators1, T = TupleBlockTreeConstIterator> {
    pub its: T,
    pub _of: std::marker::PhantomData<(Iterators0, Iterators1)>,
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
            _of: std::marker::PhantomData,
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
            *mut IncClosure<Iterators0, Iterators1>,
            *mut T,
            IncClosure<Iterators0, Iterators1>,
            *mut T,
            0,
            0,
            0,
            0,
            0,
            0,
            Iterators0,
            Iterators1,
            Iterators0,
            Iterators1,
        >(
            &mut IncClosure::<Iterators0, Iterators1> { _empty: 0, _of: std::marker::PhantomData }, &raw mut (*this).its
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
            integer_sequence_2::<usize> { _empty: 0, _of: std::marker::PhantomData },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncClosure<Iterators0, Iterators1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Iterators0, Iterators1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DerefClosure<Iterators0, Iterators1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Iterators0, Iterators1)>,
}

pub trait New<T, U, _Up0, _Up1>: Sized {
    unsafe fn new(__u: T, __u_2: U) -> Self;
}

#[cfg(feature = "v8")]
pub type IncClosureBlock =
    IncClosure<__tree_const_iterator<*const Block, *mut __tree_node<*const Block, *const Block>>, *mut *mut Block>;

#[cfg(feature = "v8")]
rt::forward!(IncClosure<*const MapRef, *const OptionalObjectRef> as CallWith2Ops_2<*mut *const MapRef, *mut *const OptionalObjectRef, *const MapRef, *const OptionalObjectRef, 0, 0, 0, 0, 0, 0, ()>: call(this: *const Self, iterators: *mut *const MapRef, iterators_2: *mut *const OptionalObjectRef) = IncClosure::<*const MapRef, *const OptionalObjectRef>::call);
#[cfg(feature = "v8")]
rt::forward!(IncClosureBlock as CallWith2Ops_2<*mut __tree_const_iterator<*const Block, *mut __tree_node<*const Block, *const Block>>, *mut *mut *mut Block, __tree_const_iterator<*const Block, *mut __tree_node<*const Block, *const Block>>, *mut *mut Block, 0, 0, 0, 0, 0, 0, ()>: call(this: *const Self, iterators: *mut __tree_const_iterator<*const Block, *mut __tree_node<*const Block, *const Block>>, iterators_2: *mut *mut *mut Block) = Self::call);

pub trait NotEqualImpl: Sized {
    unsafe fn not_equal_impl(this: *const Self, other: *const Self, p2: integer_sequence_2<usize>) -> bool;
}

#[cfg(feature = "v8")]
pub type DerefClosureBlock =
    DerefClosure<__tree_const_iterator<*const Block, *mut __tree_node<*const Block, *const Block>>, *mut *mut Block>;

#[cfg(feature = "v8")]
rt::forward!(DerefClosure<*const MapRef, *const OptionalObjectRef> as CallWithOps<*const MapRef, *const OptionalObjectRef, tuple_2_2<*const MapRef, *const OptionalObjectRef>, *const MapRef, *const OptionalObjectRef, (), 0, 0, 0, 0, 0, 0, ()>: call(this: *const Self, this_iterators: *const MapRef, this_iterators_2: *const OptionalObjectRef) -> tuple_2_2<*const MapRef, *const OptionalObjectRef> = DerefClosure::<*const MapRef, *const OptionalObjectRef>::call);
#[cfg(feature = "v8")]
rt::forward!(DerefClosureBlock as CallWithOps<*const __tree_const_iterator<*const Block, *mut __tree_node<*const Block, *const Block>>, *mut *mut Block, tuple_2_3<*const *const Block, *mut *mut Block>, __tree_const_iterator<*const Block, *mut __tree_node<*const Block, *const Block>>, *mut *mut Block, (), 0, 0, 0, 0, 0, 0, ()>: call(this: *const Self, this_iterators: *const __tree_const_iterator<*const Block, *mut __tree_node<*const Block, *const Block>>, this_iterators_2: *mut *mut Block) -> tuple_2_3<*const *const Block, *mut *mut Block> = Self::call);
#[cfg(feature = "v8")]
rt::forward!(TupleIteratorMapRef as NotEqualImpl: not_equal_impl(this: *const Self, other: *const Self, p2: integer_sequence_2<usize>) -> bool = Self::not_equal_impl);
#[cfg(feature = "v8")]
rt::forward!(TupleIteratorBlock as NotEqualImpl: not_equal_impl(this: *const Self, other: *const Self, p2: integer_sequence_2<usize>) -> bool = Self::not_equal_impl);
