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

use crate::copies::lib::__iterator::distance::distance_const_SourceLocation_ptr;
use crate::copies::lib::third_party::abseil_cpp::absl::base::internal::hardening::{
    HardeningAssertGE_f351, HardeningAssertLT_3802, HardeningAssertLT_usize_usize,
};
use crate::imports::ThrowStdLengthError;
use crate::lib::__memory::allocator::allocator_Payload;
use crate::lib::__memory::allocator_traits::{
    allocator_traits_allocator_Payload, allocator_traits_allocator_SourceLocation,
};
use crate::lib::third_party::abseil_cpp::absl::types::source_location::SourceLocation;
use crate::third_party::abseil_cpp::absl::container::internal::inlined_vector::{
    IteratorValueAdapter_290d, Storage_Payload_1_allocator_Payload, Storage_SourceLocation_1_5f41,
};
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::Payload;

// -----------------------------------------------------------------------------
// InlinedVector
// -----------------------------------------------------------------------------
//
// An `absl::InlinedVector` is designed to be a drop-in replacement for
// `std::vector` for use cases where the vector's size is sufficiently small
// that it can be inlined. If the inlined vector does grow beyond its estimated
// capacity, it will trigger an initial allocation on the heap, and will behave
// as a `std::vector`. The API of the `absl::InlinedVector` within this file is
// designed to cover the same API footprint as covered by `std::vector`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlinedVector_SourceLocation_1 {
    pub storage_: Storage_SourceLocation_1_5f41,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Payloads {
    pub storage_: Storage_Payload_1_allocator_Payload,
}

impl rt::Destroy for Payloads {
    #[inline(always)]
    unsafe fn destroy(this: *mut Payloads) { Payloads::dtor(this) }
}

impl InlinedVector_SourceLocation_1 {
    // Creates an empty inlined vector with a value-initialized allocator.
    #[inline]
    pub unsafe fn new() -> Self { Self { storage_: Storage_SourceLocation_1_5f41::new() } }
}

impl Payloads {
    #[inline]
    pub unsafe fn new() -> Self { Self { storage_: Storage_Payload_1_allocator_Payload::new() } }

    // Creates an inlined vector by copying the contents of `other` using
    // `other`'s allocator.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        Self::ctor_allocator_Payload_ref(
            this,
            other,
            *Storage_Payload_1_allocator_Payload::GetAllocator_const(&raw const (*other).storage_),
        );
    }

    // Creates an inlined vector by copying the contents of `other` using the
    // provided `allocator`.
    #[inline]
    pub unsafe fn ctor_allocator_Payload_ref(this: *mut Self, other: *const Self, allocator: allocator_Payload) {
        (*this).storage_ = Storage_Payload_1_allocator_Payload::new_allocator_Payload_ref(allocator);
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
}

impl InlinedVector_SourceLocation_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Storage_SourceLocation_1_5f41::dtor(&raw mut (*this).storage_); }
}

impl Payloads {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Storage_Payload_1_allocator_Payload::dtor(&raw mut (*this).storage_); }
}

impl InlinedVector_SourceLocation_1 {
    // `InlinedVector::empty()`
    //
    // Returns whether the inlined vector contains no elements.
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl Payloads {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl InlinedVector_SourceLocation_1 {
    // `InlinedVector::size()`
    //
    // Returns the number of elements in the inlined vector.
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        Storage_SourceLocation_1_5f41::GetSize(&raw const (*this).storage_)
    }
}

impl Payloads {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        Storage_Payload_1_allocator_Payload::GetSize(&raw const (*this).storage_)
    }
}

impl InlinedVector_SourceLocation_1 {
    // `InlinedVector::max_size()`
    //
    // Returns the maximum number of elements the inlined vector can hold.
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        // One bit of the size storage is used to indicate whether the inlined
        // vector contains allocated memory. As a result, the maximum size that the
        // inlined vector can express is the minimum of the limit of how many
        // objects we can allocate and std::numeric_limits<size_type>::max() / 2.
        allocator_traits_allocator_SourceLocation::max_size_allocator_SourceLocation_0(
            *Storage_SourceLocation_1_5f41::GetAllocator_const(&raw const (*this).storage_),
        )
        .min(usize::MAX / 2)
    }
}

impl Payloads {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        // One bit of the size storage is used to indicate whether the inlined
        // vector contains allocated memory. As a result, the maximum size that the
        // inlined vector can express is the minimum of the limit of how many
        // objects we can allocate and std::numeric_limits<size_type>::max() / 2.
        allocator_traits_allocator_Payload::max_size_allocator_Payload_0(
            *Storage_Payload_1_allocator_Payload::GetAllocator_const(&raw const (*this).storage_),
        )
        .min(usize::MAX / 2)
    }

    // `InlinedVector::data()`
    //
    // Returns a `pointer` to the elements of the inlined vector. This pointer
    // can be used to access and modify the contained elements.
    //
    // NOTE: only elements within [`data()`, `data() + size()`) are valid.
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut Payload {
        if Storage_Payload_1_allocator_Payload::GetIsAllocated(&raw const (*this).storage_) {
            Storage_Payload_1_allocator_Payload::GetAllocatedData(&raw mut (*this).storage_)
        } else {
            Storage_Payload_1_allocator_Payload::GetInlinedData(&raw mut (*this).storage_)
        }
    }
}

impl InlinedVector_SourceLocation_1 {
    // Overload of `InlinedVector::data()` that returns a `const_pointer` to the
    // elements of the inlined vector. This pointer can be used to access but not
    // modify the contained elements.
    //
    // NOTE: only elements within [`data()`, `data() + size()`) are valid.
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const SourceLocation {
        if Storage_SourceLocation_1_5f41::GetIsAllocated(&raw const (*this).storage_) {
            Storage_SourceLocation_1_5f41::GetAllocatedData_const(&raw const (*this).storage_)
        } else {
            Storage_SourceLocation_1_5f41::GetInlinedData_const(&raw const (*this).storage_)
        }
    }
}

