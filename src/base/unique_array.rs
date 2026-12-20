// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/unique-array.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::fast::scope;
use crate::include::v8_local_handle::{Data, Size};
use crate::lib::iterator;
use crate::lib::algorithm::{Equal, EqualImpl, __equal_to, equal_with_last2, fill_n};
use crate::lib::functional::__identity;
use crate::lib::iterator::{__wrap_iter, data_array_const, reverse_iterator, size_array_3};
use crate::lib::memory::{
    DefaultDeleteArray, New_7, Release_2, Reset_2, Reset_4, UniquePtrArrayDefaultDelete, make_unique_for_overwrite,
    make_unique_for_overwrite_2, make_unique_with_n,
};
use crate::lib::span::{New, span};
use crate::src::base::iterator::{Rbegin, Rend};
#[cfg(feature = "v8")]
use crate::src::base::algorithm::{copy, copy_str};
#[cfg(feature = "v8")]
use crate::src::copies::base::unique_array;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;

/// A dynamically allocated `unique_ptr<T[]>` keeping track of the size. This is
/// analogous to std::dynarray or base::HeapArray in Chromium.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArray<T, U = *mut T> {
    pub data: UniquePtrArrayDefaultDelete<[T; 0], U>,
    pub length: usize,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy, U: Copy> UniqueArray<T, U> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        UniquePtrArrayDefaultDelete<[T; 0], U>: Reset_4,
    {
        UniquePtrArrayDefaultDelete::<[T; 0], U>::destroy(&raw mut (*this).data);
    }

    #[inline]
    pub unsafe fn new() -> Self
    where
        UniquePtrArrayDefaultDelete<[T; 0], U>: New_7<DefaultDeleteArray<[T; 0]>>,
    {
        Self {
            data: <UniquePtrArrayDefaultDelete<[T; 0], U> as New_7<DefaultDeleteArray<[T; 0]>>>::new(),
            length: 0,
            _of: std::marker::PhantomData,
        }
    }

    /// Move construction and move assignment from `UniqueArray<U>` to
    /// `UniqueArray<T>`, instantiable if `std::unique_ptr<U[]>` can be converted
    /// to `std::unique_ptr<T[]>`. Can also be used to convert `UniqueArray<T>` to
    /// `UniqueArray<const T>`.
    /// These also function as the standard move construction/assignment operator.
    /// `other` is left as an empty array.
    #[inline]
    pub unsafe fn construct(this: *mut Self, other: *mut Self)
    where
        UniquePtrArrayDefaultDelete<[T; 0], U>: New_7<DefaultDeleteArray<[T; 0]>> + Reset_2<U> + Release_2<U>,
    {
        (*this).data = <UniquePtrArrayDefaultDelete<[T; 0], U> as New_7<DefaultDeleteArray<[T; 0]>>>::new();
        (*this).length = 0;
        Self::assign(this, other);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *mut Self) -> *mut Self
    where
        UniquePtrArrayDefaultDelete<[T; 0], U>: Reset_2<U> + Release_2<U>,
    {
        UniquePtrArrayDefaultDelete::<[T; 0], U>::assign_move(&raw mut (*this).data, &raw mut (*other).data);
        (*this).length = (*other).length;
        (*other).length = 0;
        this
    }

    /// Returns the length of the array as a size_t.
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).length }

    /// Returns whether or not the array is empty.
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).length == 0 }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> U { (*this).data.get() }

    /// In addition to `begin`, do provide a `data()` accessor for API
    /// compatibility with other sequential containers.
    #[inline]
    pub unsafe fn data(this: *const Self) -> U { Self::begin(this) }

    /// Returns a `std::span<T>` view of the data in this array.
    #[inline]
    pub unsafe fn as_span(this: *const Self) -> span<T, U>
    where
        span<T, U>: New<U>,
    {
        <span<T, U> as New<U>>::new(Self::begin(this), Self::size(this))
    }

    /// Releases the backing data from this array and transfers ownership to the
    /// caller. This array will be empty afterwards.
    #[inline]
    pub unsafe fn release_data(this: *mut Self) -> UniquePtrArrayDefaultDelete<[T; 0], U>
    where
        UniquePtrArrayDefaultDelete<[T; 0], U>: Release_2<U>,
    {
        (*this).length = 0;
        UniquePtrArrayDefaultDelete::<[T; 0], U>::new_move(&raw mut (*this).data)
    }
}

