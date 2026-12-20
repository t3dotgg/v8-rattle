// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/status_test_support.cc

use crate::lib::ios::{dec, hex};
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::string::basic_string;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    MatchResultListener, Matcher, MatcherDescriberInterface, MatcherInterfaceVtable, make_matcher,
};
use crate::third_party::inspector_protocol::crdtp::status::{Error, Status};

// Supports gtest, to conveniently match Status objects and
// get useful error messages when tests fail.
// Typically used with EXPECT_THAT, e.g.
//
// EXPECT_THAT(status, status_is(Error::JSON_PARSER_COLON_EXPECTED, 42));
//
// EXPECT_THAT(status, status_is_ok());

/// Prints a |status|, including its generated error message, error code, and
/// position. This is used by gtest for pretty printing actual vs. expected.
pub unsafe fn print_to(status: *const Status, os: *mut basic_ostream) {
    {
        rt::temp!(t, basic_string<i8>);
        Status::to_ascii_string(t.p(), status);
        print_str(
            basic_ostream::shl_usize(
                basic_ostream::shl_2(
                    print_str(
                        print_str(
                            basic_ostream::shl_i32(
                                basic_ostream::shl_2(
                                    print_str(print_string(os, t.live()), c" (error: 0x".as_ptr()),
                                    Some(hex),
                                ),
                                (*status).error as i32,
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
    pub base: MatcherInterfaceVtable<Status>,
    pub expected: Status,
}

impl StatusIsMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherInterfaceVtable::<Status>::destroy(this as *mut MatcherInterfaceVtable<Status>);
    }

    #[inline]
    pub unsafe fn new(status: Status) -> Self {
        let mut this = Self { base: MatcherInterfaceVtable::<Status>::new(), expected: status };
        this.base.base.vptr = &raw const STATUS_IS_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, status: Status, listener: *mut MatchResultListener) -> bool {
        status.error == (*this).expected.error && status.pos == (*this).expected.pos
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        print_str(os, c"equals to ".as_ptr());
        print_to(&raw const (*this).expected, os);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusIsMatcherVtable {
    pub destroy: unsafe fn(*mut StatusIsMatcher),
    pub delete: unsafe fn(*mut StatusIsMatcher),
    pub describe_to: unsafe fn(*const StatusIsMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const StatusIsMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const StatusIsMatcher, Status, *mut MatchResultListener) -> bool,
}

pub static STATUS_IS_MATCHER_VTABLE: rt::Const<(rt::VTable<StatusIsMatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StatusIsMatcherVtable {
        destroy: StatusIsMatcher::destroy,
        delete: |p0| unsafe {
            StatusIsMatcher::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: StatusIsMatcher::describe_to,
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: StatusIsMatcher::match_and_explain,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusIsOkMatcher {
    pub base: MatcherInterfaceVtable<Status>,
}

impl StatusIsOkMatcher {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherInterfaceVtable::<Status>::new() };
        this.base.base.vptr = &raw const STATUS_IS_OK_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherInterfaceVtable::<Status>::destroy(this as *mut MatcherInterfaceVtable<Status>);
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, status: Status, listener: *mut MatchResultListener) -> bool {
        status.ok()
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) { print_str(os, c"is ok".as_ptr()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusIsOkMatcherVtable {
    pub destroy: unsafe fn(*mut StatusIsOkMatcher),
    pub delete: unsafe fn(*mut StatusIsOkMatcher),
    pub describe_to: unsafe fn(*const StatusIsOkMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const StatusIsOkMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const StatusIsOkMatcher, Status, *mut MatchResultListener) -> bool,
}

pub static STATUS_IS_OK_MATCHER_VTABLE: rt::Const<(rt::VTable<StatusIsOkMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StatusIsOkMatcherVtable {
            destroy: StatusIsOkMatcher::destroy,
            delete: |p0| unsafe {
                StatusIsOkMatcher::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: StatusIsOkMatcher::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: StatusIsOkMatcher::match_and_explain,
        },
    },));

/// Matches any status with |status.ok()|.
pub unsafe fn status_is_ok(ret: *mut Matcher<Status>) {
    make_matcher::<Status>(
        ret,
        rt::new_at(rt::operator_new(size_of::<StatusIsOkMatcher>()) as *mut StatusIsOkMatcher, StatusIsOkMatcher::new())
            as *const MatcherInterfaceVtable<Status>,
    );
}

/// Matches any status with |error| and |pos|.
pub unsafe fn status_is(ret: *mut Matcher<Status>, error: Error, pos: usize) {
    make_matcher::<Status>(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<StatusIsMatcher>()) as *mut StatusIsMatcher,
            StatusIsMatcher::new(Status::with_error(error, pos)),
        ) as *const MatcherInterfaceVtable<Status>,
    );
}
