// Copyright 2020 The Abseil Authors.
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
// File: cord.h
// -----------------------------------------------------------------------------
//
// This file defines the `absl::Cord` data structure and operations on that data
// structure. A Cord is a string-like sequence of characters optimized for
// specific use cases. Unlike a `std::string`, which stores an array of
// contiguous characters, Cord data is stored in a structure consisting of
// separate, reference-counted "chunks."
//
// Because a Cord consists of these chunks, data can be added to or removed from
// a Cord during its lifetime. Chunks may also be shared between Cords. Unlike a
// `std::string`, a Cord can therefore accommodate data that changes over its
// lifetime, though it's not quite "mutable"; it can change only in the
// attachment, detachment, or rearrangement of chunks of its constituent data.
//
// A Cord provides some benefit over `std::string` under the following (albeit
// narrow) circumstances:
//
//   * Cord data is designed to grow and shrink over a Cord's lifetime. Cord
//     provides efficient insertions and deletions at the start and end of the
//     character sequences, avoiding copies in those cases. Static data should
//     generally be stored as strings.
//   * External memory consisting of string-like data can be directly added to
//     a Cord without requiring copies or allocations.
//   * Cord data may be shared and copied cheaply. Cord provides a copy-on-write
//     implementation and cheap sub-Cord operations. Copying a Cord is an O(1)
//     operation.
//
// As a consequence to the above, Cord data is generally large. Small data
// should generally use strings, as construction of a Cord requires some
// overhead. Small Cords (<= 15 bytes) are represented inline, but most small
// Cords are expected to grow over their lifetimes.
//
// Note that because a Cord is made up of separate chunked data, random access
// to character data within a Cord is slower than within a `std::string`.
//
// Thread Safety
//
// Cord has the same thread-safety properties as many other types like
// std::string, std::vector<>, int, etc -- it is thread-compatible. In
// particular, if threads do not call non-const methods, then it is safe to call
// const methods without synchronization. Copying a Cord produces a new instance
// that can be used concurrently with the original in arbitrary ways.
//
// From third_party/abseil-cpp/absl/strings/cord.h

use crate::imports::{DestroyCordSlow, EqualsImpl, UnrefTree};
use crate::lib::third_party::abseil_cpp::absl::strings::internal::cord_internal::{CordRep, InlineData};
use crate::lib::third_party::abseil_cpp::absl::strings::internal::cordz_info::CordzInfo;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::cordz_update_tracker::{
    CordzUpdateTracker, CordzUpdateTracker_MethodIdentifier,
};

/// Cord
///
/// A Cord is a sequence of characters, designed to be more efficient than a
/// `std::string` in certain circumstances: namely, large string data that needs
/// to change over its lifetime or shared, especially when such data is shared
/// across API boundaries.
///
/// A Cord stores its character data in a structure that allows efficient prepend
/// and append operations. This makes a Cord useful for large string data sent
/// over in a wire format that may need to be prepended or appended at some point
/// during the data exchange (e.g. HTTP, protocol buffers). For example, a
/// Cord is useful for storing an HTTP request, and prepending an HTTP header to
/// such a request.
///
/// Cords should not be used for storing general string data, however. They
/// require overhead to construct and are slower than strings for random access.
///
/// The Cord API provides the following common API operations:
///
/// * Create or assign Cords out of existing string data, memory, or other Cords
/// * Append and prepend data to an existing Cord
/// * Create new Sub-Cords from existing Cord data
/// * Swap Cord data and compare Cord equality
/// * Write out Cord data by constructing a `std::string`
///
/// Additionally, the API provides iterator utilities to iterate through Cord
/// data via chunks or character bytes.
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Cord {
    pub contents_: Cord_InlineRep,
}

impl rt::Destroy for Cord {
    #[inline(always)]
    unsafe fn destroy(this: *mut Cord) { Cord::dtor(this) }
}

