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

use std::ptr;
use crate::imports::strcmp;
use crate::lib::array::array;
use crate::lib::memory::{
    UniquePtrVersionTestVersionHashTest, UniquePtrVersionTestVersionStringTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::logging::check_eq;
use crate::src::base::vector::Vector;
use crate::src::utils::version::{
    VERSION_BUILD, VERSION_CANDIDATE, VERSION_EMBEDDER, VERSION_MAJOR, VERSION_MINOR, VERSION_PATCH, VERSION_SONAME,
    Version,
};
use crate::test_::unittests::copies::src::base::hashing::hash_combine;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_u32;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq_3,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl, get_type_id_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

/// In test-version.cc.
pub unsafe fn set_version(
    major: i32,
    minor: i32,
    build: i32,
    patch: i32,
    embedder: Ptr<i8>,
    candidate: bool,
    soname: Ptr<i8>,
) {
    *VERSION_MAJOR.p().m() = major;
    *VERSION_MINOR.p().m() = minor;
    *VERSION_BUILD.p().m() = build;
    *VERSION_PATCH.p().m() = patch;
    *VERSION_EMBEDDER.p().m() = embedder;
    *VERSION_CANDIDATE.p().m() = candidate;
    *VERSION_SONAME.p().m() = soname;
}

pub unsafe fn check_version(
    major: i32,
    minor: i32,
    build: i32,
    patch: i32,
    embedder: Ptr<i8>,
    candidate: bool,
    expected_version_string: Ptr<i8>,
    expected_generic_soname: Ptr<i8>,
) {
    // Test version without specific SONAME.
    set_version(major, minor, build, patch, embedder, candidate, Ptr::new(rt::EMPTY.as_ptr()));
    Version::get_string(Vector::from_array::<128>(VERSION_STR.p()));
    check_eq!(
        0,
        strcmp(expected_version_string.raw(), VERSION_STR.p().data_mut().raw()),
        c"0 == strcmp(expected_version_string, version_str.data())"
    );
    Version::get_soname(Vector::from_array::<128>(SONAME_STR.p()));
    check_eq!(
        0,
        strcmp(expected_generic_soname.raw(), SONAME_STR.p().data_mut().raw()),
        c"0 == strcmp(expected_generic_soname, soname_str.data())"
    );
    // Test version with specific SONAME.
    let soname = c"libv8.so.1".p();
    set_version(major, minor, build, patch, embedder, candidate, soname);
    Version::get_string(Vector::from_array::<128>(VERSION_STR.p()));
    check_eq!(
        0,
        strcmp(expected_version_string.raw(), VERSION_STR.p().data_mut().raw()),
        c"0 == strcmp(expected_version_string, version_str.data())"
    );
    Version::get_soname(Vector::from_array::<128>(SONAME_STR.p()));
    check_eq!(0, strcmp(soname.raw(), SONAME_STR.p().data_mut().raw()), c"0 == strcmp(soname, soname_str.data())");
}

pub static VERSION_STR: rt::Global<array<i8, 128>> = rt::Global::zeroed();

pub static SONAME_STR: rt::Global<array<i8, 128>> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VersionTestVersionStringTest {
    pub base: Test,
}

rt::derives!(VersionTestVersionStringTest, base: Test);

impl VersionTestVersionStringTest {
    pub unsafe fn test_body(&self) {
        check_version(0, 0, 0, 0, Ptr::new(rt::EMPTY.as_ptr()), false, c"0.0.0".p(), c"libv8-0.0.0.so".p());
        check_version(
            0,
            0,
            0,
            0,
            Ptr::new(rt::EMPTY.as_ptr()),
            true,
            c"0.0.0 (candidate)".p(),
            c"libv8-0.0.0-candidate.so".p(),
        );
        check_version(1, 0, 0, 0, Ptr::new(rt::EMPTY.as_ptr()), false, c"1.0.0".p(), c"libv8-1.0.0.so".p());
        check_version(
            1,
            0,
            0,
            0,
            Ptr::new(rt::EMPTY.as_ptr()),
            true,
            c"1.0.0 (candidate)".p(),
            c"libv8-1.0.0-candidate.so".p(),
        );
        check_version(1, 0, 0, 1, Ptr::new(rt::EMPTY.as_ptr()), false, c"1.0.0.1".p(), c"libv8-1.0.0.1.so".p());
        check_version(
            1,
            0,
            0,
            1,
            Ptr::new(rt::EMPTY.as_ptr()),
            true,
            c"1.0.0.1 (candidate)".p(),
            c"libv8-1.0.0.1-candidate.so".p(),
        );
        check_version(2, 5, 10, 7, Ptr::new(rt::EMPTY.as_ptr()), false, c"2.5.10.7".p(), c"libv8-2.5.10.7.so".p());
        check_version(
            2,
            5,
            10,
            7,
            Ptr::new(rt::EMPTY.as_ptr()),
            true,
            c"2.5.10.7 (candidate)".p(),
            c"libv8-2.5.10.7-candidate.so".p(),
        );
        check_version(6, 0, 287, 0, c"-emb.1".p(), false, c"6.0.287-emb.1".p(), c"libv8-6.0.287-emb.1.so".p());
        check_version(
            6,
            0,
            287,
            0,
            c"-emb.1".p(),
            true,
            c"6.0.287-emb.1 (candidate)".p(),
            c"libv8-6.0.287-emb.1-candidate.so".p(),
        );
        check_version(6, 0, 287, 53, c"-emb.1".p(), false, c"6.0.287.53-emb.1".p(), c"libv8-6.0.287.53-emb.1.so".p());
        check_version(
            6,
            0,
            287,
            53,
            c"-emb.1".p(),
            true,
            c"6.0.287.53-emb.1 (candidate)".p(),
            c"libv8-6.0.287.53-emb.1-candidate.so".p(),
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"VersionTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"VersionString".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/version-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    75,
                ))
                .0,
            ),
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/version-unittest.cc".p(),
                75,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/version-unittest.cc".p(),
                75,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrVersionTestVersionStringTest>(
                    TestFactoryImpl::<VersionTestVersionStringTest>::new_version_test_version_string_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl VersionTestVersionStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(VERSION_TEST_VERSION_STRING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: VersionTestVersionStringTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VersionTestVersionHashTest {
    pub base: Test,
}

rt::derives!(VersionTestVersionHashTest, base: Test);

impl VersionTestVersionHashTest {
    pub unsafe fn test_body(&self) {
        set_version(1, 2, 3, 4, Ptr::new(rt::EMPTY.as_ptr()), false, Ptr::new(rt::EMPTY.as_ptr()));
        let default_hash = hash_combine(1, Ptr::to(&mut 2), Ptr::to(&mut 3), Ptr::to(&mut 4)) as u32;
        expect_eq_3!(
            default_hash.p(),
            Ptr::to(&mut Version::hash()),
            c"default_hash",
            c"Version::Hash()",
            c"../../test/unittests/utils/version-unittest.cc",
            101
        );
        set_version(1, 2, 3, 4, c"-emb.1".p(), false, Ptr::new(rt::EMPTY.as_ptr()));
        let embedder_hash = Version::hash();
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_u32(c"default_hash".p(), c"embedder_hash".p(), default_hash.p(), embedder_hash.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/version-unittest.cc".p(),
                        105,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut equivalent_embedder: [i8; 7] = const { rt::chars(b"-emb.1") };
        set_version(1, 2, 3, 4, equivalent_embedder.p().cast(), false, Ptr::new(rt::EMPTY.as_ptr()));
        expect_eq_3!(
            embedder_hash.p(),
            Ptr::to(&mut Version::hash()),
            c"embedder_hash",
            c"Version::Hash()",
            c"../../test/unittests/utils/version-unittest.cc",
            109
        );
        set_version(1, 2, 3, 4, c"-emb.2".p(), false, Ptr::new(rt::EMPTY.as_ptr()));
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_u32(c"embedder_hash".p(), c"Version::Hash()".p(), embedder_hash.p(), Ptr::to(&mut Version::hash())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/utils/version-unittest.cc".p(),
                    112,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static VERSION_TEST_VERSION_HASH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_version_test_version_hash_test_test_info() {
    *VERSION_TEST_VERSION_HASH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"VersionTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"VersionHash".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/version-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    98,
                ))
                .0,
            ),
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/version-unittest.cc".p(),
                98,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/version-unittest.cc".p(),
                98,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrVersionTestVersionHashTest>(
                    TestFactoryImpl::<VersionTestVersionHashTest>::new_version_test_version_hash_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl VersionTestVersionHashTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(VERSION_TEST_VERSION_HASH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: VersionTestVersionHashTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));
