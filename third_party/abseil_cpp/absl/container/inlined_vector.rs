// Copyright 2019 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// -----------------------------------------------------------------------------
// File: inlined_vector.h
// -----------------------------------------------------------------------------
//
// This header file contains the declaration and definition of an "inlined
// vector" which behaves in an equivalent fashion to a `std::vector`, except
// that storage for small sequences of the vector are provided inline without
// requiring any heap allocation.
//
// An `absl::InlinedVector<T, N>` specifies the default capacity `N` as one of
// its template parameters. Instances where `size() <= N` hold contained
// elements in inline space. Typically `N` is very small so that sequences that
// are expected to be short do not require allocations.
//
// An `absl::InlinedVector` does not usually require a specific allocator. If
// the inlined vector grows beyond its initial constraints, it will need to
// allocate (as any normal `std::vector` would). This is usually performed with
// the default allocator (defined as `std::allocator<T>`). Optionally, a custom
// allocator type may be specified as `A` in `absl::InlinedVector<T, N, A>`.
//
// From third_party/abseil-cpp/absl/container/inlined_vector.h

use crate::imports::ThrowStdLengthError;
use crate::lib::__iterator::distance::__Cr_distance_T_T_73_8171f;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::third_party::abseil_cpp::absl::base::internal::hardening::{
    HardeningAssertGE, HardeningAssertLT_3802, HardeningAssertLT_usize_usize,
};
use crate::lib::third_party::abseil_cpp::absl::types::source_location::SourceLocation;
use crate::third_party::abseil_cpp::absl::container::internal::inlined_vector::{
    IteratorValueAdapter_290d, Storage, Storage_Payload_1_allocator_Payload, Storage_Payload_1_allocator_Payload_Data,
    Storage_SourceLocation_1_5f41, Storage_SourceLocation_1_5f41_Data,
};
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::Payload;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::inlined_vector::Storage_u8_2048_allocator_u8_Data;
#[cfg(feature = "v8")]
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::arg::FormatArgImpl;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::inlined_vector::Storage_FormatArgImpl_4_d87f_Data;

/// -----------------------------------------------------------------------------
/// InlinedVector
/// -----------------------------------------------------------------------------
///
/// An `absl::InlinedVector` is designed to be a drop-in replacement for
/// `std::vector` for use cases where the vector's size is sufficiently small
/// that it can be inlined. If the inlined vector does grow beyond its estimated
/// capacity, it will trigger an initial allocation on the heap, and will behave
/// as a `std::vector`. The API of the `absl::InlinedVector` within this file is
/// designed to cover the same API footprint as covered by `std::vector`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlinedVector<T, const N: usize, U> {
    pub storage_: Storage<T, N, U>,
    pub _of: std::marker::PhantomData<T>,
}

pub type InlinedVector_SourceLocation_1 = InlinedVector<SourceLocation, 1, Storage_SourceLocation_1_5f41_Data>;

pub type Payloads = InlinedVector<Payload, 1, Storage_Payload_1_allocator_Payload_Data>;

impl rt::Destroy for Payloads {
    #[inline(always)]
    unsafe fn destroy(this: *mut Payloads) { Payloads::absl_dtor_8cc93(this) }
}

#[cfg(feature = "v8")]
pub type InlinedVector_FormatArgImpl_4 = InlinedVector<FormatArgImpl, 4, Storage_FormatArgImpl_4_d87f_Data>;

#[cfg(feature = "unittests")]
pub type InlinedVector_u8_2048 = InlinedVector<u8, 2048, Storage_u8_2048_allocator_u8_Data>;

impl<T: Copy, U: Copy> InlinedVector<T, 1, U> {
    // ---------------------------------------------------------------------------
    // InlinedVector Constructors and Destructor
    // ---------------------------------------------------------------------------

    /// Creates an empty inlined vector with a value-initialized allocator.
    #[inline]
    pub unsafe fn new() -> Self { Self { storage_: Storage::<T, 1, U>::new(), _of: std::marker::PhantomData } }

    // ---------------------------------------------------------------------------
    // InlinedVector Member Accessors
    // ---------------------------------------------------------------------------

