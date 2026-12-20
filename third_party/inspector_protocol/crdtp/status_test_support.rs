// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/status_test_support.cc

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::ios::{dec, hex};
use crate::lib::string::basic_string;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MakeMatcher_Status;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    MatchResultListener, Matcher, MatcherDescriberInterface, MatcherInterface,
};
use crate::third_party::inspector_protocol::crdtp::status::{Error, Status};

// Supports gtest, to conveniently match Status objects and
// get useful error messages when tests fail.
// Typically used with EXPECT_THAT, e.g.
//
// EXPECT_THAT(status, StatusIs(Error::JSON_PARSER_COLON_EXPECTED, 42));
//
// EXPECT_THAT(status, StatusIsOk());

/// Prints a |status|, including its generated error message, error code, and
/// position. This is used by gtest for pretty printing actual vs. expected.
pub unsafe fn PrintTo(status: *const Status, os: *mut ostream) {
    {
        rt::temp!(t_1, basic_string<i8>);
        Status::ToASCIIString(t_1.p(), status);
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                ostream::__Cr_op_shl_fn_912af(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_i32(
                                ostream::__Cr_op_shl_fn_912af(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_i8_char_traits_i8_allocator_i8(os, t_1.live()),
                                        c" (error: 0x".as_ptr(),
                                    ),
                                    Some(hex),
                                ),
                                (*status).error,
                            ),
                            c", ".as_ptr(),
                        ),
                        c"pos: ".as_ptr(),
                    ),
                    Some(dec),
                ),
                (*status).pos,
            ),
            c")".as_ptr(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusIsMatcher {
    pub base: MatcherInterface<Status>,
    pub expected_: Status,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusIsMatcher_vtable {
    pub destroy: unsafe fn(*mut StatusIsMatcher),
    pub delete: unsafe fn(*mut StatusIsMatcher),
    pub DescribeTo: unsafe fn(*const StatusIsMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const StatusIsMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const StatusIsMatcher, Status, *mut MatchResultListener) -> bool,
}

pub static StatusIsMatcher_VTABLE: rt::Const<(rt::VTable<StatusIsMatcher_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StatusIsMatcher_vtable {
        destroy: StatusIsMatcher::dtor,
        delete: |p0| unsafe {
            StatusIsMatcher::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: StatusIsMatcher::DescribeTo,
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: StatusIsMatcher::MatchAndExplain,
    },
},));

impl StatusIsMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MatcherInterface::<Status>::testing_dtor_d769f(this as *mut MatcherInterface<Status>);
    }

    #[inline]
    pub unsafe fn new(status: Status) -> Self {
        let mut this = Self { base: MatcherInterface::<Status>::testing_new_26c59(), expected_: status };
        this.base.base.vptr = &raw const StatusIsMatcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, status: Status, listener: *mut MatchResultListener) -> bool {
        status.error == (*this).expected_.error && status.pos == (*this).expected_.pos
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(os, c"equals to ".as_ptr());
        PrintTo(&raw const (*this).expected_, os);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusIsOkMatcher {
    pub base: MatcherInterface<Status>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusIsOkMatcher_vtable {
    pub destroy: unsafe fn(*mut StatusIsOkMatcher),
    pub delete: unsafe fn(*mut StatusIsOkMatcher),
    pub DescribeTo: unsafe fn(*const StatusIsOkMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const StatusIsOkMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const StatusIsOkMatcher, Status, *mut MatchResultListener) -> bool,
}

pub static StatusIsOkMatcher_VTABLE: rt::Const<(rt::VTable<StatusIsOkMatcher_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StatusIsOkMatcher_vtable {
            destroy: StatusIsOkMatcher::dtor,
            delete: |p0| unsafe {
                StatusIsOkMatcher::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: StatusIsOkMatcher::DescribeTo,
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: StatusIsOkMatcher::MatchAndExplain,
        },
    },));

impl StatusIsOkMatcher {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherInterface::<Status>::testing_new_26c59() };
        this.base.base.vptr = &raw const StatusIsOkMatcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MatcherInterface::<Status>::testing_dtor_d769f(this as *mut MatcherInterface<Status>);
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, status: Status, listener: *mut MatchResultListener) -> bool {
        status.ok()
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(os, c"is ok".as_ptr());
    }
}

/// Matches any status with |status.ok()|.
pub unsafe fn StatusIsOk(ret: *mut Matcher<Status>) {
    MakeMatcher_Status(
        ret,
        rt::new_at(rt::operator_new(size_of::<StatusIsOkMatcher>()) as *mut StatusIsOkMatcher, StatusIsOkMatcher::new())
            as *const MatcherInterface<Status>,
    );
}

/// Matches any status with |error| and |pos|.
pub unsafe fn StatusIs(ret: *mut Matcher<Status>, error: Error, pos: usize) {
    MakeMatcher_Status(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<StatusIsMatcher>()) as *mut StatusIsMatcher,
            StatusIsMatcher::new(Status::new_Error(error, pos)),
        ) as *const MatcherInterface<Status>,
    );
}
