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

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::lib::__memory::shared_ptr::shared_ptr;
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
pub struct CardinalityInterface_vtable {
    pub destroy: unsafe fn(*mut CardinalityInterface),
    pub delete: unsafe fn(*mut CardinalityInterface),
    pub ConservativeLowerBound: unsafe fn(*const CardinalityInterface) -> i32,
    pub ConservativeUpperBound: unsafe fn(*const CardinalityInterface) -> i32,
    pub IsSatisfiedByCallCount: unsafe fn(*const CardinalityInterface, i32) -> bool,
    pub IsSaturatedByCallCount: unsafe fn(*const CardinalityInterface, i32) -> bool,
    pub DescribeTo: unsafe fn(*const CardinalityInterface, *mut ostream),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CardinalityInterface {
    pub vptr: *const rt::Table,
}

pub static CardinalityInterface_VTABLE: rt::Const<(rt::VTable<CardinalityInterface_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CardinalityInterface_vtable {
            destroy: CardinalityInterface::dtor,
            delete: |p0| unsafe {
                CardinalityInterface::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ConservativeLowerBound: CardinalityInterface::ConservativeLowerBound,
            ConservativeUpperBound: CardinalityInterface::ConservativeUpperBound,
            IsSatisfiedByCallCount: |p0, p1| rt::pure_virtual(),
            IsSaturatedByCallCount: |p0, p1| rt::pure_virtual(),
            DescribeTo: |p0, p1| rt::pure_virtual(),
        },
    },));

impl CardinalityInterface {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const CardinalityInterface_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    /// Conservative estimate on the lower/upper bound of the number of
    /// calls allowed.
    #[inline]
    pub unsafe fn ConservativeLowerBound(this: *const Self) -> i32 { 0 }

    #[inline]
    pub unsafe fn ConservativeUpperBound(this: *const Self) -> i32 { i32::MAX }
}

/// A Cardinality is a copyable and IMMUTABLE (except by assignment)
/// object that specifies how many times a mock function is expected to
/// be called.  The implementation of Cardinality is just a std::shared_ptr
/// to const CardinalityInterface. Don't inherit from Cardinality!
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Cardinality {
    pub impl_: shared_ptr<CardinalityInterface, *const CardinalityInterface>,
}

impl rt::Destroy for Cardinality {
    #[inline(always)]
    unsafe fn destroy(this: *mut Cardinality) { Cardinality::dtor(this) }
}

impl Cardinality {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self {
        shared_ptr::<CardinalityInterface, *const CardinalityInterface>::__Cr_op_assign_T_ad9e7(
            &raw mut (*this).impl_,
            p1.impl_,
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        shared_ptr::<CardinalityInterface, *const CardinalityInterface>::dtor(&raw mut (*this).impl_);
    }

    /// Constructs a Cardinality from its implementation.
    #[inline]
    pub unsafe fn new(impl_: *const CardinalityInterface) -> Self {
        Self {
            impl_: shared_ptr::<CardinalityInterface, *const CardinalityInterface>::new_const_CardinalityInterface_0(
                impl_,
            ),
        }
    }

    /// Conservative estimate on the lower/upper bound of the number of
    /// calls allowed.
    #[inline]
    pub unsafe fn ConservativeLowerBound(self) -> i32 {
        let this_1 = self.impl_.op_arrow();
        ((**(this_1 as *const *const CardinalityInterface_vtable)).ConservativeLowerBound)(this_1)
    }

    #[inline]
    pub unsafe fn ConservativeUpperBound(self) -> i32 {
        let this_1 = self.impl_.op_arrow();
        ((**(this_1 as *const *const CardinalityInterface_vtable)).ConservativeUpperBound)(this_1)
    }

    /// Returns true if and only if call_count calls will satisfy this
    /// cardinality.
    #[inline]
    pub unsafe fn IsSatisfiedByCallCount(self, call_count: i32) -> bool {
        let this_1 = self.impl_.op_arrow();
        BetweenCardinalityImpl::IsSatisfiedByCallCount(this_1 as *const BetweenCardinalityImpl, call_count)
    }

    /// Returns true if and only if call_count calls will saturate this
    /// cardinality.
    #[inline]
    pub unsafe fn IsSaturatedByCallCount(self, call_count: i32) -> bool {
        let this_1 = self.impl_.op_arrow();
        BetweenCardinalityImpl::IsSaturatedByCallCount(this_1 as *const BetweenCardinalityImpl, call_count)
    }

    /// Returns true if and only if call_count calls will over-saturate this
    /// cardinality, i.e. exceed the maximum number of allowed calls.
    #[inline]
    pub unsafe fn IsOverSaturatedByCallCount(this: *const Self, call_count: i32) -> bool {
        let this_1 = (*this).impl_.op_arrow();
        BetweenCardinalityImpl::IsSaturatedByCallCount(this_1 as *const BetweenCardinalityImpl, call_count)
            && !{
                let this_2 = (*this).impl_.op_arrow();
                BetweenCardinalityImpl::IsSatisfiedByCallCount(this_2 as *const BetweenCardinalityImpl, call_count)
            }
    }

    /// Describes self to an ostream
    #[inline]
    pub unsafe fn DescribeTo(self, os: *mut ostream) {
        let this_1 = self.impl_.op_arrow();
        BetweenCardinalityImpl::DescribeTo(this_1 as *const BetweenCardinalityImpl, os);
    }
}
