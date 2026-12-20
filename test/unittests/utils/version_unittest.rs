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
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_1aa0_f1aa0, make_unique_T_712, unique_ptr_ca29};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::string::basic_string;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::vector::base_Vector_02473;
use crate::src::utils::version::{
    Version, Version_build_, Version_candidate_, Version_embedder_, Version_major_, Version_minor_, Version_patch_,
    Version_soname_,
};
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_Test;
use crate::test_::unittests::copies::src::base::hashing::hash_combine_i32_i32_i32_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::internal_CmpHelperNE_u32_u32_i8_ptr_i8_ptr_u32_ref_u32_ref_1477_54916;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

/// In test-version.cc.
pub unsafe fn SetVersion(
    major: i32,
    minor: i32,
    build: i32,
    patch: i32,
    embedder: *const i8,
    candidate: bool,
    soname: *const i8,
) {
    *Version_major_.p() = major;
    *Version_minor_.p() = minor;
    *Version_build_.p() = build;
    *Version_patch_.p() = patch;
    *Version_embedder_.p() = embedder;
    *Version_candidate_.p() = candidate;
    *Version_soname_.p() = soname;
}

pub unsafe fn CheckVersion(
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
    SetVersion(major, minor, build, patch, embedder, candidate, rt::EMPTY.as_ptr());
    Version::GetString(base_Vector_02473::<i8>::new_T_64::<128>(CheckVersion_version_str.p()));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        strcmp(expected_version_string, __Cr_array_b7f31::<i8, 128>::data(CheckVersion_version_str.p())),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(expected_version_string, version_str.data())");
    Version::GetSONAME(base_Vector_02473::<i8>::new_T_64::<128>(CheckVersion_soname_str.p()));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        strcmp(expected_generic_soname, __Cr_array_b7f31::<i8, 128>::data(CheckVersion_soname_str.p())),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(expected_generic_soname, soname_str.data())");
    // Test version with specific SONAME.
    let soname: *const i8 = c"libv8.so.1".as_ptr();
    SetVersion(major, minor, build, patch, embedder, candidate, soname);
    Version::GetString(base_Vector_02473::<i8>::new_T_64::<128>(CheckVersion_version_str.p()));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        strcmp(expected_version_string, __Cr_array_b7f31::<i8, 128>::data(CheckVersion_version_str.p())),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(expected_version_string, version_str.data())");
    Version::GetSONAME(base_Vector_02473::<i8>::new_T_64::<128>(CheckVersion_soname_str.p()));
    let _cmp =
        base_CmpEQImpl_T_T_424_52daf(0, strcmp(soname, __Cr_array_b7f31::<i8, 128>::data(CheckVersion_soname_str.p())));
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(soname, soname_str.data())");
}

pub static CheckVersion_version_str: rt::Global<__Cr_array_b7f31<i8, 128>> = rt::Global::zeroed();

