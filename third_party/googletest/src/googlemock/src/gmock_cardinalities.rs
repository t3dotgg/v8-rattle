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

use crate::lib::memory::allocator;
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::basic_string;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_cardinalities::{
    Cardinality, CardinalityInterface,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::expect;
use rt::offset_of;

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

impl BetweenCardinalityImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CardinalityInterface::destroy(this as *mut CardinalityInterface); }

    #[inline]
    pub unsafe fn new(min: i32, max: i32) -> Self {
        let mut this = Self { base: CardinalityInterface::new(), min: if min >= 0 { min } else { 0 }, max: 0 };
        this.base.vptr = &raw const BETWEEN_CARDINALITY_IMPL_VTABLE.0.0.slots as *const rt::Table;
        this.max = if max >= this.min { max } else { this.min };
        rt::object!(ss = basic_stringstream::construct());
        if min < 0 {
            print_str(
                basic_ostream::shl_i32(
                    print_str(
                        print_str(
                            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c"The invocation lower bound must be >= 0, ".as_ptr(),
                        ),
                        c"but is actually ".as_ptr(),
                    ),
                    min,
                ),
                c".".as_ptr(),
            );
            {
                rt::temp!(t, basic_string<i8>);
                expect(
                    false,
                    c"../../third_party/googletest/src/googlemock/src/gmock-cardinalities.cc".as_ptr(),
                    58,
                    {
                        basic_stringstream::str(t.p(), ss);
                        t.live()
                    },
                );
            }
        } else if max < 0 {
            print_str(
                basic_ostream::shl_i32(
                    print_str(
                        print_str(
                            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c"The invocation upper bound must be >= 0, ".as_ptr(),
                        ),
                        c"but is actually ".as_ptr(),
                    ),
                    max,
                ),
                c".".as_ptr(),
            );
            {
                rt::temp!(t, basic_string<i8>);
                expect(
                    false,
                    c"../../third_party/googletest/src/googlemock/src/gmock-cardinalities.cc".as_ptr(),
                    62,
                    {
                        basic_stringstream::str(t.p(), ss);
                        t.live()
                    },
                );
            }
        } else if min > max {
            print_str(
                basic_ostream::shl_i32(
                    print_str(
                        basic_ostream::shl_i32(
                            print_str(
                                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                                c"The invocation upper bound (".as_ptr(),
                            ),
                            max,
                        ),
                        c") must be >= the invocation lower bound (".as_ptr(),
                    ),
                    min,
                ),
                c").".as_ptr(),
            );
            {
                rt::temp!(t, basic_string<i8>);
                expect(
                    false,
                    c"../../third_party/googletest/src/googlemock/src/gmock-cardinalities.cc".as_ptr(),
                    66,
                    {
                        basic_stringstream::str(t.p(), ss);
                        t.live()
                    },
                );
            }
        }
        this
    }

    /// Conservative estimate on the lower/upper bound of the number of
    /// calls allowed.
    #[inline]
    pub unsafe fn conservative_lower_bound(this: *const Self) -> i32 { (*this).min }

    #[inline]
    pub unsafe fn conservative_upper_bound(this: *const Self) -> i32 { (*this).max }

    #[inline]
    pub unsafe fn is_satisfied_by_call_count(this: *const Self, call_count: i32) -> bool {
        (*this).min <= call_count && call_count <= (*this).max
    }

    #[inline]
    pub unsafe fn is_saturated_by_call_count(this: *const Self, call_count: i32) -> bool { call_count >= (*this).max }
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
    pub describe_to: unsafe fn(*const BetweenCardinalityImpl, *mut basic_ostream),
}

pub static BETWEEN_CARDINALITY_IMPL_VTABLE: rt::Const<(rt::VTable<BetweenCardinalityImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BetweenCardinalityImplVtable {
            destroy: BetweenCardinalityImpl::destroy,
            delete: |p0| unsafe {
                BetweenCardinalityImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            conservative_lower_bound: BetweenCardinalityImpl::conservative_lower_bound,
            conservative_upper_bound: BetweenCardinalityImpl::conservative_upper_bound,
            is_satisfied_by_call_count: BetweenCardinalityImpl::is_satisfied_by_call_count,
            is_saturated_by_call_count: BetweenCardinalityImpl::is_saturated_by_call_count,
            describe_to: BetweenCardinalityImpl::describe_to,
        },
    },));

/// Formats "n times" in a human-friendly way.
#[inline]
pub unsafe fn format_times(ret: *mut basic_string<i8>, n: i32) {
    if n == 1 {
        <basic_string<i8>>::construct_with_s(ret, c"once".as_ptr(), rt::zeroed!(allocator<i8>));
    } else if n == 2 {
        <basic_string<i8>>::construct_with_s(ret, c"twice".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    } else {
        rt::object!(ss = basic_stringstream::construct());
        print_str(
            basic_ostream::shl_i32(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                n,
            ),
            c" times".as_ptr(),
        );
        basic_stringstream::str(ret, ss);
        return;
    }
}

impl BetweenCardinalityImpl {
    /// Describes the between(m, n) cardinality in human-friendly text.
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        if (*this).min == 0 {
            if (*this).max == 0 {
                print_str(os, c"never called".as_ptr());
            } else if (*this).max == i32::MAX {
                print_str(os, c"called any number of times".as_ptr());
            } else {
                {
                    rt::temp!(t, basic_string<i8>);
                    print_string(print_str(os, c"called at most ".as_ptr()), {
                        format_times(t.p(), (*this).max);
                        t.live()
                    });
                }
            }
        } else if (*this).min == (*this).max {
            {
                rt::temp!(t, basic_string<i8>);
                print_string(print_str(os, c"called ".as_ptr()), {
                    format_times(t.p(), (*this).min);
                    t.live()
                });
            }
        } else if (*this).max == i32::MAX {
            {
                rt::temp!(t, basic_string<i8>);
                print_string(print_str(os, c"called at least ".as_ptr()), {
                    format_times(t.p(), (*this).min);
                    t.live()
                });
            }
        } else {
            // 0 < min < max < INT_MAX
            print_str(
                basic_ostream::shl_i32(
                    print_str(
                        basic_ostream::shl_i32(print_str(os, c"called between ".as_ptr()), (*this).min),
                        c" and ".as_ptr(),
                    ),
                    (*this).max,
                ),
                c" times".as_ptr(),
            );
        }
    }
}

impl Cardinality {
    /// Describes the given actual call count to an ostream.
    /// Describes the given call count to an ostream.
    pub unsafe fn describe_actual_call_count_to(actual_call_count: i32, os: *mut basic_ostream) {
        if actual_call_count > 0 {
            {
                rt::temp!(t, basic_string<i8>);
                print_string(print_str(os, c"called ".as_ptr()), {
                    format_times(t.p(), actual_call_count);
                    t.live()
                });
            }
        } else {
            print_str(os, c"never called".as_ptr());
        }
    }
}

pub unsafe fn at_least(n: i32) -> Cardinality { between(n, i32::MAX) }

pub unsafe fn at_most(n: i32) -> Cardinality { between(0, n) }

pub unsafe fn any_number() -> Cardinality { at_least(0) }

pub unsafe fn between(min: i32, max: i32) -> Cardinality {
    Cardinality::new(rt::new_at(
        rt::operator_new(size_of::<BetweenCardinalityImpl>()) as *mut BetweenCardinalityImpl,
        BetweenCardinalityImpl::new(min, max),
    ) as *const CardinalityInterface)
}

pub unsafe fn exactly(n: i32) -> Cardinality { between(n, n) }
