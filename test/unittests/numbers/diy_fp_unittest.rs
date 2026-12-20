// Copyright 2006-2008 the V8 project authors. All rights reserved.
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
// From test/unittests/numbers/diy-fp-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_5b21_75b21, make_unique_T_712, unique_ptr_df73};
use crate::lib::string::basic_string;
use crate::src::base::logging::{CmpEQImpl_i32_usize, CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::numbers::diy_fp::DiyFp;
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_Test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiyFpTest_Subtract_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiyFpTest_Subtract_Test_vtable {
    pub destroy: unsafe fn(*mut DiyFpTest_Subtract_Test),
    pub delete: unsafe fn(*mut DiyFpTest_Subtract_Test),
    pub SetUp: unsafe fn(*mut DiyFpTest_Subtract_Test),
    pub TearDown: unsafe fn(*mut DiyFpTest_Subtract_Test),
    pub TestBody: unsafe fn(*mut DiyFpTest_Subtract_Test),
    pub Setup: unsafe fn(*mut DiyFpTest_Subtract_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DiyFpTest_Subtract_Test_VTABLE: rt::Const<(rt::VTable<DiyFpTest_Subtract_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DiyFpTest_Subtract_Test_vtable {
            destroy: DiyFpTest_Subtract_Test::dtor,
            delete: |p0| unsafe {
                DiyFpTest_Subtract_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DiyFpTest_Subtract_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DiyFpTest_Subtract_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DiyFpTest_Subtract_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut diy_fp1 = DiyFp::new_usize(3, 0);
        let diy_fp2 = DiyFp::new_usize(1, 0);
        let diff = DiyFp::Minus(diy_fp1, diy_fp2);
        let _cmp = CmpEQImpl_i32_usize(2, diff.f());
        rt::check!(_cmp, V8_Fatal, c"2 == diff.f()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, diff.e());
        rt::check!(_cmp, V8_Fatal, c"0 == diff.e()");
        DiyFp::Subtract(&raw mut diy_fp1, diy_fp2);
        let _cmp = CmpEQImpl_i32_usize(2, diy_fp1.f());
        rt::check!(_cmp, V8_Fatal, c"2 == diy_fp1.f()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, diy_fp1.e());
        rt::check!(_cmp, V8_Fatal, c"0 == diy_fp1.e()");
    }
}

pub static DiyFpTest_Subtract_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DiyFpTest_Subtract_Test_test_info_() {
    *DiyFpTest_Subtract_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_df73);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DiyFpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Subtract".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/numbers/diy-fp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    42,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/numbers/diy-fp-unittest.cc".as_ptr(),
                42,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/numbers/diy-fp-unittest.cc".as_ptr(),
                42,
            ),
            unique_ptr_df73::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DiyFpTest_Subtract_Test>>(TestFactoryImpl::<
                    DiyFpTest_Subtract_Test,
                >::internal_new_2524b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DiyFpTest_Subtract_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiyFpTest_Multiply_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiyFpTest_Multiply_Test_vtable {
    pub destroy: unsafe fn(*mut DiyFpTest_Multiply_Test),
    pub delete: unsafe fn(*mut DiyFpTest_Multiply_Test),
    pub SetUp: unsafe fn(*mut DiyFpTest_Multiply_Test),
    pub TearDown: unsafe fn(*mut DiyFpTest_Multiply_Test),
    pub TestBody: unsafe fn(*mut DiyFpTest_Multiply_Test),
    pub Setup: unsafe fn(*mut DiyFpTest_Multiply_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DiyFpTest_Multiply_Test_VTABLE: rt::Const<(rt::VTable<DiyFpTest_Multiply_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DiyFpTest_Multiply_Test_vtable {
            destroy: DiyFpTest_Multiply_Test::dtor,
            delete: |p0| unsafe {
                DiyFpTest_Multiply_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DiyFpTest_Multiply_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DiyFpTest_Multiply_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DiyFpTest_Multiply_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut diy_fp1 = DiyFp::new_usize(3, 0);
        let mut diy_fp2 = DiyFp::new_usize(2, 0);
        let mut product = DiyFp::Times(diy_fp1, diy_fp2);
        let _cmp = CmpEQImpl_i32_usize(0, product.f());
        rt::check!(_cmp, V8_Fatal, c"0 == product.f()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(64, product.e());
        rt::check!(_cmp, V8_Fatal, c"64 == product.e()");
        DiyFp::Multiply(&raw mut diy_fp1, diy_fp2);
        let _cmp = CmpEQImpl_i32_usize(0, diy_fp1.f());
        rt::check!(_cmp, V8_Fatal, c"0 == diy_fp1.f()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(64, diy_fp1.e());
        rt::check!(_cmp, V8_Fatal, c"64 == diy_fp1.e()");
        diy_fp1 = DiyFp::new_usize(0x8000_0000_0000_0000, 11);
        diy_fp2 = DiyFp::new_usize(2, 13);
        product = DiyFp::Times(diy_fp1, diy_fp2);
        let _cmp = CmpEQImpl_i32_usize(1, product.f());
        rt::check!(_cmp, V8_Fatal, c"1 == product.f()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(11 + 13 + 64, product.e());
        rt::check!(_cmp, V8_Fatal, c"11 + 13 + 64 == product.e()");
        // Test rounding.
        diy_fp1 = DiyFp::new_usize(0x8000_0000_0000_0001, 11);
        diy_fp2 = DiyFp::new_usize(1, 13);
        product = DiyFp::Times(diy_fp1, diy_fp2);
        let _cmp = CmpEQImpl_i32_usize(1, product.f());
        rt::check!(_cmp, V8_Fatal, c"1 == product.f()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(11 + 13 + 64, product.e());
        rt::check!(_cmp, V8_Fatal, c"11 + 13 + 64 == product.e()");
        diy_fp1 = DiyFp::new_usize(0x7FFF_FFFF_FFFF_FFFF, 11);
        diy_fp2 = DiyFp::new_usize(1, 13);
        product = DiyFp::Times(diy_fp1, diy_fp2);
        let _cmp = CmpEQImpl_i32_usize(0, product.f());
        rt::check!(_cmp, V8_Fatal, c"0 == product.f()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(11 + 13 + 64, product.e());
        rt::check!(_cmp, V8_Fatal, c"11 + 13 + 64 == product.e()");
        // Halfway cases are allowed to round either way. So don't check for it.

        // Big numbers.
        diy_fp1 = DiyFp::new_usize(0xFFFF_FFFF_FFFF_FFFF, 11);
        diy_fp2 = DiyFp::new_usize(0xFFFF_FFFF_FFFF_FFFF, 13);
        // 128bit result: 0xFFFFFFFFFFFFFFFE0000000000000001
        product = DiyFp::Times(diy_fp1, diy_fp2);
        let _cmp = CmpEQImpl_usize_usize(0xFFFF_FFFF_FFFF_FFFE, product.f());
        rt::check!(_cmp, V8_Fatal, c"0xFFFF'FFFF'FFFF'FFFE == product.f()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(11 + 13 + 64, product.e());
        rt::check!(_cmp, V8_Fatal, c"11 + 13 + 64 == product.e()");
    }
}

pub static DiyFpTest_Multiply_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DiyFpTest_Multiply_Test_test_info_() {
    *DiyFpTest_Multiply_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5b21_75b21);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DiyFpTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Multiply".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/numbers/diy-fp-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    54,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/numbers/diy-fp-unittest.cc".as_ptr(),
                54,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/numbers/diy-fp-unittest.cc".as_ptr(),
                54,
            ),
            __Cr_unique_ptr_5b21_75b21::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DiyFpTest_Multiply_Test>>(TestFactoryImpl::<
                    DiyFpTest_Multiply_Test,
                >::internal_new_42f90(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DiyFpTest_Multiply_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
