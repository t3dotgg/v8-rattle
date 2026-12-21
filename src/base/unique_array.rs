// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/unique-array.h

use crate::include::v8_maybe::New;
use crate::lib::algorithm::{equal_with_last2, fill_n};
use crate::lib::iterator::{
    data, data_2, data_vector, data_zone_vector, make_reverse_iterator, reverse_iterator, size, size_array_4,
    size_vector, size_zone_vector,
};
use crate::lib::memory::{
    CallI8, DefaultDeleteArray, UniquePtrArray, allocator, default_delete, make_unique_for_overwrite,
    make_unique_for_overwrite_2, make_unique_with_n, make_unique_with_n_2, unique_ptr,
};
use crate::lib::span::span;
use crate::lib::vector::vector;
use crate::src::base::algorithm::copy;
use crate::src::base::logging::EqUsize;
use crate::src::base::vector::Vector;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileTaskState;
use crate::src::copies::lib::memory;
use crate::src::copies::lib::iterator::{data_zone_buffer, size_zone_buffer};
use crate::src::copies::lib::memory::{
    make_unique_with_n_optimizing_compile_task_state, make_unique_with_n_wasm_function_coverage_data,
};
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_coverage::{WasmCodeRange, WasmFunctionCoverageData};
use crate::src::wasm::wasm_deopt_data::WasmDeoptEntry;
use crate::src::wasm::wasm_module::CallSiteFeedback;
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};

/// A dynamically allocated `unique_ptr<T[]>` keeping track of the size. This is
/// analogous to std::dynarray or base::HeapArray in Chromium.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArray<T> {
    pub data: UniquePtrArray<DefaultDeleteArray<[T; 0]>, T>,
    pub length: usize,
}

