// Copyright 2009 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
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
// From test/unittests/utils/version-unittest.cc

use crate::imports::strcmp;
use crate::lib::array::array;
use crate::lib::memory::{
    UniquePtrVersionTestVersionHashTest, UniquePtrVersionTestVersionStringTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::check_eq;
use crate::src::base::vector::Vector;
use crate::src::utils::version::{
    VERSION_BUILD, VERSION_CANDIDATE, VERSION_EMBEDDER, VERSION_MAJOR, VERSION_MINOR, VERSION_PATCH, VERSION_SONAME,
    Version,
};
use crate::test_::unittests::copies::src::base::hashing::hash_combine;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_u32;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, get_type_id_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

/// In test-version.cc.
pub unsafe fn set_version(
    major: i32,
    minor: i32,
    build: i32,
    patch: i32,
    embedder: *const i8,
    candidate: bool,
    soname: *const i8,
) {
    *VERSION_MAJOR.p() = major;
    *VERSION_MINOR.p() = minor;
    *VERSION_BUILD.p() = build;
    *VERSION_PATCH.p() = patch;
    *VERSION_EMBEDDER.p() = embedder;
    *VERSION_CANDIDATE.p() = candidate;
    *VERSION_SONAME.p() = soname;
}

pub unsafe fn check_version(
    major: i32,
    minor: i32,
    build: i32,
    patch: i32,
    embedder: *const i8,
    candidate: bool,
    expected_version_string: *const i8,
    expected_generic_soname: *const i8,
) {
    // Test version without specific SONAME.
    set_version(major, minor, build, patch, embedder, candidate, rt::EMPTY.as_ptr());
    Version::get_string(Vector::<i8>::from_array::<128>(VERSION_STR.p()));
    check_eq!(
        0,
        strcmp(expected_version_string, array::<i8, 128>::data(VERSION_STR.p())),
        c"0 == strcmp(expected_version_string, version_str.data())"
    );
    Version::get_soname(Vector::<i8>::from_array::<128>(SONAME_STR.p()));
    check_eq!(
        0,
        strcmp(expected_generic_soname, array::<i8, 128>::data(SONAME_STR.p())),
        c"0 == strcmp(expected_generic_soname, soname_str.data())"
    );
    // Test version with specific SONAME.
    let soname: *const i8 = c"libv8.so.1".as_ptr();
    set_version(major, minor, build, patch, embedder, candidate, soname);
    Version::get_string(Vector::<i8>::from_array::<128>(VERSION_STR.p()));
    check_eq!(
        0,
        strcmp(expected_version_string, array::<i8, 128>::data(VERSION_STR.p())),
        c"0 == strcmp(expected_version_string, version_str.data())"
    );
    Version::get_soname(Vector::<i8>::from_array::<128>(SONAME_STR.p()));
    check_eq!(0, strcmp(soname, array::<i8, 128>::data(SONAME_STR.p())), c"0 == strcmp(soname, soname_str.data())");
}

pub static VERSION_STR: rt::Global<array<i8, 128>> = rt::Global::zeroed();

pub static SONAME_STR: rt::Global<array<i8, 128>> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VersionTestVersionStringTest {
    pub base: Test,
}

impl VersionTestVersionStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        check_version(0, 0, 0, 0, rt::EMPTY.as_ptr(), false, c"0.0.0".as_ptr(), c"libv8-0.0.0.so".as_ptr());
        check_version(
            0,
            0,
            0,
            0,
            rt::EMPTY.as_ptr(),
            true,
            c"0.0.0 (candidate)".as_ptr(),
            c"libv8-0.0.0-candidate.so".as_ptr(),
        );
        check_version(1, 0, 0, 0, rt::EMPTY.as_ptr(), false, c"1.0.0".as_ptr(), c"libv8-1.0.0.so".as_ptr());
        check_version(
            1,
            0,
            0,
            0,
            rt::EMPTY.as_ptr(),
            true,
            c"1.0.0 (candidate)".as_ptr(),
            c"libv8-1.0.0-candidate.so".as_ptr(),
        );
        check_version(1, 0, 0, 1, rt::EMPTY.as_ptr(), false, c"1.0.0.1".as_ptr(), c"libv8-1.0.0.1.so".as_ptr());
        check_version(
            1,
            0,
            0,
            1,
            rt::EMPTY.as_ptr(),
            true,
            c"1.0.0.1 (candidate)".as_ptr(),
            c"libv8-1.0.0.1-candidate.so".as_ptr(),
        );
        check_version(2, 5, 10, 7, rt::EMPTY.as_ptr(), false, c"2.5.10.7".as_ptr(), c"libv8-2.5.10.7.so".as_ptr());
        check_version(
            2,
            5,
            10,
            7,
            rt::EMPTY.as_ptr(),
            true,
            c"2.5.10.7 (candidate)".as_ptr(),
            c"libv8-2.5.10.7-candidate.so".as_ptr(),
        );
        check_version(
            6,
            0,
            287,
            0,
            c"-emb.1".as_ptr(),
            false,
            c"6.0.287-emb.1".as_ptr(),
            c"libv8-6.0.287-emb.1.so".as_ptr(),
        );
        check_version(
            6,
            0,
            287,
            0,
            c"-emb.1".as_ptr(),
            true,
            c"6.0.287-emb.1 (candidate)".as_ptr(),
            c"libv8-6.0.287-emb.1-candidate.so".as_ptr(),
        );
        check_version(
            6,
            0,
            287,
            53,
            c"-emb.1".as_ptr(),
            false,
            c"6.0.287.53-emb.1".as_ptr(),
            c"libv8-6.0.287.53-emb.1.so".as_ptr(),
        );
        check_version(
            6,
            0,
            287,
            53,
            c"-emb.1".as_ptr(),
            true,
            c"6.0.287.53-emb.1 (candidate)".as_ptr(),
            c"libv8-6.0.287.53-emb.1-candidate.so".as_ptr(),
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrVersionTestVersionStringTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"VersionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"VersionString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/version-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    75,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/version-unittest.cc".as_ptr(),
                75,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/version-unittest.cc".as_ptr(),
                75,
            ),
            UniquePtrVersionTestVersionStringTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<VersionTestVersionStringTest>>(
                    TestFactoryImplVtable::<VersionTestVersionStringTest>::new_version_test_version_string_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VersionTestVersionStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const VERSION_TEST_VERSION_STRING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VersionTestVersionStringTestVtable {
    pub destroy: unsafe fn(*mut VersionTestVersionStringTest),
    pub delete: unsafe fn(*mut VersionTestVersionStringTest),
    pub set_up: unsafe fn(*mut VersionTestVersionStringTest),
    pub tear_down: unsafe fn(*mut VersionTestVersionStringTest),
    pub test_body: unsafe fn(*mut VersionTestVersionStringTest),
    pub setup: unsafe fn(*mut VersionTestVersionStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VERSION_TEST_VERSION_STRING_TEST_VTABLE: rt::Const<(rt::VTable<VersionTestVersionStringTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VersionTestVersionStringTestVtable {
            destroy: VersionTestVersionStringTest::destroy,
            delete: |p0| unsafe {
                VersionTestVersionStringTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: VersionTestVersionStringTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VersionTestVersionHashTest {
    pub base: Test,
}

impl VersionTestVersionHashTest {
    pub unsafe fn test_body(this: *mut Self) {
        set_version(1, 2, 3, 4, rt::EMPTY.as_ptr(), false, rt::EMPTY.as_ptr());
        let default_hash = hash_combine(1, &2, &3, &4) as u32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"default_hash".as_ptr(),
                c"Version::Hash()".as_ptr(),
                &raw const default_hash,
                &Version::hash(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/version-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        set_version(1, 2, 3, 4, c"-emb.1".as_ptr(), false, rt::EMPTY.as_ptr());
        let embedder_hash = Version::hash();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_u32(
                &raw mut gtest_ar,
                c"default_hash".as_ptr(),
                c"embedder_hash".as_ptr(),
                &raw const default_hash,
                &raw const embedder_hash,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/version-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut equivalent_embedder: [i8; 7] = const { rt::chars(b"-emb.1") };
        set_version(1, 2, 3, 4, &raw mut equivalent_embedder as *const i8, false, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"embedder_hash".as_ptr(),
                c"Version::Hash()".as_ptr(),
                &raw const embedder_hash,
                &Version::hash(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/version-unittest.cc".as_ptr(),
                        109,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        set_version(1, 2, 3, 4, c"-emb.2".as_ptr(), false, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_u32(
                &raw mut gtest_ar,
                c"embedder_hash".as_ptr(),
                c"Version::Hash()".as_ptr(),
                &raw const embedder_hash,
                &Version::hash(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/version-unittest.cc".as_ptr(),
                        112,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static VERSION_TEST_VERSION_HASH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_version_test_version_hash_test_test_info() {
    *VERSION_TEST_VERSION_HASH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrVersionTestVersionHashTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"VersionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"VersionHash".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/version-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    98,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/version-unittest.cc".as_ptr(),
                98,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/version-unittest.cc".as_ptr(),
                98,
            ),
            UniquePtrVersionTestVersionHashTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<VersionTestVersionHashTest>>(
                    TestFactoryImplVtable::<VersionTestVersionHashTest>::new_version_test_version_hash_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VersionTestVersionHashTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const VERSION_TEST_VERSION_HASH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VersionTestVersionHashTestVtable {
    pub destroy: unsafe fn(*mut VersionTestVersionHashTest),
    pub delete: unsafe fn(*mut VersionTestVersionHashTest),
    pub set_up: unsafe fn(*mut VersionTestVersionHashTest),
    pub tear_down: unsafe fn(*mut VersionTestVersionHashTest),
    pub test_body: unsafe fn(*mut VersionTestVersionHashTest),
    pub setup: unsafe fn(*mut VersionTestVersionHashTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VERSION_TEST_VERSION_HASH_TEST_VTABLE: rt::Const<(rt::VTable<VersionTestVersionHashTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VersionTestVersionHashTestVtable {
            destroy: VersionTestVersionHashTest::destroy,
            delete: |p0| unsafe {
                VersionTestVersionHashTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: VersionTestVersionHashTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