    /// `InlinedVector::empty()`
    ///
    /// Returns whether the inlined vector contains no elements.
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl Payloads {
    /// Creates an inlined vector by copying the contents of `other` using
    /// `other`'s allocator.
    #[inline]
    pub unsafe fn ctor_Payloads_ref(this: *mut Self, other: *const Self) {
        Self::ctor_Payloads_ref_allocator_Payload_ref(
            this,
            other,
            *Storage_Payload_1_allocator_Payload::GetAllocator_const(&raw const (*other).storage_),
        );
    }

    /// Creates an inlined vector by copying the contents of `other` using the
    /// provided `allocator`.
    #[inline]
    pub unsafe fn ctor_Payloads_ref_allocator_Payload_ref(
        this: *mut Self,
        other: *const Self,
        allocator: allocator<Payload>,
    ) {
        (*this).storage_ = Storage_Payload_1_allocator_Payload::new_T(allocator);
        // Fast path: if the other vector is empty, there's nothing for us to do.
        if Self::empty(other) {
            return;
        }
        // Fast path: if the value type is trivially copy constructible, we know the
        // allocator doesn't do anything fancy, and there is nothing on the heap
        // then we know it is legal for us to simply memcpy the other vector's
        // inlined bytes to form our copy of its elements.
        Storage_Payload_1_allocator_Payload::InitFrom(&raw mut (*this).storage_, &raw const (*other).storage_);
    }

    #[inline]
    pub unsafe fn absl_dtor_8cc93(this: *mut Self) {
        Storage_Payload_1_allocator_Payload::inlined_vector_internal_dtor_098a7(&raw mut (*this).storage_);
    }

    /// `InlinedVector::data()`
    ///
    /// Returns a `pointer` to the elements of the inlined vector. This pointer
    /// can be used to access and modify the contained elements.
    ///
    /// NOTE: only elements within [`data()`, `data() + size()`) are valid.
    #[inline]
    pub unsafe fn absl_data_7c386(this: *mut Self) -> *mut Payload {
        if Storage_Payload_1_allocator_Payload::GetIsAllocated(&raw const (*this).storage_) {
            Storage_Payload_1_allocator_Payload::inlined_vector_internal_GetAllocatedData_53147(
                &raw mut (*this).storage_,
            )
        } else {
            Storage_Payload_1_allocator_Payload::inlined_vector_internal_GetInlinedData_9f8d7(&raw mut (*this).storage_)
        }
    }

    /// Overload of `InlinedVector::data()` that returns a `const_pointer` to the
    /// elements of the inlined vector. This pointer can be used to access but not
    /// modify the contained elements.
    ///
    /// NOTE: only elements within [`data()`, `data() + size()`) are valid.
    #[inline]
    pub unsafe fn absl_data_const_5c4a7(this: *const Self) -> *const Payload {
        if Storage_Payload_1_allocator_Payload::GetIsAllocated(&raw const (*this).storage_) {
            Storage_Payload_1_allocator_Payload::inlined_vector_internal_GetAllocatedData_const_78bd4(
                &raw const (*this).storage_,
            )
        } else {
            Storage_Payload_1_allocator_Payload::inlined_vector_internal_GetInlinedData_const_09ba3(
                &raw const (*this).storage_,
            )
        }
    }

    /// `InlinedVector::operator[](...)`
    ///
    /// Returns a `reference` to the `i`th element of the inlined vector.
    #[inline]
    pub unsafe fn op_index(this: *mut Self, i: usize) -> *mut Payload {
        HardeningAssertLT_usize_usize(i, Self::size(this));
        Self::absl_data_7c386(this).add(i)
    }

    /// Overload of `InlinedVector::operator[](...)` that returns a
    /// `const_reference` to the `i`th element of the inlined vector.
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, i: usize) -> *const Payload {
        HardeningAssertLT_usize_usize(i, Self::size(this));
        Self::absl_data_const_5c4a7(this).add(i)
    }

    /// `InlinedVector::begin()`
    ///
    /// Returns an `iterator` to the beginning of the inlined vector.
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Payload { Self::absl_data_7c386(this) }

    /// Overload of `InlinedVector::begin()` that returns a `const_iterator` to
    /// the beginning of the inlined vector.
    #[inline]
    pub unsafe fn absl_begin_const_9bb1d(this: *const Self) -> *const Payload { Self::absl_data_const_5c4a7(this) }

    /// Overload of `InlinedVector::end()` that returns a `const_iterator` to the
    /// end of the inlined vector.
    #[inline]
    pub unsafe fn absl_end_const_ea4d5(this: *const Self) -> *const Payload {
        Self::absl_data_const_5c4a7(this).add(Self::size(this))
    }

    /// `InlinedVector::cbegin()`
    ///
    /// Returns a `const_iterator` to the beginning of the inlined vector.
    #[inline]
    pub unsafe fn absl_cbegin_const_cc7bb(this: *const Self) -> *const Payload { Self::absl_begin_const_9bb1d(this) }

    /// `InlinedVector::cend()`
    ///
    /// Returns a `const_iterator` to the end of the inlined vector.
    #[inline]
    pub unsafe fn absl_cend_const_bb2e8(this: *const Self) -> *const Payload { Self::absl_end_const_ea4d5(this) }

    /// `InlinedVector::emplace_back(...)`
    ///
    /// Constructs and inserts an element using `args...` in the inlined vector at
    /// `end()`, returning a `reference` to the newly emplaced element.
    #[inline]
    pub unsafe fn emplace_back_Payload(this: *mut Self, args: *mut Payload) -> *mut Payload {
        if Self::size(this) == Self::max_size(this) {
            ThrowStdLengthError(c"InlinedVector::emplace_back failed length check".as_ptr());
        }
        Storage_Payload_1_allocator_Payload::EmplaceBack_Payload(&raw mut (*this).storage_, args)
    }