impl<T: Copy> UniqueArray<T> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        DefaultDeleteArray<[T; 0]>: CallI8<T>,
    {
        self.data.destroy();
    }

    /// Allocates a new array of the specified size via the default allocator.
    /// Elements in the new array are value-initialized.
    #[inline]
    pub unsafe fn make(ret: Ptr<Self>, size: usize)
    where
        UniquePtrArray<DefaultDeleteArray<[T; 0]>, T>: rt::Destroy,
    {
        if size == 0 {
            *ret.m() = Self::new();
            return;
        }
        *ret.m() = Self::with_data(make_unique_with_n::<T>(size), size);
    }

    /// Allocates a new array of the specified size via the default allocator and
    /// initializes all elements by assigning from `init`.
    #[inline]
    pub unsafe fn make_with_init(ret: Ptr<Self>, size: usize, init: T)
    where
        UniquePtrArray<DefaultDeleteArray<[T; 0]>, T>: rt::Destroy,
        Self: rt::Destroy,
    {
        if size == 0 {
            *ret.m() = Self::new();
            return;
        }
        Self::new_for_overwrite(ret, size);
        let _arr = rt::guard(ret);
        fill_n(ret.begin(), size, init.p());
        core::mem::forget(_arr);
    }

    /// Allocates a new array of the specified size via the default allocator.
    /// Elements in the new array are default-initialized.
    #[inline]
    pub unsafe fn new_for_overwrite(ret: Ptr<Self>, size: usize)
    where
        UniquePtrArray<DefaultDeleteArray<[T; 0]>, T>: rt::Destroy,
    {
        if size == 0 {
            *ret.m() = Self::new();
            return;
        }
        *ret.m() = Self::with_data(make_unique_for_overwrite::<T>(size), size);
    }

    #[inline]
    pub unsafe fn new_for_overwrite_usize(ret: Ptr<Self>, size: usize)
    where
        UniquePtrArray<DefaultDeleteArray<[T; 0]>, T>: rt::Destroy,
        T: New,
    {
        if size == 0 {
            *ret.m() = Self::new();
            return;
        }
        *ret.m() = Self::with_data(make_unique_for_overwrite_2::<T>(size), size);
    }

    /// Allocates a new array containing the specified collection of values.
    #[inline]
    pub unsafe fn copied_from_data(ret: Ptr<Self>, data: Ptr<T>, size: usize)
    where
        UniquePtrArray<DefaultDeleteArray<[T; 0]>, T>: rt::Destroy,
        Self: rt::Destroy,
    {
        Self::new_for_overwrite(ret, size);
        let _result = rt::guard(ret);
        copy(data, data.add(size), ret.begin());
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn copied_from(ret: Ptr<Self>, that: span<T>)
    where
        UniquePtrArray<DefaultDeleteArray<[T; 0]>, T>: rt::Destroy,
        Self: rt::Destroy,
    {
        Self::copied_from_data(ret, that.data(), that.size());
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { data: UniquePtrArray::new(), length: 0 } }

    /// Move construction and move assignment from `UniqueArray<U>` to
    /// `UniqueArray<T>`, instantiable if `std::unique_ptr<U[]>` can be converted
    /// to `std::unique_ptr<T[]>`. Can also be used to convert `UniqueArray<T>` to
    /// `UniqueArray<const T>`.
    /// These also function as the standard move construction/assignment operator.
    /// `other` is left as an empty array.
    #[inline]
    pub unsafe fn construct(&self, other: Ptr<Self>)
    where
        DefaultDeleteArray<[T; 0]>: CallI8<T>,
    {
        self.m().data = UniquePtrArray::<DefaultDeleteArray<[T; 0]>, T>::new();
        self.m().length = 0;
        self.assign(other);
    }

    #[inline]
    pub unsafe fn construct_2(&self, other: Ptr<Self>)
    where
        DefaultDeleteArray<[T; 0]>: CallI8<T>,
    {
        self.m().data = UniquePtrArray::<DefaultDeleteArray<[T; 0]>, T>::new();
        self.m().length = 0;
        self.assign_2(other);
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self>
    where
        DefaultDeleteArray<[T; 0]>: CallI8<T>,
    {
        self.data.assign_move(other.data.p());
        self.m().length = other.length;
        // DCHECK_NULL(other.data);
        other.m().length = 0;
        self.p()
    }

    #[inline]
    pub unsafe fn assign_2(&self, other: Ptr<Self>) -> Ptr<Self>
    where
        DefaultDeleteArray<[T; 0]>: CallI8<T>,
    {
        self.data.assign(other.data.p());
        self.m().length = other.length;
        // DCHECK_NULL(other.data);
        other.m().length = 0;
        self.p()
    }

    /// Returns the length of the array as a size_t.
    #[inline]
    pub unsafe fn size(&self) -> usize { self.length }

    /// Returns whether or not the array is empty.
    #[inline]
    pub unsafe fn empty(&self) -> bool { self.length == 0 }

    #[inline]
    // DCHECK_IMPLIES(length > 0, data != nullptr);
    pub unsafe fn begin(&self) -> Ptr<T> { self.data.get() }

    #[inline]
    pub unsafe fn end(&self) -> Ptr<T> { self.begin().add(self.length) }

    /// In addition to `begin`, do provide a `data()` accessor for API
    /// compatibility with other sequential containers.
    #[inline]
    pub unsafe fn data(&self) -> Ptr<T> { self.begin() }

    /// Access individual array elements - checks bounds in debug mode.
    #[inline]
    // DCHECK_LT(index, length);
    pub unsafe fn index(&self, index: usize) -> Ptr<T> { self.data.index(index) }

    #[inline]
    // DCHECK_LT(index, length);
    pub unsafe fn index_2(&self, index: usize) -> Ptr<T> { self.data.index_2(index) }

    /// Returns a `std::span<T>` view of the data in this array.
    #[inline]
    pub unsafe fn as_span(&self) -> span<T> { span::with_first(self.begin(), self.size()) }

    #[inline]
    pub unsafe fn subspan(&self, offset: usize, count: usize) -> span<T> { self.as_span().subspan(offset, count) }

    /// Releases the backing data from this array and transfers ownership to the
    /// caller. This array will be empty afterwards.
    #[inline]
    pub unsafe fn release_data(&self) -> UniquePtrArray<DefaultDeleteArray<[T; 0]>, T> {
        self.m().length = 0;
        UniquePtrArray::new_move(self.data.p())
    }

    #[inline]
    pub unsafe fn with_data(mut data: UniquePtrArray<DefaultDeleteArray<[T; 0]>, T>, length: usize) -> Self
    where
        UniquePtrArray<DefaultDeleteArray<[T; 0]>, T>: rt::Destroy,
    {
        let _data = rt::guard(data.p());
        // DCHECK_IMPLIES(length > 0, data != nullptr);
        Self { data: UniquePtrArray::new_move(data.p()), length }
    }
}

impl UniqueArray<unique_ptr<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>>> {
    #[inline]
    pub unsafe fn make_wasm_function_coverage_data(ret: Ptr<Self>, size: usize) {
        if size == 0 {
            *ret.m() = Self::new();
            return;
        }
        *ret.m() = Self::with_data(make_unique_with_n_wasm_function_coverage_data(size), size);
    }
}

impl UniqueArray<OptimizingCompileTaskState> {
    #[inline]
    pub unsafe fn make_optimizing_compile_task_state(ret: Ptr<Self>, size: usize) {
        if size == 0 {
            *ret.m() = Self::new();
            return;
        }
        *ret.m() = Self::with_data(make_unique_with_n_optimizing_compile_task_state(size), size);
    }
}

impl UniqueArray<WasmDeoptEntry> {
    #[inline]
    pub unsafe fn make_wasm_deopt_entry(ret: Ptr<Self>, size: usize) {
        if size == 0 {
            *ret.m() = Self::new();
            return;
        }
        *ret.m() = Self::with_data(make_unique_with_n_2::<WasmDeoptEntry>(size), size);
    }
}

impl UniqueArray<CallSiteFeedback> {
    #[inline]
    pub unsafe fn new_for_overwrite_call_site_feedback(ret: Ptr<Self>, size: usize) {
        if size == 0 {
            *ret.m() = Self::new();
            return;
        }
        *ret.m() = Self::with_data(memory::make_unique_for_overwrite(size), size);
    }
}

impl UniqueArray<WasmCodeRange> {
    #[inline]
    pub unsafe fn copied_from_data_wasm_code_range(ret: Ptr<Self>, data: Ptr<WasmCodeRange>, size: usize) {
        Self::new_for_overwrite_usize(ret, size);
        let _result = rt::guard(ret);
        copy(data, data.add(size), ret.begin());
        core::mem::forget(_result);
    }
}

impl UniqueArray<u8> {
    pub unsafe fn size_raw(p0: *const Self) -> usize { (*p0).size() }

    pub unsafe fn begin_raw(p0: *const Self) -> *mut u8 { (*p0).begin().raw() }
}

impl UniqueArray<ValueType> {
    #[inline]
    pub unsafe fn rbegin(&self) -> reverse_iterator<Ptr<ValueType>> { make_reverse_iterator(self.end()) }

    #[inline]
    pub unsafe fn rend(&self) -> reverse_iterator<Ptr<ValueType>> { make_reverse_iterator(self.begin()) }
}

impl<T: Copy> rt::Destroy for UniqueArray<T>
where
    DefaultDeleteArray<[T; 0]>: CallI8<T>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<T>) { UniqueArray::<T>::destroy(&*this) }
}

