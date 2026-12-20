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

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::imports::{destroy_cord_slow, equals_impl, unref_tree};
use crate::lib::absl::strings::internal::cord_internal;
use crate::lib::absl::strings::internal::cord_internal::{CordRep, InlineData};
use crate::lib::absl::strings::internal::cordz_info::CordzInfo;
use crate::lib::absl::strings::internal::cordz_update_tracker::{CordzUpdateTracker, MethodIdentifier};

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
    pub contents: InlineRep,
}

/// Actual cord contents are hidden inside the following simple
/// class so that we can isolate the bulk of cord.cc from changes
/// to the representation.
///
/// InlineRep holds either a tree pointer, or an array of kMaxInline bytes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlineRep {
    pub data: InlineData,
}

impl InlineRep {
    #[inline]
    pub unsafe fn is_same(this: *const Self, other: *const Self) -> bool {
        cord_internal::eq(&raw const (*this).data, &raw const (*other).data)
    }

    #[inline]
    pub unsafe fn is_tree(this: *const Self) -> bool { InlineData::is_tree(&raw const (*this).data) }

    #[inline]
    pub unsafe fn reset_to_empty(this: *mut Self) { (*this).data = rt::zeroed!(InlineData); }

    #[inline]
    pub unsafe fn inline_size(this: *const Self) -> usize { InlineData::inline_size(&raw const (*this).data) }
}

impl Cord {
    /// Creates a Cord from an existing Cord. Cord is copyable and efficiently
    /// movable. The moved-from state is valid but unspecified.
    /// Moves need to be declared since they are otherwise inhibited via the
    /// declaration of the destructor.
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        InlineRep::construct_copy(&raw mut (*this).contents, &raw const (*p1).contents);
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self { Self { contents: InlineRep::new_move(&raw mut (*p1).contents) } }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        InlineRep::assign_move(&raw mut (*this).contents, &raw mut (*p1).contents);
        this
    }

    /// Cord::~Cord()
    ///
    /// Destructs the Cord.
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if InlineRep::is_tree(&raw const (*this).contents) {
            destroy_cord_slow(this);
        }
    }
}

impl rt::Destroy for Cord {
    #[inline(always)]
    unsafe fn destroy(this: *mut Cord) { Cord::destroy(this) }
}

impl ConstructCopy<*const Cord, 0, (), (), (), (), (), (), (), (), (), (), 0> for Cord {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { Cord::construct_copy(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for Cord {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Cord::destroy(this) }
}

impl InlineRep {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, src: *const Self) {
        let tree = Self::tree(src);
        if !tree.is_null() {
            Self::emplace_tree(this, CordRep::ref_(tree), &raw const (*src).data, CordzUpdateTracker::CONSTRUCTOR_CORD);
        } else {
            (*this).data = (*src).data;
        }
    }

    #[inline]
    pub unsafe fn new_move(src: *mut Self) -> Self {
        let this = Self { data: (*src).data };
        Self::reset_to_empty(src);
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, src: *mut Self) -> *mut Self {
        if Self::is_tree(this) {
            unref_tree(this);
        }
        (*this).data = (*src).data;
        Self::reset_to_empty(src);
        this
    }

    #[inline]
    pub unsafe fn as_tree(this: *const Self) -> *mut CordRep { (*this).data.as_tree() }

    /// Returns nullptr if holding bytes
    #[inline]
    pub unsafe fn tree(this: *const Self) -> *mut CordRep {
        if Self::is_tree(this) { Self::as_tree(this) } else { std::ptr::null_mut::<CordRep>() }
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        if Self::is_tree(this) { (*Self::as_tree(this)).length } else { Self::inline_size(this) }
    }

    /// Identical to emplace_tree, except that it copies the parent stack from
    /// the provided `parent` data if the parent is sampled.
    #[inline]
    pub unsafe fn emplace_tree(
        this: *mut Self,
        rep: *mut CordRep,
        parent: *const InlineData,
        method: MethodIdentifier,
    ) {
        InlineData::make_tree(&raw mut (*this).data, rep);
        CordzInfo::maybe_track_cord(&raw mut (*this).data, parent, method);
    }
}

impl Cord {
    /// Cord::size()
    ///
    /// Returns the size of the Cord.
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        // Length is 1st field in str.rep
        InlineRep::size(&raw const (*this).contents)
    }
}

/// Nonmember Cord-to-Cord relational operators.
#[inline]
pub unsafe fn eq(lhs: *const Cord, rhs: *const Cord) -> bool {
    if InlineRep::is_same(&raw const (*lhs).contents, &raw const (*rhs).contents) {
        return true;
    }
    let rhs_size = Cord::size(rhs);
    if Cord::size(lhs) != rhs_size {
        return false;
    }
    equals_impl(lhs, rhs, rhs_size)
}

#[inline]
pub unsafe fn ne(x: *const Cord, y: *const Cord) -> bool { !eq(x, y) }