    /// Overload of `InlinedVector::push_back(...)` for inserting `v` at `end()`
    /// using move semantics.
    #[inline]
    pub unsafe fn push_back(this: *mut Self, v: *mut Payload) { Self::emplace_back_Payload(this, v); }

    /// `InlinedVector::erase(...)`
    ///
    /// Erases the element at `pos`, returning an `iterator` pointing to where the
    /// erased element was located.
    ///
    /// NOTE: may return `end()`, which is not dereferenceable.
    #[inline]
    pub unsafe fn erase(this: *mut Self, pos: *const Payload) -> *mut Payload {
        HardeningAssertGE::<Payload>(pos, Self::absl_cbegin_const_cc7bb(this));
        HardeningAssertLT_3802(pos, Self::absl_cend_const_bb2e8(this));
        // https://gcc.gnu.org/bugzilla/show_bug.cgi?id=102329#c2
        // It appears that GCC thinks that since `pos` is a const pointer and may
        // point to uninitialized memory at this point, a warning should be
        // issued. But `pos` is actually only used to compute an array index to
        // write to.

        Storage_Payload_1_allocator_Payload::Erase(&raw mut (*this).storage_, pos, pos.add(1))
    }
}

impl InlinedVector_SourceLocation_1 {
    #[inline]
    pub unsafe fn absl_dtor_90830(this: *mut Self) {
        Storage_SourceLocation_1_5f41::inlined_vector_internal_dtor_fbaef(&raw mut (*this).storage_);
    }

    #[inline]
    pub unsafe fn absl_data_const_377fc(this: *const Self) -> *const SourceLocation {
        if Storage_SourceLocation_1_5f41::GetIsAllocated(&raw const (*this).storage_) {
            Storage_SourceLocation_1_5f41::inlined_vector_internal_GetAllocatedData_const_c405e(
                &raw const (*this).storage_,
            )
        } else {
            Storage_SourceLocation_1_5f41::inlined_vector_internal_GetInlinedData_const_b4dee(
                &raw const (*this).storage_,
            )
        }
    }

    /// Overload of `InlinedVector::operator=(...)` that replaces the elements of
    /// the inlined vector with copies of the elements of `other`.
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        if this as *const Self != other {
            let other_data = Self::absl_data_const_377fc(other);
            Self::assign_const_SourceLocation_ptr_0(this, other_data, other_data.add(Self::size(other)));
        }
        this
    }

    /// Overload of `InlinedVector::assign(...)` to replace the contents of the
    /// inlined vector with the range [`first`, `last`).
    ///
    /// NOTE: this overload is for iterators that are "forward" category or better.
    #[inline]
    pub unsafe fn assign_const_SourceLocation_ptr_0(
        this: *mut Self,
        first: *const SourceLocation,
        last: *const SourceLocation,
    ) {
        let s = __Cr_distance_T_T_73_8171f::<SourceLocation>(first, last) as usize;
        if s > Self::max_size(this) {
            ThrowStdLengthError(c"InlinedVector::assign failed length check".as_ptr());
        }
        Storage_SourceLocation_1_5f41::Assign_2f33(&raw mut (*this).storage_, IteratorValueAdapter_290d::new(first), s);
    }

    #[inline]
    pub unsafe fn emplace_back_SourceLocation_ref(this: *mut Self, args: *const SourceLocation) -> *mut SourceLocation {
        if Self::size(this) == Self::max_size(this) {
            ThrowStdLengthError(c"InlinedVector::emplace_back failed length check".as_ptr());
        }
        Storage_SourceLocation_1_5f41::EmplaceBack_SourceLocation_ref(&raw mut (*this).storage_, args)
    }

    /// `InlinedVector::push_back(...)`
    ///
    /// Inserts a copy of `v` in the inlined vector at `end()`.
    #[inline]
    pub unsafe fn push_back_SourceLocation_ref(this: *mut Self, v: *const SourceLocation) {
        Self::emplace_back_SourceLocation_ref(this, v);
    }
}

impl<T: Copy, const N: usize, U: Copy> InlinedVector<T, N, U> {
    /// `InlinedVector::size()`
    ///
    /// Returns the number of elements in the inlined vector.
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { Storage::<T, N, U>::GetSize(&raw const (*this).storage_) }

    /// `InlinedVector::max_size()`
    ///
    /// Returns the maximum number of elements the inlined vector can hold.
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        // One bit of the size storage is used to indicate whether the inlined
        // vector contains allocated memory. As a result, the maximum size that the
        // inlined vector can express is the minimum of the limit of how many
        // objects we can allocate and std::numeric_limits<size_type>::max() / 2.
        allocator_traits::<allocator<T>>::max_size::<allocator<T>, T>(*Storage::<T, N, U>::GetAllocator_const(
            &raw const (*this).storage_,
        ))
        .min(usize::MAX / 2)
    }
}
