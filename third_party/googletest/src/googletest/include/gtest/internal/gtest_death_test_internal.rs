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

use std::ptr;
use crate::lib::string::string;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::close;
use crate::third_party::googletest::src::googletest::src::gtest_death_test::DeathTestImpl;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    contains_regex_str, contains_regex_string,
};
use rt::{Place as _, Ptr, Text as _};

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn make_death_test_matcher(ret: Ptr<MatcherString>, regex: Ptr<i8>) {
    rt::scoped(contains_regex_str(regex)).0.to_matcher_string(ret);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn make_death_test_matcher_string(ret: Ptr<MatcherString>, regex: Ptr<string>) {
    rt::scoped(contains_regex_string(regex)).0.to_matcher_string(ret);
}

/// If a Matcher<const ::std::string&> is passed to EXPECT_DEATH (etc.), it's
/// used directly.
#[inline]
pub unsafe fn make_death_test_matcher_string_matcher(ret: Ptr<MatcherString>, matcher: Ptr<MatcherString>) {
    *ret.m() = MatcherString::new_move(matcher);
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
pub struct DeathTest {
    pub vptr: Ptr<rt::Table>,
}

/// A helper class that aborts a death test when it's deleted.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnSentinel {
    pub test: Ptr<DeathTest>,
}

impl ReturnSentinel {
    #[inline]
    pub unsafe fn new(test: Ptr<DeathTest>) -> Self { Self { test } }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.test.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_ENCOUNTERED_RETURN_STATEMENT);
    }
}

impl rt::Destroy for ReturnSentinel {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReturnSentinel) { ReturnSentinel::destroy(&*this) }
}

/// An enumeration of possible roles that may be taken when a death
/// test is encountered.  EXECUTE means that the death test logic should
/// be executed immediately.  OVERSEE means that the program should prepare
/// the appropriate environment for a child process to execute the death
/// test, then wait for it to complete.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestRole {
    OVERSEE_TEST,
    EXECUTE_TEST,
}

/// An enumeration of the three reasons that a test might be aborted.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DeathTestAbortReason {
    TEST_ENCOUNTERED_RETURN_STATEMENT,
    TEST_THREW_EXCEPTION,
    TEST_DID_NOT_DIE,
}

impl DeathTest {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DeathTestVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

impl TestRole {
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::EXECUTE_TEST as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl DeathTestAbortReason {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::TEST_DID_NOT_DIE as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl DeathTest {
    /// Assumes one of the above roles.
    #[inline(always)]
    pub unsafe fn assume_role(&self) -> TestRole {
        TestRole::from_raw(((*self.p().cast::<Ptr<DeathTestVtable>>()).assume_role)(self.p().raw()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeathTestVtable {
    pub destroy: unsafe fn(*mut DeathTest),
    pub delete: unsafe fn(*mut DeathTest),
    pub assume_role: unsafe fn(*mut DeathTest) -> u32,
    pub wait: unsafe fn(*mut DeathTest) -> i32,
    pub passed: unsafe fn(*mut DeathTest, bool) -> bool,
    pub abort: unsafe fn(*mut DeathTest, u32),
}

pub static DEATH_TEST_VTABLE: rt::Const<(rt::VTable<DeathTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeathTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        assume_role: |p0| rt::pure_virtual(),
        wait: |p0| rt::pure_virtual(),
        passed: |p0, p1| rt::pure_virtual(),
        abort: |p0, p1| rt::pure_virtual(),
    },
},));

/// Factory interface for death tests.  May be mocked out for testing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeathTestFactory {
    pub vptr: Ptr<rt::Table>,
}

impl DeathTestFactory {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(DEATH_TEST_FACTORY_VTABLE)) } }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DeathTestFactoryVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeathTestFactoryVtable {
    pub destroy: unsafe fn(*mut DeathTestFactory),
    pub delete: unsafe fn(*mut DeathTestFactory),
    pub create:
        unsafe fn(*mut DeathTestFactory, *const i8, *mut MatcherString, *const i8, i32, *mut Ptr<DeathTest>) -> bool,
}

pub static DEATH_TEST_FACTORY_VTABLE: rt::Const<(rt::VTable<DeathTestFactoryVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeathTestFactoryVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
    },
},));

/// A concrete DeathTestFactory implementation for normal use.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultDeathTestFactory {
    pub base: DeathTestFactory,
}

rt::derives!(DefaultDeathTestFactory, base: DeathTestFactory);

impl DefaultDeathTestFactory {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: DeathTestFactory::new() };
        this.vptr = Ptr::new(rt::table!(DEFAULT_DEATH_TEST_FACTORY_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeathTestFactory::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultDeathTestFactoryVtable {
    pub destroy: unsafe fn(*mut DefaultDeathTestFactory),
    pub delete: unsafe fn(*mut DefaultDeathTestFactory),
    pub create: unsafe fn(
        *mut DefaultDeathTestFactory,
        *const i8,
        *mut MatcherString,
        *const i8,
        i32,
        *mut Ptr<DeathTest>,
    ) -> bool,
}

pub static DEFAULT_DEATH_TEST_FACTORY_VTABLE: rt::Const<(rt::VTable<DefaultDeathTestFactoryVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DefaultDeathTestFactoryVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            create: |p0, p1, p2, p3, p4, p5| unsafe {
                (*p0).create(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, Ptr::new(p5))
            },
        },
    },));

/// A class representing the parsed contents of the
/// --gtest_internal_run_death_test flag, as it existed when
/// RUN_ALL_TESTS was called.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalRunDeathTestFlag {
    pub file: string,
    pub line: i32,
    pub index: i32,
    pub write_fd: i32,
}

impl InternalRunDeathTestFlag {
    #[inline]
    pub unsafe fn new(a_file: Ptr<string>, a_line: i32, an_index: i32, a_write_fd: i32) -> Self {
        Self { file: string::new_copy(a_file), line: a_line, index: an_index, write_fd: a_write_fd }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if self.write_fd >= 0 {
            close(self.write_fd);
        }
        self.file.destroy();
    }

    #[inline]
    pub unsafe fn file(&self) -> Ptr<string> { self.file.p() }

    #[inline]
    pub unsafe fn line(&self) -> i32 { self.line }

    #[inline]
    pub unsafe fn index(&self) -> i32 { self.index }

    #[inline]
    pub unsafe fn write_fd(&self) -> i32 { self.write_fd }
}
