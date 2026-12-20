// Copyright 2005, Google Inc.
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
// From third_party/googletest/src/googletest/include/gtest/internal/gtest-death-test-internal.h

use crate::lib::string::basic_string;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher_string_ref, PolymorphicMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::Close;
use crate::third_party::googletest::src::googletest::src::gtest_death_test::DeathTestImpl;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    ContainsRegex_const_i8_ptr, ContainsRegex_string,
};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatchesRegexMatcher;

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn MakeDeathTestMatcher(ret: *mut Matcher_string_ref, regex: *const i8) {
    PolymorphicMatcher::<MatchesRegexMatcher>::testing_to_Matcher_string_ref_string_ref_const_629_4eea3(
        ret,
        &rt::scoped(ContainsRegex_const_i8_ptr(regex)).0,
    );
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn MakeDeathTestMatcher_string_ref(ret: *mut Matcher_string_ref, regex: *const basic_string<i8>) {
    PolymorphicMatcher::<MatchesRegexMatcher>::testing_to_Matcher_string_ref_string_ref_const_629_4eea3(
        ret,
        &rt::scoped(ContainsRegex_string(regex)).0,
    );
}

/// If a Matcher<const ::std::string&> is passed to EXPECT_DEATH (etc.), it's
/// used directly.
#[inline]
pub unsafe fn MakeDeathTestMatcher_Matcher_string_ref(ret: *mut Matcher_string_ref, matcher: *mut Matcher_string_ref) {
    *ret = Matcher_string_ref::testing_new_Matcher_string_ref_ref_f8801(matcher);
}

// DeathTest is a class that hides much of the complexity of the
// GTEST_DEATH_TEST_ macro.  It is abstract; its static Create method
// returns a concrete class that depends on the prevailing death test
// style, as defined by the --gtest_death_test_style and/or
// --gtest_internal_run_death_test flags.

/// In describing the results of death tests, these terms are used with
/// the corresponding definitions:
///
/// exit status:  The integer exit information in the format specified
///               by wait(2)
/// exit code:    The integer code passed to exit(3), _Exit(2), or
///               returned from main()
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeathTest_vtable {
    pub destroy: unsafe fn(*mut DeathTest),
    pub delete: unsafe fn(*mut DeathTest),
    pub AssumeRole: unsafe fn(*mut DeathTest) -> DeathTest_TestRole,
    pub Wait: unsafe fn(*mut DeathTest) -> i32,
    pub Passed: unsafe fn(*mut DeathTest, bool) -> bool,
    pub Abort: unsafe fn(*mut DeathTest, DeathTest_AbortReason),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeathTest {
    pub vptr: *const rt::Table,
}

pub static DeathTest_VTABLE: rt::Const<(rt::VTable<DeathTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeathTest_vtable {
        destroy: DeathTest::dtor,
        delete: |p0| unsafe {
            DeathTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        AssumeRole: |p0| rt::pure_virtual(),
        Wait: |p0| rt::pure_virtual(),
        Passed: |p0, p1| rt::pure_virtual(),
        Abort: |p0, p1| rt::pure_virtual(),
    },
},));

impl DeathTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

/// A helper class that aborts a death test when it's deleted.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeathTest_ReturnSentinel {
    pub test_: *mut DeathTest,
}

impl rt::Destroy for DeathTest_ReturnSentinel {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeathTest_ReturnSentinel) { DeathTest_ReturnSentinel::dtor(this) }
}

impl DeathTest_ReturnSentinel {
    #[inline]
    pub unsafe fn new(test: *mut DeathTest) -> Self { Self { test_: test } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DeathTestImpl::Abort((*this).test_ as *mut DeathTestImpl, DeathTest::TEST_ENCOUNTERED_RETURN_STATEMENT);
    }
}