impl Payloads {
    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const Payload {
        if Storage_Payload_1_allocator_Payload::GetIsAllocated(&raw const (*this).storage_) {
            Storage_Payload_1_allocator_Payload::GetAllocatedData_const(&raw const (*this).storage_)
        } else {
            Storage_Payload_1_allocator_Payload::GetInlinedData_const(&raw const (*this).storage_)
        }
    }

    // `InlinedVector::operator[](...)`
    //
    // Returns a `reference` to the `i`th element of the inlined vector.
    #[inline]
    pub unsafe fn op_index(this: *mut Self, i: usize) -> *mut Payload {
        HardeningAssertLT_usize_usize(i, Self::size(this));
        Self::data(this).add(i)
    }

    // Overload of `InlinedVector::operator[](...)` that returns a
    // `const_reference` to the `i`th element of the inlined vector.
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, i: usize) -> *const Payload {
        HardeningAssertLT_usize_usize(i, Self::size(this));
        Self::data_const(this).add(i)
    }

    // `InlinedVector::begin()`
    //
    // Returns an `iterator` to the beginning of the inlined vector.
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Payload { Self::data(this) }

    // Overload of `InlinedVector::begin()` that returns a `const_iterator` to
    // the beginning of the inlined vector.
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> *const Payload { Self::data_const(this) }

    // Overload of `InlinedVector::end()` that returns a `const_iterator` to the
    // end of the inlined vector.
    #[inline]
    pub unsafe fn end(this: *const Self) -> *const Payload { Self::data_const(this).add(Self::size(this)) }

    // `InlinedVector::cbegin()`
    //
    // Returns a `const_iterator` to the beginning of the inlined vector.
    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> *const Payload { Self::begin_const(this) }

    // `InlinedVector::cend()`
    //
    // Returns a `const_iterator` to the end of the inlined vector.
    #[inline]
    pub unsafe fn cend(this: *const Self) -> *const Payload { Self::end(this) }
}

impl InlinedVector_SourceLocation_1 {
    // Overload of `InlinedVector::operator=(...)` that replaces the elements of
    // the inlined vector with copies of the elements of `other`.
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        if this as *const Self != other {
            let other_data = Self::data(other);
            Self::assign_const_SourceLocation_ptr_0(this, other_data, other_data.add(Self::size(other)));
        }
        this
    }

    // Overload of `InlinedVector::assign(...)` to replace the contents of the
    // inlined vector with the range [`first`, `last`).
    //
    // NOTE: this overload is for iterators that are "forward" category or better.
    #[inline]
    pub unsafe fn assign_const_SourceLocation_ptr_0(
        this: *mut Self,
        first: *const SourceLocation,
        last: *const SourceLocation,
    ) {
        let s = distance_const_SourceLocation_ptr(first, last) as usize;
        if s > Self::max_size(this) {
            ThrowStdLengthError(c"InlinedVector::assign failed length check".as_ptr());
        }
        Storage_SourceLocation_1_5f41::Assign_2f33(&raw mut (*this).storage_, IteratorValueAdapter_290d::new(first), s);
    }

    // `InlinedVector::emplace_back(...)`
    //
    // Constructs and inserts an element using `args...` in the inlined vector at
    // `end()`, returning a `reference` to the newly emplaced element.
    #[inline]
    pub unsafe fn emplace_back_SourceLocation_ref(this: *mut Self, args: *const SourceLocation) -> *mut SourceLocation {
        if Self::size(this) == Self::max_size(this) {
            ThrowStdLengthError(c"InlinedVector::emplace_back failed length check".as_ptr());
        }
        Storage_SourceLocation_1_5f41::EmplaceBack_SourceLocation_ref(&raw mut (*this).storage_, args)
    }
}

impl Payloads {
    #[inline]
    pub unsafe fn emplace_back_Payload(this: *mut Self, args: *mut Payload) -> *mut Payload {
        if Self::size(this) == Self::max_size(this) {
            ThrowStdLengthError(c"InlinedVector::emplace_back failed length check".as_ptr());
        }
        Storage_Payload_1_allocator_Payload::EmplaceBack_Payload(&raw mut (*this).storage_, args)
    }
}

impl InlinedVector_SourceLocation_1 {
    // `InlinedVector::push_back(...)`
    //
    // Inserts a copy of `v` in the inlined vector at `end()`.
    #[inline]
    pub unsafe fn push_back(this: *mut Self, v: *const SourceLocation) {
        Self::emplace_back_SourceLocation_ref(this, v);
    }
}

impl Payloads {
    // Overload of `InlinedVector::push_back(...)` for inserting `v` at `end()`
    // using move semantics.
    #[inline]
    pub unsafe fn push_back(this: *mut Self, v: *mut Payload) { Self::emplace_back_Payload(this, v); }

    // `InlinedVector::erase(...)`
    //
    // Erases the element at `pos`, returning an `iterator` pointing to where the
    // erased element was located.
    //
    // NOTE: may return `end()`, which is not dereferenceable.
    #[inline]
    pub unsafe fn erase(this: *mut Self, pos: *const Payload) -> *mut Payload {
        HardeningAssertGE_f351(pos, Self::cbegin(this));
        HardeningAssertLT_3802(pos, Self::cend(this));
        Storage_Payload_1_allocator_Payload::Erase(&raw mut (*this).storage_, pos, pos.add(1))
    }
}
