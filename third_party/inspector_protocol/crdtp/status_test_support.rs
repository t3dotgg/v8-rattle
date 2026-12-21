// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/status_test_support.cc

use std::ptr;
use crate::lib::ios::{dec_plain, hex_plain};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::string::string;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    MatchResultListener, Matcher, MatcherDescriberInterface, MatcherInterface, make_matcher,
};
use crate::third_party::inspector_protocol::crdtp::status::{Error, Status};
use rt::{Place as _, Ptr, Text as _};

// Supports gtest, to conveniently match Status objects and
// get useful error messages when tests fail.
// Typically used with EXPECT_THAT, e.g.
//
// EXPECT_THAT(status, status_is(Error::JSON_PARSER_COLON_EXPECTED, 42));
//
// EXPECT_THAT(status, status_is_ok());

/// Prints a |status|, including its generated error message, error code, and
/// position. This is used by gtest for pretty printing actual vs. expected.
pub unsafe fn print_to(status: Ptr<Status>, os: Ptr<ostream>) {
    rt::object!(string, t = status.to_ascii_string());
    print_str(
        print_str(
            print_str(
                print_str(print_string(os, t), c" (error: 0x".p()).shl_2(Some(hex_plain)).shl_i32(status.error as i32),
                c", ".p(),
            ),
            c"pos: ".p(),
        )
        .shl_2(Some(dec_plain))
        .shl_usize(status.pos),
        c")".p(),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusIsMatcher {
    pub base: MatcherInterface<Status>,
    pub expected: Status,
}

rt::derives!(StatusIsMatcher, base: MatcherInterface<Status>);

impl StatusIsMatcher {
    #[inline]
    pub unsafe fn destroy(&self) { MatcherInterface::<Status>::destroy(self); }

    #[inline]
    pub unsafe fn new(status: Status) -> Self {
        let mut this = Self { base: MatcherInterface::<Status>::new_status(), expected: status };
        this.vptr = Ptr::new(rt::table!(STATUS_IS_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, status: Status, listener: Ptr<MatchResultListener>) -> bool {
        status.error == self.expected.error && status.pos == self.expected.pos
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        print_str(os, c"equals to ".p());
        print_to(self.expected.p(), os);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusIsMatcherVtable {
    pub destroy: unsafe fn(*mut StatusIsMatcher),
    pub delete: unsafe fn(*mut StatusIsMatcher),
    pub describe_to: unsafe fn(*const StatusIsMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const StatusIsMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const StatusIsMatcher, Status, *mut MatchResultListener) -> bool,
}

pub static STATUS_IS_MATCHER_VTABLE: rt::Const<(rt::VTable<StatusIsMatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StatusIsMatcherVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(p1, Ptr::new(p2)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusIsOkMatcher {
    pub base: MatcherInterface<Status>,
}

rt::derives!(StatusIsOkMatcher, base: MatcherInterface<Status>);

impl StatusIsOkMatcher {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherInterface::<Status>::new_status() };
        this.vptr = Ptr::new(rt::table!(STATUS_IS_OK_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { MatcherInterface::<Status>::destroy(self); }

    #[inline]
    pub unsafe fn match_and_explain(&self, status: Status, listener: Ptr<MatchResultListener>) -> bool { status.ok() }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) { print_str(os, c"is ok".p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusIsOkMatcherVtable {
    pub destroy: unsafe fn(*mut StatusIsOkMatcher),
    pub delete: unsafe fn(*mut StatusIsOkMatcher),
    pub describe_to: unsafe fn(*const StatusIsOkMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const StatusIsOkMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const StatusIsOkMatcher, Status, *mut MatchResultListener) -> bool,
}

pub static STATUS_IS_OK_MATCHER_VTABLE: rt::Const<(rt::VTable<StatusIsOkMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StatusIsOkMatcherVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(p1, Ptr::new(p2)) },
        },
    },));

/// Matches any status with |status.ok()|.
pub unsafe fn status_is_ok(ret: Ptr<Matcher<Status>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<StatusIsOkMatcher>()).cast::<StatusIsOkMatcher>(),
            StatusIsOkMatcher::new(),
        )
        .cast(),
    );
}

/// Matches any status with |error| and |pos|.
pub unsafe fn status_is(ret: Ptr<Matcher<Status>>, error: Error, pos: usize) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<StatusIsMatcher>()).cast::<StatusIsMatcher>(),
            StatusIsMatcher::new(Status::with_error(error, pos)),
        )
        .cast(),
    );
}