impl<T: Copy> New for UniqueArray<T> {
    #[inline(always)]
    unsafe fn new() -> Self { UniqueArray::<T>::new() }
}

#[inline]
pub unsafe fn eq<T: Copy>(lhs: Ptr<UniqueArray<T>>, rhs: Ptr<UniqueArray<T>>) -> bool {
    equal_with_last2(lhs.begin(), lhs.end(), rhs.begin(), rhs.end())
}

impl<T: Copy> EqUsize<T> for Ptr<UniqueArray<T>> {
    #[inline(always)]
    unsafe fn eq(lhs: Self, rhs: Self) -> bool { eq::<T>(lhs, rhs) }
}

#[inline]
pub unsafe fn eq_span<T: Copy>(lhs: Ptr<UniqueArray<T>>, rhs: span<T>) -> bool {
    equal_with_last2(lhs.begin(), lhs.end(), rhs.begin(), rhs.end())
}

/// Construct a UniqueArray from a start pointer and a size.
/// The data will be copied.
#[inline]
pub unsafe fn unique_copy_of_with_size<T: Copy>(ret: Ptr<UniqueArray<T>>, data: Ptr<T>, size: usize)
where
    UniquePtrArray<DefaultDeleteArray<[T; 0]>, T>: rt::Destroy,
    UniqueArray<T>: rt::Destroy,
{
    UniqueArray::copied_from_data(ret, data, size);
}

