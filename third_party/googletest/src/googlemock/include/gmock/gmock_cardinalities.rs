// Copyright 2007, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googlemock/include/gmock/gmock-cardinalities.h

use crate::lib::memory::{ConstUniquePtr, shared_ptr, shared_ptr_shared_ptr_default_delete};
use crate::lib::ostream::basic_ostream;
use crate::third_party::googletest::src::googlemock::src::gmock_cardinalities::BetweenCardinalityImpl;

// To implement a cardinality Foo, define:
//   1. a class FooCardinality that implements the
//      CardinalityInterface interface, and
//   2. a factory function that creates a Cardinality object from a
//      const FooCardinality*.
//
// The two-level delegation design follows that of Matcher, providing
// consistency for extension developers.  It also eases ownership
// management as Cardinality objects can now be copied like plain values.

/// The implementation of a cardinality.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CardinalityInterface {
    pub vptr: *const rt::Table,
}

impl CardinalityInterface {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const CARDINALITY_INTERFACE_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    /// Conservative estimate on the lower/upper bound of the number of
    /// calls allowed.
    #[inline]
    pub unsafe fn conservative_lower_bound(this: *const Self) -> i32 { 0 }

    #[inline]
    pub unsafe fn conservative_upper_bound(this: *const Self) -> i32 { i32::MAX }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CardinalityInterfaceVtable {
    pub destroy: unsafe fn(*mut CardinalityInterface),
    pub delete: unsafe fn(*mut CardinalityInterface),
    pub conservative_lower_bound: unsafe fn(*const CardinalityInterface) -> i32,
    pub conservative_upper_bound: unsafe fn(*const CardinalityInterface) -> i32,
    pub is_satisfied_by_call_count: unsafe fn(*const CardinalityInterface, i32) -> bool,
    pub is_saturated_by_call_count: unsafe fn(*const CardinalityInterface, i32) -> bool,
    pub describe_to: unsafe fn(*const CardinalityInterface, *mut basic_ostream),
}

pub static CARDINALITY_INTERFACE_VTABLE: rt::Const<(rt::VTable<CardinalityInterfaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CardinalityInterfaceVtable {
            destroy: CardinalityInterface::destroy,
            delete: |p0| unsafe {
                CardinalityInterface::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            conservative_lower_bound: CardinalityInterface::conservative_lower_bound,
            conservative_upper_bound: CardinalityInterface::conservative_upper_bound,
            is_satisfied_by_call_count: |p0, p1| rt::pure_virtual(),
            is_saturated_by_call_count: |p0, p1| rt::pure_virtual(),
            describe_to: |p0, p1| rt::pure_virtual(),
        },
    },));

/// A Cardinality is a copyable and IMMUTABLE (except by assignment)
/// object that specifies how many times a mock function is expected to
/// be called.  The implementation of Cardinality is just a std::shared_ptr
/// to const CardinalityInterface. Don't inherit from Cardinality!
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Cardinality {
    pub impl_: shared_ptr<CardinalityInterface, *const CardinalityInterface>,
}

impl Cardinality {
    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: Self) -> *mut Self {
        shared_ptr::<CardinalityInterface, *const CardinalityInterface>::assign(&raw mut (*this).impl_, p1.impl_);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        shared_ptr::<CardinalityInterface, *const CardinalityInterface>::destroy(&raw mut (*this).impl_);
    }

    /// Constructs a Cardinality from its implementation.
    #[inline]
    pub unsafe fn new(impl_: *const CardinalityInterface) -> Self {
        Self {
            impl_: shared_ptr::<CardinalityInterface, *const CardinalityInterface>::with_p::<
                ConstUniquePtr<CardinalityInterface>,
                CardinalityInterface,
                shared_ptr_shared_ptr_default_delete<CardinalityInterface, CardinalityInterface>,
            >(impl_),
        }
    }

    /// Conservative estimate on the lower/upper bound of the number of
    /// calls allowed.
    #[inline]
    pub unsafe fn conservative_lower_bound(self) -> i32 {
        let object = self.impl_.arrow();
        ((**(object as *const *const CardinalityInterfaceVtable)).conservative_lower_bound)(object)
    }

    #[inline]
    pub unsafe fn conservative_upper_bound(self) -> i32 {
        let object = self.impl_.arrow();
        ((**(object as *const *const CardinalityInterfaceVtable)).conservative_upper_bound)(object)
    }

    /// Returns true if and only if call_count calls will satisfy this
    /// cardinality.
    #[inline]
    pub unsafe fn is_satisfied_by_call_count(self, call_count: i32) -> bool {
        let object = self.impl_.arrow();
        BetweenCardinalityImpl::is_satisfied_by_call_count(object as *const BetweenCardinalityImpl, call_count)
    }

    /// Returns true if and only if call_count calls will saturate this
    /// cardinality.
    #[inline]
    pub unsafe fn is_saturated_by_call_count(self, call_count: i32) -> bool {
        let object = self.impl_.arrow();
        BetweenCardinalityImpl::is_saturated_by_call_count(object as *const BetweenCardinalityImpl, call_count)
    }

    /// Returns true if and only if call_count calls will over-saturate this
    /// cardinality, i.e. exceed the maximum number of allowed calls.
    #[inline]
    pub unsafe fn is_over_saturated_by_call_count(this: *const Self, call_count: i32) -> bool {
        let object = (*this).impl_.arrow();
        BetweenCardinalityImpl::is_saturated_by_call_count(object as *const BetweenCardinalityImpl, call_count)
            && !{
                let object_2 = (*this).impl_.arrow();
                BetweenCardinalityImpl::is_satisfied_by_call_count(
                    object_2 as *const BetweenCardinalityImpl,
                    call_count,
                )
            }
    }

    /// Describes self to an ostream
    #[inline]
    pub unsafe fn describe_to(self, os: *mut basic_ostream) {
        let object = self.impl_.arrow();
        BetweenCardinalityImpl::describe_to(object as *const BetweenCardinalityImpl, os);
    }
}

impl rt::Destroy for Cardinality {
    #[inline(always)]
    unsafe fn destroy(this: *mut Cardinality) { Cardinality::destroy(this) }
}
