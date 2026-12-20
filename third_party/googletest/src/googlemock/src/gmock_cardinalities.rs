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

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::sstream::stringstream;
use crate::lib::string::basic_string;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_cardinalities::{
    Cardinality, CardinalityInterface,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::Expect;
use rt::offset_of;

// Google Mock - a framework for writing C++ mock classes.
//
// This file implements cardinalities.

/// Implements the Between(m, n) cardinality.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BetweenCardinalityImpl {
    pub base: CardinalityInterface,
    pub min_: i32,
    pub max_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BetweenCardinalityImpl_vtable {
    pub destroy: unsafe fn(*mut BetweenCardinalityImpl),
    pub delete: unsafe fn(*mut BetweenCardinalityImpl),
    pub ConservativeLowerBound: unsafe fn(*const BetweenCardinalityImpl) -> i32,
    pub ConservativeUpperBound: unsafe fn(*const BetweenCardinalityImpl) -> i32,
    pub IsSatisfiedByCallCount: unsafe fn(*const BetweenCardinalityImpl, i32) -> bool,
    pub IsSaturatedByCallCount: unsafe fn(*const BetweenCardinalityImpl, i32) -> bool,
    pub DescribeTo: unsafe fn(*const BetweenCardinalityImpl, *mut ostream),
}

pub static BetweenCardinalityImpl_VTABLE: rt::Const<(rt::VTable<BetweenCardinalityImpl_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BetweenCardinalityImpl_vtable {
            destroy: BetweenCardinalityImpl::dtor,
            delete: |p0| unsafe {
                BetweenCardinalityImpl::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ConservativeLowerBound: BetweenCardinalityImpl::ConservativeLowerBound,
            ConservativeUpperBound: BetweenCardinalityImpl::ConservativeUpperBound,
            IsSatisfiedByCallCount: BetweenCardinalityImpl::IsSatisfiedByCallCount,
            IsSaturatedByCallCount: BetweenCardinalityImpl::IsSaturatedByCallCount,
            DescribeTo: BetweenCardinalityImpl::DescribeTo,
        },
    },));

impl BetweenCardinalityImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CardinalityInterface::dtor(this as *mut CardinalityInterface); }

    #[inline]
    pub unsafe fn new(min: i32, max: i32) -> Self {
        let mut this = Self { base: CardinalityInterface::new(), min_: if min >= 0 { min } else { 0 }, max_: 0 };
        this.base.vptr = &raw const BetweenCardinalityImpl_VTABLE.0.0.slots as *const rt::Table;
        this.max_ = if max >= this.min_ { max } else { this.min_ };
        rt::local!(ss, stringstream);
        stringstream::ctor(ss);
        let _ss = rt::guard(ss);
        if min < 0 {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c"The invocation lower bound must be >= 0, ".as_ptr(),
                        ),
                        c"but is actually ".as_ptr(),
                    ),
                    min,
                ),
                c".".as_ptr(),
            );
            {
                rt::temp!(t_1, basic_string<i8>);
                Expect(
                    false,
                    c"../../third_party/googletest/src/googlemock/src/gmock-cardinalities.cc".as_ptr(),
                    58,
                    {
                        stringstream::str__const(t_1.p(), ss);
                        t_1.live()
                    },
                );
            }
        } else if max < 0 {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c"The invocation upper bound must be >= 0, ".as_ptr(),
                        ),
                        c"but is actually ".as_ptr(),
                    ),
                    max,
                ),
                c".".as_ptr(),
            );
            {
                rt::temp!(t_2, basic_string<i8>);
                Expect(
                    false,
                    c"../../third_party/googletest/src/googlemock/src/gmock-cardinalities.cc".as_ptr(),
                    62,
                    {
                        stringstream::str__const(t_2.p(), ss);
                        t_2.live()
                    },
                );
            }
        } else if min > max {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(
                                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
                rt::temp!(t_3, basic_string<i8>);
                Expect(
                    false,
                    c"../../third_party/googletest/src/googlemock/src/gmock-cardinalities.cc".as_ptr(),
                    66,
                    {
                        stringstream::str__const(t_3.p(), ss);
                        t_3.live()
                    },
                );
            }
        }
        this
    }

    /// Conservative estimate on the lower/upper bound of the number of
    /// calls allowed.
    #[inline]
    pub unsafe fn ConservativeLowerBound(this: *const Self) -> i32 { (*this).min_ }

    #[inline]
    pub unsafe fn ConservativeUpperBound(this: *const Self) -> i32 { (*this).max_ }

    #[inline]
    pub unsafe fn IsSatisfiedByCallCount(this: *const Self, call_count: i32) -> bool {
        (*this).min_ <= call_count && call_count <= (*this).max_
    }

    #[inline]
    pub unsafe fn IsSaturatedByCallCount(this: *const Self, call_count: i32) -> bool { call_count >= (*this).max_ }
}

