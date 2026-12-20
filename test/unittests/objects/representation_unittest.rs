// Copyright 2013 the V8 project authors. All rights reserved.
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
// From test/unittests/objects/representation-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_935f};
use crate::lib::string::basic_string;
use crate::src::base::logging::V8_Fatal;
use crate::src::objects::property_details::Representation;
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_Test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn TestPairPositive(more_general: Representation, less_general: Representation) {
    rt::check!(
        more_general.is_more_general_than(&raw const less_general),
        V8_Fatal,
        c"more_general.is_more_general_than(less_general)"
    );
}

pub unsafe fn TestPairNegative(more_general: Representation, less_general: Representation) {
    rt::check!(
        !more_general.is_more_general_than(&raw const less_general),
        V8_Fatal,
        c"!more_general.is_more_general_than(less_general)"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationTest_RepresentationMoreGeneralThan_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationTest_RepresentationMoreGeneralThan_Test_vtable {
    pub destroy: unsafe fn(*mut RepresentationTest_RepresentationMoreGeneralThan_Test),
    pub delete: unsafe fn(*mut RepresentationTest_RepresentationMoreGeneralThan_Test),
    pub SetUp: unsafe fn(*mut RepresentationTest_RepresentationMoreGeneralThan_Test),
    pub TearDown: unsafe fn(*mut RepresentationTest_RepresentationMoreGeneralThan_Test),
    pub TestBody: unsafe fn(*mut RepresentationTest_RepresentationMoreGeneralThan_Test),
    pub Setup: unsafe fn(
        *mut RepresentationTest_RepresentationMoreGeneralThan_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RepresentationTest_RepresentationMoreGeneralThan_Test_VTABLE: rt::Const<(
    rt::VTable<RepresentationTest_RepresentationMoreGeneralThan_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RepresentationTest_RepresentationMoreGeneralThan_Test_vtable {
        destroy: RepresentationTest_RepresentationMoreGeneralThan_Test::dtor,
        delete: |p0| unsafe {
            RepresentationTest_RepresentationMoreGeneralThan_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RepresentationTest_RepresentationMoreGeneralThan_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RepresentationTest_RepresentationMoreGeneralThan_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const RepresentationTest_RepresentationMoreGeneralThan_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        TestPairNegative(Representation::None_(), Representation::None_());
        TestPairPositive(Representation::Smi(), Representation::None_());
        TestPairPositive(Representation::HeapObject(), Representation::None_());
        TestPairPositive(Representation::Double(), Representation::None_());
        TestPairPositive(Representation::Tagged(), Representation::None_());
        TestPairNegative(Representation::None_(), Representation::Smi());
        TestPairNegative(Representation::Smi(), Representation::Smi());
        TestPairNegative(Representation::HeapObject(), Representation::Smi());
        TestPairPositive(Representation::Double(), Representation::Smi());
        TestPairPositive(Representation::Tagged(), Representation::Smi());
    }
}

pub static RepresentationTest_RepresentationMoreGeneralThan_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RepresentationTest_RepresentationMoreGeneralThan_Test_test_info_() {
    *RepresentationTest_RepresentationMoreGeneralThan_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_935f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RepresentationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RepresentationMoreGeneralThan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/representation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    45,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/representation-unittest.cc".as_ptr(),
                45,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/representation-unittest.cc".as_ptr(),
                45,
            ),
            unique_ptr_935f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RepresentationTest_RepresentationMoreGeneralThan_Test>>(
                    TestFactoryImpl::<RepresentationTest_RepresentationMoreGeneralThan_Test>::internal_new_d71f9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RepresentationTest_RepresentationMoreGeneralThan_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
