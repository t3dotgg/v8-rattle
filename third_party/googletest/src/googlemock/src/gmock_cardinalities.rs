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
// From third_party/googletest/src/googlemock/src/gmock-cardinalities.cc

use std::ptr;
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_cardinalities::{
    Cardinality, CardinalityInterface,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::expect;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

// Google Mock - a framework for writing C++ mock classes.
//
// This file implements cardinalities.

/// Implements the between(m, n) cardinality.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BetweenCardinalityImpl {
    pub base: CardinalityInterface,
    pub min: i32,
    pub max: i32,
}

rt::derives!(BetweenCardinalityImpl, base: CardinalityInterface);

impl BetweenCardinalityImpl {
    #[inline]
    pub unsafe fn destroy(&self) { CardinalityInterface::destroy(self); }

    #[inline]
    pub unsafe fn new(min: i32, max: i32) -> Self {
        let mut this = Self { base: CardinalityInterface::new(), min: if min >= 0 { min } else { 0 }, max: 0 };
        this.vptr = Ptr::new(rt::table!(BETWEEN_CARDINALITY_IMPL_VTABLE));
        this.max = if max >= this.min { max } else { this.min };
        rt::object!(ss = stringstream::construct());
        if min < 0 {
            print_str(
                print_str(
                    print_str(
                        ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                        c"The invocation lower bound must be >= 0, ".p(),
                    ),
                    c"but is actually ".p(),
                )
                .shl_i32(min),
                c".".p(),
            );
            rt::object!(string, t = ss.str());
            expect(false, c"../../third_party/googletest/src/googlemock/src/gmock-cardinalities.cc".p(), 58, t);
        } else if max < 0 {
            print_str(
                print_str(
                    print_str(
                        ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                        c"The invocation upper bound must be >= 0, ".p(),
                    ),
                    c"but is actually ".p(),
                )
                .shl_i32(max),
                c".".p(),
            );
            rt::object!(string, t = ss.str());
            expect(false, c"../../third_party/googletest/src/googlemock/src/gmock-cardinalities.cc".p(), 62, t);
        } else if min > max {
            print_str(
                print_str(
                    print_str(
                        ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                        c"The invocation upper bound (".p(),
                    )
                    .shl_i32(max),
                    c") must be >= the invocation lower bound (".p(),
                )
                .shl_i32(min),
                c").".p(),
            );
            rt::object!(string, t = ss.str());
            expect(false, c"../../third_party/googletest/src/googlemock/src/gmock-cardinalities.cc".p(), 66, t);
        }
        this
    }

    /// Conservative estimate on the lower/upper bound of the number of
    /// calls allowed.
    #[inline]
    pub unsafe fn conservative_lower_bound(&self) -> i32 { self.min }

    #[inline]
    pub unsafe fn conservative_upper_bound(&self) -> i32 { self.max }

    #[inline]
    pub unsafe fn is_satisfied_by_call_count(&self, call_count: i32) -> bool {
        self.min <= call_count && call_count <= self.max
    }

    #[inline]
    pub unsafe fn is_saturated_by_call_count(&self, call_count: i32) -> bool { call_count >= self.max }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BetweenCardinalityImplVtable {
    pub destroy: unsafe fn(*mut BetweenCardinalityImpl),
    pub delete: unsafe fn(*mut BetweenCardinalityImpl),
    pub conservative_lower_bound: unsafe fn(*const BetweenCardinalityImpl) -> i32,
    pub conservative_upper_bound: unsafe fn(*const BetweenCardinalityImpl) -> i32,
    pub is_satisfied_by_call_count: unsafe fn(*const BetweenCardinalityImpl, i32) -> bool,
    pub is_saturated_by_call_count: unsafe fn(*const BetweenCardinalityImpl, i32) -> bool,
    pub describe_to: unsafe fn(*const BetweenCardinalityImpl, *mut ostream),
}

pub static BETWEEN_CARDINALITY_IMPL_VTABLE: rt::Const<(rt::VTable<BetweenCardinalityImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BetweenCardinalityImplVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            conservative_lower_bound: |p0| unsafe { (*p0).conservative_lower_bound() },
            conservative_upper_bound: |p0| unsafe { (*p0).conservative_upper_bound() },
            is_satisfied_by_call_count: |p0, p1| unsafe { (*p0).is_satisfied_by_call_count(p1) },
            is_saturated_by_call_count: |p0, p1| unsafe { (*p0).is_saturated_by_call_count(p1) },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        },
    },));

/// Formats "n times" in a human-friendly way.
#[inline]
pub unsafe fn format_times(ret: Ptr<string>, n: i32) {
    if n == 1 {
        *ret.m() = string::with_value(c"once".p(), rt::zeroed!(allocator<i8>));
    } else if n == 2 {
        *ret.m() = string::with_value(c"twice".p(), rt::zeroed!(allocator<i8>));
        return;
    } else {
        rt::object!(ss = stringstream::construct());
        print_str(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_i32(n), c" times".p());
        ss.str(ret);
        return;
    }
}

impl BetweenCardinalityImpl {
    /// Describes the between(m, n) cardinality in human-friendly text.
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        if self.min == 0 {
            if self.max == 0 {
                print_str(os, c"never called".p());
            } else if self.max == i32::MAX {
                print_str(os, c"called any number of times".p());
            } else {
                let a = print_str(os, c"called at most ".p());
                rt::object!(string, t = format_times(self.max));
                print_string(a, t);
            }
        } else if self.min == self.max {
            let a = print_str(os, c"called ".p());
            rt::object!(string, t = format_times(self.min));
            print_string(a, t);
        } else if self.max == i32::MAX {
            let a = print_str(os, c"called at least ".p());
            rt::object!(string, t = format_times(self.min));
            print_string(a, t);
        } else {
            // 0 < min < max < INT_MAX
            print_str(
                print_str(print_str(os, c"called between ".p()).shl_i32(self.min), c" and ".p()).shl_i32(self.max),
                c" times".p(),
            );
        }
    }
}

impl Cardinality {
    /// Describes the given actual call count to an ostream.
    /// Describes the given call count to an ostream.
    pub unsafe fn describe_actual_call_count_to(actual_call_count: i32, os: Ptr<ostream>) {
        if actual_call_count > 0 {
            let a = print_str(os, c"called ".p());
            rt::object!(string, t = format_times(actual_call_count));
            print_string(a, t);
        } else {
            print_str(os, c"never called".p());
        }
    }
}

pub unsafe fn at_least(n: i32) -> Cardinality { between(n, i32::MAX) }

pub unsafe fn at_most(n: i32) -> Cardinality { between(0, n) }

pub unsafe fn any_number() -> Cardinality { at_least(0) }

pub unsafe fn between(min: i32, max: i32) -> Cardinality {
    Cardinality::new(
        rt::new_at(
            rt::operator_new(size_of::<BetweenCardinalityImpl>()).cast::<BetweenCardinalityImpl>(),
            BetweenCardinalityImpl::new(min, max),
        )
        .cast(),
    )
}

pub unsafe fn exactly(n: i32) -> Cardinality { between(n, n) }