#[inline]
pub unsafe fn unique_copy_of_with_size_wasm_code_range(
    ret: Ptr<UniqueArray<WasmCodeRange>>,
    data: Ptr<WasmCodeRange>,
    size: usize,
) {
    UniqueArray::<WasmCodeRange>::copied_from_data_wasm_code_range(ret, data, size);
}

/// Construct a UniqueArray from anything compatible with std::data and
/// std::size (e.g. an array, or a container providing a `data()` and `size()`
/// accessor). The data will be copied.
#[inline]
pub unsafe fn unique_copy_of_array<T: Copy, const N: usize>(ret: Ptr<UniqueArray<T>>, c: Ptr<[T; N]>)
where
    UniquePtrArray<DefaultDeleteArray<[T; 0]>, T>: rt::Destroy,
    UniqueArray<T>: rt::Destroy,
{
    unique_copy_of_with_size(ret, data_2(c), size_array_4(c));
}

#[inline]
pub unsafe fn unique_copy_of<Container: Copy, T: Copy, U: Copy>(ret: Ptr<UniqueArray<T>>, c: U)
where
    UniquePtrArray<DefaultDeleteArray<[T; 0]>, T>: rt::Destroy,
    UniqueArray<T>: rt::Destroy,
    U: Data<T, Container> + Size<Container>,
{
    unique_copy_of_with_size(ret, <U as Data<T, Container>>::data(c), <U as Size<Container>>::size(c));
}

#[inline]
pub unsafe fn unique_copy_of_u32(ret: Ptr<UniqueArray<u32>>, c: Ptr<vector<u32, allocator<u32>>>) {
    unique_copy_of_with_size(ret, data(c), size_vector(c));
}

#[inline]
pub unsafe fn unique_copy_of_wasm_code_range(ret: Ptr<UniqueArray<WasmCodeRange>>, c: Vector<WasmCodeRange>) {
    unique_copy_of_with_size_wasm_code_range(ret, data_vector(c), size(c));
}

#[inline]
pub unsafe fn unique_copy_of_u8(ret: Ptr<UniqueArray<u8>>, c: Ptr<ZoneVector<u8>>) {
    unique_copy_of_with_size(ret, data_zone_vector(c), size_zone_vector(c));
}

#[inline]
pub unsafe fn unique_copy_of_zone_buffer(ret: Ptr<UniqueArray<u8>>, c: Ptr<ZoneBuffer>) {
    unique_copy_of_with_size(ret, data_zone_buffer(c), size_zone_buffer(c));
}

pub trait Data<T, _Cont>: Sized {
    unsafe fn data(__c: Self) -> Ptr<T>;
}

pub trait Size<_Cont>: Sized {
    unsafe fn size(__c: Self) -> usize;
}