impl<T: Copy> UniqueArray<T> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        T: rt::Destroy,
    {
        UniquePtrArrayDefaultDelete::<[T; 0], *mut T>::destroy_2(&raw mut (*this).data);
    }

    /// Allocates a new array of the specified size via the default allocator.
    /// Elements in the new array are value-initialized.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn make(ret: *mut Self, size: usize)
    where
        UniquePtrArrayDefaultDelete<[T; 0], *mut T>: rt::Destroy,
    {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        *ret = Self::with_data(make_unique_with_n::<T>(size), size);
    }

    /// Allocates a new array of the specified size via the default allocator and
    /// initializes all elements by assigning from `init`.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn make_with_init(ret: *mut Self, size: usize, init: T)
    where
        UniquePtrArrayDefaultDelete<[T; 0], *mut T>: rt::Destroy,
        Self: rt::Destroy,
    {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        Self::new_for_overwrite(ret, size);
        let _arr = rt::guard(ret);
        fill_n::<*mut T, usize, T>(Self::begin(ret), size, &raw const init);
        core::mem::forget(_arr);
    }

    /// Allocates a new array of the specified size via the default allocator.
    /// Elements in the new array are default-initialized.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn new_for_overwrite(ret: *mut Self, size: usize)
    where
        UniquePtrArrayDefaultDelete<[T; 0], *mut T>: rt::Destroy,
    {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        *ret = Self::with_data(make_unique_for_overwrite::<T>(size), size);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn new_for_overwrite_usize(ret: *mut Self, size: usize)
    where
        UniquePtrArrayDefaultDelete<[T; 0], *mut T>: rt::Destroy,
        T: scope::New,
    {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        *ret = Self::with_data(make_unique_for_overwrite_2::<T>(size), size);
    }

    /// Allocates a new array containing the specified collection of values.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn copied_from_data(ret: *mut Self, data: *const T, size: usize)
    where
        UniquePtrArrayDefaultDelete<[T; 0], *mut T>: rt::Destroy,
        Self: rt::Destroy,
    {
        Self::new_for_overwrite(ret, size);
        let _result = rt::guard(ret);
        copy_str::<T>(data, data.add(size), Self::begin(ret));
        core::mem::forget(_result);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn copied_from_data_ptr(ret: *mut Self, data: *const T, size: usize)
    where
        UniquePtrArrayDefaultDelete<[T; 0], *mut T>: rt::Destroy,
        Self: rt::Destroy,
    {
        Self::new_for_overwrite(ret, size);
        let _result = rt::guard(ret);
        copy::<T>(data, data.add(size), Self::begin(ret));
        core::mem::forget(_result);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn assign_3(this: *mut Self, other: *mut Self) -> *mut Self
    where
        T: rt::Destroy,
    {
        UniquePtrArrayDefaultDelete::<[T; 0], *mut T>::assign_move_array_unique_ptr_move(
            &raw mut (*this).data,
            &raw mut (*other).data,
        );
        (*this).length = (*other).length;
        (*other).length = 0;
        this
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> *mut T { Self::begin(this).add((*this).length) }

    /// Access individual array elements - checks bounds in debug mode.
    #[inline]
    pub unsafe fn index(this: *const Self, index: usize) -> *mut T { (*this).data.index(index) }

    #[inline]
    pub unsafe fn index_3(this: *const Self, index: usize) -> *mut T {
        UniquePtrArrayDefaultDelete::<[T; 0], *mut T>::index_3(&raw const (*this).data, index)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn subspan(this: *const Self, offset: usize, count: usize) -> span<T> {
        Self::as_span(this).subspan_2(offset, count)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_data(mut data: UniquePtrArrayDefaultDelete<[T; 0], *mut T>, length: usize) -> Self
    where
        UniquePtrArrayDefaultDelete<[T; 0], *mut T>: rt::Destroy,
    {
        let _data = rt::guard(&raw mut data);
        Self {
            data: UniquePtrArrayDefaultDelete::<[T; 0], *mut T>::new_move(&raw mut data),
            length,
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy, U: Copy> Destroy<(), (), (), 0, 0, 0> for UniqueArray<T, U>
where
    UniquePtrArrayDefaultDelete<[T; 0], U>: Reset_4,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { UniqueArray::<T, U>::destroy(this) }
}

impl<T: Copy> UniqueArray<i32, T> {
    #[inline]
    pub unsafe fn copied_from(ret: *mut Self, that: span<i32, *const i32>)
    where
        Self: CopiedFrom<i32>,
    {
        <Self as CopiedFrom<i32>>::copied_from(ret, that.data(), that.size());
    }
}

impl<T: Copy> UniqueArray<T, *const T> {
    #[inline]
    pub unsafe fn construct_2(this: *mut Self, other: *mut UniqueArray<T>) {
        (*this).data = UniquePtrArrayDefaultDelete::<[T; 0], *const T>::new_2();
        (*this).length = 0;
        Self::assign_2(this, other);
    }

    #[inline]
    pub unsafe fn assign_2(this: *mut Self, other: *mut UniqueArray<T>) -> *mut Self {
        UniquePtrArrayDefaultDelete::<[T; 0], *const T>::assign(&raw mut (*this).data, &raw mut (*other).data);
        (*this).length = (*other).length;
        (*other).length = 0;
        this
    }

    #[inline]
    pub unsafe fn end_2(this: *const Self) -> *const T { Self::begin(this).add((*this).length) }

    #[inline]
    pub unsafe fn index_2(this: *const Self, index: usize) -> *const T { (*this).data.index_2(index) }
}

pub trait CopiedFrom<T>: Sized {
    unsafe fn copied_from(ret: *mut Self, data: *const T, size: usize);
}

#[cfg(feature = "unittests")]
impl CopiedFrom<i32> for UniqueArray<i32, *const i32> {
    #[inline(always)]
    unsafe fn copied_from(ret: *mut Self, data: *const i32, size: usize) {
        UniqueArray::<i32, *const i32>::copied_from_data_i32(ret, data, size)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> CopiedFrom<T> for UniqueArray<T>
where
    UniquePtrArrayDefaultDelete<[T; 0], *mut T>: rt::Destroy,
    Self: rt::Destroy,
{
    #[inline(always)]
    unsafe fn copied_from(ret: *mut Self, data: *const T, size: usize) {
        <UniqueArray<T>>::copied_from_data_ptr(ret, data, size)
    }
}

impl<T: Copy, U: Copy> scope::New for UniqueArray<T, U>
where
    UniquePtrArrayDefaultDelete<[T; 0], U>: New_7<DefaultDeleteArray<[T; 0]>>,
{
    #[inline(always)]
    unsafe fn new() -> Self { UniqueArray::<T, U>::new() }
}

impl<T: Copy, U: Copy> Size for UniqueArray<T, U> {
    #[inline(always)]
    unsafe fn size(this: *const Self) -> usize { UniqueArray::<T, U>::size(this) }
}

pub trait End<T>: Sized {
    unsafe fn end(this: *const Self) -> T;
}

impl<T: Copy> End<*mut T> for UniqueArray<T> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut T { <UniqueArray<T>>::end(this) }
}

impl<T: Copy> End<*const T> for UniqueArray<T, *const T> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *const T { UniqueArray::<T, *const T>::end_2(this) }
}

impl<T: Copy, U: Copy> Data<*const UniqueArray<T, U>, U> for UniqueArray<T, U> {
    #[inline(always)]
    unsafe fn data(this: *const Self) -> U { UniqueArray::<T, U>::data(this) }
}

#[cfg(feature = "v8")]
impl Rbegin<*mut ValueType> for UniqueArray<ValueType> {
    #[inline(always)]
    unsafe fn rbegin(this: *const Self) -> reverse_iterator<*mut ValueType> { <UniqueArray<ValueType>>::rbegin(this) }
}

#[cfg(feature = "v8")]
impl Rend<*mut ValueType> for UniqueArray<ValueType> {
    #[inline(always)]
    unsafe fn rend(this: *const Self) -> reverse_iterator<*mut ValueType> { <UniqueArray<ValueType>>::rend(this) }
}

#[inline]
pub unsafe fn eq<T: Copy>(lhs: *const UniqueArray<T>, rhs: *const UniqueArray<T>) -> bool
where
    *mut T: EqualImpl<*mut T, __equal_to, __identity>,
{
    equal_with_last2::<*mut T, *mut T>(
        <UniqueArray<T>>::begin(lhs),
        <UniqueArray<T>>::end(lhs),
        <UniqueArray<T>>::begin(rhs),
        <UniqueArray<T>>::end(rhs),
    )
}

pub trait Eq<_Iter>: Sized {
    unsafe fn eq(p1: Self, p2: Self) -> bool;
}

impl<T: Copy> Eq<T> for *const UniqueArray<T>
where
    *mut T: EqualImpl<*mut T, __equal_to, __identity>,
{
    #[inline(always)]
    unsafe fn eq(lhs: Self, rhs: Self) -> bool { eq::<T>(lhs, rhs) }
}

#[inline]
pub unsafe fn eq_span<T: Copy, U: Copy>(lhs: *const UniqueArray<T, U>, rhs: span<T, *const T>) -> bool
where
    U: Equal<__wrap_iter<*const T>>,
    UniqueArray<T, U>: End<U>,
{
    equal_with_last2::<U, __wrap_iter<*const T>>(
        UniqueArray::<T, U>::begin(lhs),
        <UniqueArray<T, U> as End<U>>::end(lhs),
        rhs.begin(),
        rhs.end(),
    )
}

/// Construct a UniqueArray from a start pointer and a size.
/// The data will be copied.
#[cfg(feature = "v8")]
#[inline]
pub unsafe fn unique_copy_of_with_size<T: Copy>(ret: *mut UniqueArray<T>, data: *const T, size: usize)
where
    UniquePtrArrayDefaultDelete<[T; 0], *mut T>: rt::Destroy,
    UniqueArray<T>: rt::Destroy,
{
    <UniqueArray<T>>::copied_from_data(ret, data, size);
}

pub trait UniqueCopyOf<T>: Sized {
    unsafe fn unique_copy_of(ret: Self, data: *const T, size: usize);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn unique_copy_of_with_size_ptr<T: Copy>(ret: *mut UniqueArray<T>, data: *const T, size: usize)
where
    UniquePtrArrayDefaultDelete<[T; 0], *mut T>: rt::Destroy,
    UniqueArray<T>: rt::Destroy,
{
    <UniqueArray<T>>::copied_from_data_ptr(ret, data, size);
}

#[cfg(feature = "unittests")]
impl UniqueCopyOf<i8> for *mut UniqueArray<i8> {
    #[inline(always)]
    unsafe fn unique_copy_of(ret: Self, data: *const i8, size: usize) {
        unique_copy_of_with_size::<i8>(ret, data, size)
    }
}

#[cfg(feature = "v8")]
impl UniqueCopyOf<u8> for *mut UniqueArray<u8> {
    #[inline(always)]
    unsafe fn unique_copy_of(ret: Self, data: *const u8, size: usize) {
        unique_copy_of_with_size::<u8>(ret, data, size)
    }
}

#[cfg(feature = "v8")]
impl UniqueCopyOf<i32> for *mut UniqueArray<i32> {
    #[inline(always)]
    unsafe fn unique_copy_of(ret: Self, data: *const i32, size: usize) {
        unique_copy_of_with_size_ptr::<i32>(ret, data, size)
    }
}

#[cfg(feature = "v8")]
impl UniqueCopyOf<u32> for *mut UniqueArray<u32> {
    #[inline(always)]
    unsafe fn unique_copy_of(ret: Self, data: *const u32, size: usize) {
        unique_copy_of_with_size_ptr::<u32>(ret, data, size)
    }
}

#[cfg(feature = "v8")]
impl UniqueCopyOf<u16> for *mut UniqueArray<u16> {
    #[inline(always)]
    unsafe fn unique_copy_of(ret: Self, data: *const u16, size: usize) {
        unique_copy_of_with_size_ptr::<u16>(ret, data, size)
    }
}

#[cfg(feature = "v8")]
impl UniqueCopyOf<WasmCodeRange> for *mut UniqueArray<WasmCodeRange> {
    #[inline(always)]
    unsafe fn unique_copy_of(ret: Self, data: *const WasmCodeRange, size: usize) {
        unique_array::unique_copy_of(ret, data, size)
    }
}

/// Construct a UniqueArray from anything compatible with std::data and
/// std::size (e.g. an array, or a container providing a `data()` and `size()`
/// accessor). The data will be copied.
#[inline]
pub unsafe fn unique_copy_of_array<T: Copy, const N: usize>(ret: *mut UniqueArray<T>, c: *const [T; N])
where
    *mut UniqueArray<T>: UniqueCopyOf<T>,
{
    <*mut UniqueArray<T> as UniqueCopyOf<T>>::unique_copy_of(ret, data_array_const::<T, N>(c), size_array_3::<T, N>(c));
}

#[inline]
pub unsafe fn unique_copy_of<T: Copy, U: Copy, Container: Copy>(ret: *mut UniqueArray<T>, c: U)
where
    *mut UniqueArray<T>: UniqueCopyOf<T>,
    U: iterator::Data<*const T, Container> + iterator::Size<Container>,
{
    <*mut UniqueArray<T> as UniqueCopyOf<T>>::unique_copy_of(
        ret,
        <U as iterator::Data<*const T, Container>>::data(c),
        <U as iterator::Size<Container>>::size(c),
    );
}

#[inline]
pub unsafe fn unique_copy_of_2<T: Copy, U: Copy, Container: Copy>(ret: *mut UniqueArray<T>, c: U)
where
    *mut UniqueArray<T>: UniqueCopyOf<T>,
    U: iterator::Data<*mut T, Container> + iterator::Size<Container>,
{
    <*mut UniqueArray<T> as UniqueCopyOf<T>>::unique_copy_of(
        ret,
        <U as iterator::Data<*mut T, Container>>::data(c),
        <U as iterator::Size<Container>>::size(c),
    );
}