impl Cord {
    /// Creates a Cord from an existing Cord. Cord is copyable and efficiently
    /// movable. The moved-from state is valid but unspecified.
    /// Moves need to be declared since they are otherwise inhibited via the
    /// declaration of the destructor.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        Cord_InlineRep::ctor(&raw mut (*this).contents_, &raw const (*p1).contents_);
    }

    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self { Self { contents_: Cord_InlineRep::new(&raw mut (*p1).contents_) } }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        Cord_InlineRep::op_assign(&raw mut (*this).contents_, &raw mut (*p1).contents_);
        this
    }

    /// Cord::~Cord()
    ///
    /// Destructs the Cord.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Cord_InlineRep::is_tree(&raw const (*this).contents_) {
            DestroyCordSlow(this);
        }
    }
}

/// Actual cord contents are hidden inside the following simple
/// class so that we can isolate the bulk of cord.cc from changes
/// to the representation.
///
/// InlineRep holds either a tree pointer, or an array of kMaxInline bytes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Cord_InlineRep {
    pub data_: InlineData,
}

impl Cord_InlineRep {
    #[inline]
    pub unsafe fn IsSame(this: *const Self, other: *const Self) -> bool {
        crate::lib::third_party::abseil_cpp::absl::strings::internal::cord_internal::op_eq(
            &raw const (*this).data_,
            &raw const (*other).data_,
        )
    }

    #[inline]
    pub unsafe fn is_tree(this: *const Self) -> bool { InlineData::is_tree(&raw const (*this).data_) }

    #[inline]
    pub unsafe fn ResetToEmpty(this: *mut Self) { (*this).data_ = rt::zeroed!(InlineData); }

    #[inline]
    pub unsafe fn inline_size(this: *const Self) -> usize { InlineData::inline_size(&raw const (*this).data_) }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, src: *const Self) {
        let tree = Self::tree(src);
        if !tree.is_null() {
            Self::EmplaceTree(this, CordRep::Ref(tree), &raw const (*src).data_, CordzUpdateTracker::kConstructorCord);
        } else {
            (*this).data_ = (*src).data_;
        }
    }

    #[inline]
    pub unsafe fn new(src: *mut Self) -> Self {
        let this = Self { data_: (*src).data_ };
        Self::ResetToEmpty(src);
        this
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, src: *mut Self) -> *mut Self {
        if Self::is_tree(this) {
            UnrefTree(this);
        }
        (*this).data_ = (*src).data_;
        Self::ResetToEmpty(src);
        this
    }

    #[inline]
    pub unsafe fn as_tree(this: *const Self) -> *mut CordRep { (*this).data_.as_tree() }

    /// Returns nullptr if holding bytes
    #[inline]
    pub unsafe fn tree(this: *const Self) -> *mut CordRep {
        if Self::is_tree(this) { Self::as_tree(this) } else { std::ptr::null_mut::<CordRep>() }
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        if Self::is_tree(this) { (*Self::as_tree(this)).length } else { Self::inline_size(this) }
    }

    /// Identical to EmplaceTree, except that it copies the parent stack from
    /// the provided `parent` data if the parent is sampled.
    #[inline]
    pub unsafe fn EmplaceTree(
        this: *mut Self,
        rep: *mut CordRep,
        parent: *const InlineData,
        method: CordzUpdateTracker_MethodIdentifier,
    ) {
        InlineData::make_tree(&raw mut (*this).data_, rep);
        CordzInfo::MaybeTrackCord(&raw mut (*this).data_, parent, method);
    }
}

impl Cord {
    /// Cord::size()
    ///
    /// Returns the size of the Cord.
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        // Length is 1st field in str.rep_
        Cord_InlineRep::size(&raw const (*this).contents_)
    }
}

/// Nonmember Cord-to-Cord relational operators.
#[inline]
pub unsafe fn op_eq(lhs: *const Cord, rhs: *const Cord) -> bool {
    if Cord_InlineRep::IsSame(&raw const (*lhs).contents_, &raw const (*rhs).contents_) {
        return true;
    }
    let rhs_size = Cord::size(rhs);
    if Cord::size(lhs) != rhs_size {
        return false;
    }
    EqualsImpl(lhs, rhs, rhs_size)
}

#[inline]
pub unsafe fn op_ne(x: *const Cord, y: *const Cord) -> bool { !op_eq(x, y) }