pub static CheckVersion_soname_str: rt::Global<__Cr_array_b7f31<i8, 128>> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VersionTest_VersionString_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VersionTest_VersionString_Test_vtable {
    pub destroy: unsafe fn(*mut VersionTest_VersionString_Test),
    pub delete: unsafe fn(*mut VersionTest_VersionString_Test),
    pub SetUp: unsafe fn(*mut VersionTest_VersionString_Test),
    pub TearDown: unsafe fn(*mut VersionTest_VersionString_Test),
    pub TestBody: unsafe fn(*mut VersionTest_VersionString_Test),
    pub Setup: unsafe fn(*mut VersionTest_VersionString_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VersionTest_VersionString_Test_VTABLE: rt::Const<(rt::VTable<VersionTest_VersionString_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VersionTest_VersionString_Test_vtable {
            destroy: VersionTest_VersionString_Test::dtor,
            delete: |p0| unsafe {
                VersionTest_VersionString_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: VersionTest_VersionString_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl VersionTest_VersionString_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        CheckVersion(0, 0, 0, 0, rt::EMPTY.as_ptr(), false, c"0.0.0".as_ptr(), c"libv8-0.0.0.so".as_ptr());
        CheckVersion(
            0,
            0,
            0,
            0,
            rt::EMPTY.as_ptr(),
            true,
            c"0.0.0 (candidate)".as_ptr(),
            c"libv8-0.0.0-candidate.so".as_ptr(),
        );
        CheckVersion(1, 0, 0, 0, rt::EMPTY.as_ptr(), false, c"1.0.0".as_ptr(), c"libv8-1.0.0.so".as_ptr());
        CheckVersion(
            1,
            0,
            0,
            0,
            rt::EMPTY.as_ptr(),
            true,
            c"1.0.0 (candidate)".as_ptr(),
            c"libv8-1.0.0-candidate.so".as_ptr(),
        );
        CheckVersion(1, 0, 0, 1, rt::EMPTY.as_ptr(), false, c"1.0.0.1".as_ptr(), c"libv8-1.0.0.1.so".as_ptr());
        CheckVersion(
            1,
            0,
            0,
            1,
            rt::EMPTY.as_ptr(),
            true,
            c"1.0.0.1 (candidate)".as_ptr(),
            c"libv8-1.0.0.1-candidate.so".as_ptr(),
        );
        CheckVersion(2, 5, 10, 7, rt::EMPTY.as_ptr(), false, c"2.5.10.7".as_ptr(), c"libv8-2.5.10.7.so".as_ptr());
        CheckVersion(
            2,
            5,
            10,
            7,
            rt::EMPTY.as_ptr(),
            true,
            c"2.5.10.7 (candidate)".as_ptr(),
            c"libv8-2.5.10.7-candidate.so".as_ptr(),
        );
        CheckVersion(
            6,
            0,
            287,
            0,
            c"-emb.1".as_ptr(),
            false,
            c"6.0.287-emb.1".as_ptr(),
            c"libv8-6.0.287-emb.1.so".as_ptr(),
        );
        CheckVersion(
            6,
            0,
            287,
            0,
            c"-emb.1".as_ptr(),
            true,
            c"6.0.287-emb.1 (candidate)".as_ptr(),
            c"libv8-6.0.287-emb.1-candidate.so".as_ptr(),
        );
        CheckVersion(
            6,
            0,
            287,
            53,
            c"-emb.1".as_ptr(),
            false,
            c"6.0.287.53-emb.1".as_ptr(),
            c"libv8-6.0.287.53-emb.1.so".as_ptr(),
        );
        CheckVersion(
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const VersionTest_VersionString_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VersionTest_VersionString_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VersionTest_VersionString_Test_test_info_() {
    *VersionTest_VersionString_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ca29);
        <basic_string<i8>>::ctor_0(t_1.p(), c"VersionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VersionString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/version-unittest.cc".as_ptr(),
                75,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/version-unittest.cc".as_ptr(),
                75,
            ),
            unique_ptr_ca29::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<VersionTest_VersionString_Test>>(TestFactoryImpl::<
                    VersionTest_VersionString_Test,
                >::internal_new_cb258(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VersionTest_VersionString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VersionTest_VersionHash_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VersionTest_VersionHash_Test_vtable {
    pub destroy: unsafe fn(*mut VersionTest_VersionHash_Test),
    pub delete: unsafe fn(*mut VersionTest_VersionHash_Test),
    pub SetUp: unsafe fn(*mut VersionTest_VersionHash_Test),
    pub TearDown: unsafe fn(*mut VersionTest_VersionHash_Test),
    pub TestBody: unsafe fn(*mut VersionTest_VersionHash_Test),
    pub Setup: unsafe fn(*mut VersionTest_VersionHash_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VersionTest_VersionHash_Test_VTABLE: rt::Const<(rt::VTable<VersionTest_VersionHash_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VersionTest_VersionHash_Test_vtable {
            destroy: VersionTest_VersionHash_Test::dtor,
            delete: |p0| unsafe {
                VersionTest_VersionHash_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: VersionTest_VersionHash_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl VersionTest_VersionHash_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        SetVersion(1, 2, 3, 4, rt::EMPTY.as_ptr(), false, rt::EMPTY.as_ptr());
        let default_hash = hash_combine_i32_i32_i32_i32(1, &2, &3, &4) as u32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"default_hash".as_ptr(),
                c"Version::Hash()".as_ptr(),
                &raw const default_hash,
                &Version::Hash(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/version-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        SetVersion(1, 2, 3, 4, c"-emb.1".as_ptr(), false, rt::EMPTY.as_ptr());
        let embedder_hash = Version::Hash();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_u32_u32_i8_ptr_i8_ptr_u32_ref_u32_ref_1477_54916(
                &raw mut gtest_ar,
                c"default_hash".as_ptr(),
                c"embedder_hash".as_ptr(),
                &raw const default_hash,
                &raw const embedder_hash,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/version-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let mut equivalent_embedder: [i8; 7] = const { rt::chars(b"-emb.1") };
        SetVersion(1, 2, 3, 4, &raw mut equivalent_embedder as *const i8, false, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"embedder_hash".as_ptr(),
                c"Version::Hash()".as_ptr(),
                &raw const embedder_hash,
                &Version::Hash(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/version-unittest.cc".as_ptr(),
                        109,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        SetVersion(1, 2, 3, 4, c"-emb.2".as_ptr(), false, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_u32_u32_i8_ptr_i8_ptr_u32_ref_u32_ref_1477_54916(
                &raw mut gtest_ar,
                c"embedder_hash".as_ptr(),
                c"Version::Hash()".as_ptr(),
                &raw const embedder_hash,
                &Version::Hash(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/version-unittest.cc".as_ptr(),
                        112,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const VersionTest_VersionHash_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VersionTest_VersionHash_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VersionTest_VersionHash_Test_test_info_() {
    *VersionTest_VersionHash_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1aa0_f1aa0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"VersionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VersionHash".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/version-unittest.cc".as_ptr(),
                98,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/version-unittest.cc".as_ptr(),
                98,
            ),
            __Cr_unique_ptr_1aa0_f1aa0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<VersionTest_VersionHash_Test>>(TestFactoryImpl::<
                    VersionTest_VersionHash_Test,
                >::internal_new_1ea98(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VersionTest_VersionHash_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