/// An enumeration of possible roles that may be taken when a death
/// test is encountered.  EXECUTE means that the death test logic should
/// be executed immediately.  OVERSEE means that the program should prepare
/// the appropriate environment for a child process to execute the death
/// test, then wait for it to complete.
pub type DeathTest_TestRole = u32;
impl DeathTest {
    pub const OVERSEE_TEST: DeathTest_TestRole = 0;
    pub const EXECUTE_TEST: DeathTest_TestRole = 1;
}

/// An enumeration of the three reasons that a test might be aborted.
pub type DeathTest_AbortReason = u32;
impl DeathTest {
    pub const TEST_ENCOUNTERED_RETURN_STATEMENT: DeathTest_AbortReason = 0;
    pub const TEST_THREW_EXCEPTION: DeathTest_AbortReason = 1;
    pub const TEST_DID_NOT_DIE: DeathTest_AbortReason = 2;
}

/// Factory interface for death tests.  May be mocked out for testing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeathTestFactory_vtable {
    pub destroy: unsafe fn(*mut DeathTestFactory),
    pub delete: unsafe fn(*mut DeathTestFactory),
    pub Create: unsafe fn(
        *mut DeathTestFactory,
        *const i8,
        *mut Matcher_string_ref,
        *const i8,
        i32,
        *mut *mut DeathTest,
    ) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeathTestFactory {
    pub vptr: *const rt::Table,
}

pub static DeathTestFactory_VTABLE: rt::Const<(rt::VTable<DeathTestFactory_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeathTestFactory_vtable {
        destroy: DeathTestFactory::dtor,
        delete: |p0| unsafe {
            DeathTestFactory::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Create: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
    },
},));

impl DeathTestFactory {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const DeathTestFactory_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

/// A concrete DeathTestFactory implementation for normal use.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultDeathTestFactory {
    pub base: DeathTestFactory,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultDeathTestFactory_vtable {
    pub destroy: unsafe fn(*mut DefaultDeathTestFactory),
    pub delete: unsafe fn(*mut DefaultDeathTestFactory),
    pub Create: unsafe fn(
        *mut DefaultDeathTestFactory,
        *const i8,
        *mut Matcher_string_ref,
        *const i8,
        i32,
        *mut *mut DeathTest,
    ) -> bool,
}

pub static DefaultDeathTestFactory_VTABLE: rt::Const<(rt::VTable<DefaultDeathTestFactory_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultDeathTestFactory_vtable {
            destroy: DefaultDeathTestFactory::dtor,
            delete: |p0| unsafe {
                DefaultDeathTestFactory::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Create: DefaultDeathTestFactory::Create,
        },
    },));

impl DefaultDeathTestFactory {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: DeathTestFactory::new() };
        this.base.vptr = &raw const DefaultDeathTestFactory_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeathTestFactory::dtor(this as *mut DeathTestFactory); }
}

/// A class representing the parsed contents of the
/// --gtest_internal_run_death_test flag, as it existed when
/// RUN_ALL_TESTS was called.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalRunDeathTestFlag {
    pub file_: basic_string<i8>,
    pub line_: i32,
    pub index_: i32,
    pub write_fd_: i32,
}

impl InternalRunDeathTestFlag {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, a_file: *const basic_string<i8>, a_line: i32, an_index: i32, a_write_fd: i32) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).file_, a_file);
        (*this).line_ = a_line;
        (*this).index_ = an_index;
        (*this).write_fd_ = a_write_fd;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).write_fd_ >= 0 {
            Close((*this).write_fd_);
        }
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).file_);
    }

    #[inline]
    pub unsafe fn file(this: *const Self) -> *const basic_string<i8> { &raw const (*this).file_ }

    #[inline]
    pub unsafe fn line(this: *const Self) -> i32 { (*this).line_ }

    #[inline]
    pub unsafe fn index(this: *const Self) -> i32 { (*this).index_ }

    #[inline]
    pub unsafe fn write_fd(this: *const Self) -> i32 { (*this).write_fd_ }
}