/// Formats "n times" in a human-friendly way.
#[inline]
pub unsafe fn FormatTimes(ret: *mut basic_string<i8>, n: i32) {
    if n == 1 {
        <basic_string<i8>>::ctor_0(ret, c"once".as_ptr(), rt::zeroed!(allocator<i8>));
    } else if n == 2 {
        <basic_string<i8>>::ctor_0(ret, c"twice".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    } else {
        rt::local!(ss, stringstream);
        stringstream::ctor(ss);
        let _ss = rt::guard(ss);
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32((ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, n),
            c" times".as_ptr(),
        );
        stringstream::str__const(ret, ss);
        return;
    }
}

impl BetweenCardinalityImpl {
    /// Describes the Between(m, n) cardinality in human-friendly text.
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        if (*this).min_ == 0 {
            if (*this).max_ == 0 {
                op_shl_char_traits_i8_i8_ptr(os, c"never called".as_ptr());
            } else if (*this).max_ == i32::MAX {
                op_shl_char_traits_i8_i8_ptr(os, c"called any number of times".as_ptr());
            } else {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(os, c"called at most ".as_ptr()),
                        {
                            FormatTimes(t_1.p(), (*this).max_);
                            t_1.live()
                        },
                    );
                }
            }
        } else if (*this).min_ == (*this).max_ {
            {
                rt::temp!(t_2, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(os, c"called ".as_ptr()), {
                    FormatTimes(t_2.p(), (*this).min_);
                    t_2.live()
                });
            }
        } else if (*this).max_ == i32::MAX {
            {
                rt::temp!(t_3, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(os, c"called at least ".as_ptr()),
                    {
                        FormatTimes(t_3.p(), (*this).min_);
                        t_3.live()
                    },
                );
            }
        } else {
            // 0 < min_ < max_ < INT_MAX
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(os, c"called between ".as_ptr()),
                            (*this).min_,
                        ),
                        c" and ".as_ptr(),
                    ),
                    (*this).max_,
                ),
                c" times".as_ptr(),
            );
        }
    }
}

impl Cardinality {
    /// Describes the given actual call count to an ostream.
    /// Describes the given call count to an ostream.
    pub unsafe fn DescribeActualCallCountTo(actual_call_count: i32, os: *mut ostream) {
        if actual_call_count > 0 {
            {
                rt::temp!(t_1, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(os, c"called ".as_ptr()), {
                    FormatTimes(t_1.p(), actual_call_count);
                    t_1.live()
                });
            }
        } else {
            op_shl_char_traits_i8_i8_ptr(os, c"never called".as_ptr());
        }
    }
}

pub unsafe fn AtLeast(n: i32) -> Cardinality { Between(n, i32::MAX) }

pub unsafe fn AtMost(n: i32) -> Cardinality { Between(0, n) }

pub unsafe fn AnyNumber() -> Cardinality { AtLeast(0) }

pub unsafe fn Between(min: i32, max: i32) -> Cardinality {
    Cardinality::new(rt::new_at(
        rt::operator_new(size_of::<BetweenCardinalityImpl>()) as *mut BetweenCardinalityImpl,
        BetweenCardinalityImpl::new(min, max),
    ) as *const CardinalityInterface)
}

pub unsafe fn Exactly(n: i32) -> Cardinality { Between(n, n) }
