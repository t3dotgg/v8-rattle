// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/template-utils-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_a2aa, unique_ptr_e51a};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::string::basic_string;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::test_::unittests::copies::src::base::template_utils::make_array_3_Lambda;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetTestTypeId, MakeAndRegisterTestInfo};

//
// Test make_array.
//

pub unsafe fn CheckArrayEquals_i32_3(arr1: *const __Cr_array_b7f31<i32, 3>, arr2: *const __Cr_array_b7f31<i32, 3>) {
    for i in 0..3usize {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            *__Cr_array_b7f31::<i32, 3>::op_index_const(arr1, i),
            *__Cr_array_b7f31::<i32, 3>::op_index_const(arr2, i),
        );
        rt::check!(_cmp, V8_Fatal, c"arr1[i] == arr2[i]");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateUtilsTest_MakeArraySimple_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateUtilsTest_MakeArraySimple_Test_vtable {
    pub destroy: unsafe fn(*mut TemplateUtilsTest_MakeArraySimple_Test),
    pub delete: unsafe fn(*mut TemplateUtilsTest_MakeArraySimple_Test),
    pub SetUp: unsafe fn(*mut TemplateUtilsTest_MakeArraySimple_Test),
    pub TearDown: unsafe fn(*mut TemplateUtilsTest_MakeArraySimple_Test),
    pub TestBody: unsafe fn(*mut TemplateUtilsTest_MakeArraySimple_Test),
    pub Setup: unsafe fn(*mut TemplateUtilsTest_MakeArraySimple_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TemplateUtilsTest_MakeArraySimple_Test_VTABLE: rt::Const<(
    rt::VTable<TemplateUtilsTest_MakeArraySimple_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TemplateUtilsTest_MakeArraySimple_Test_vtable {
        destroy: TemplateUtilsTest_MakeArraySimple_Test::dtor,
        delete: |p0| unsafe {
            TemplateUtilsTest_MakeArraySimple_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TemplateUtilsTest_MakeArraySimple_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TemplateUtilsTest_MakeArraySimple_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TemplateUtilsTest_MakeArraySimple_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let computed_array = make_array_3_Lambda(TemplateUtilsTest_MakeArraySimple_Test_TestBody_Lambda { _empty: 0 });
        let expected = __Cr_array_b7f31::<i32, 3> { __elems_: [1, 4, 7] };
        CheckArrayEquals_i32_3(&raw const computed_array, &raw const expected);
    }
}

pub static TemplateUtilsTest_MakeArraySimple_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TemplateUtilsTest_MakeArraySimple_Test_test_info_() {
    *TemplateUtilsTest_MakeArraySimple_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_a2aa);
            <basic_string<i8>>::ctor_0(t_1.p(), c"TemplateUtilsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"MakeArraySimple".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/base/template-utils-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        27,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/base/template-utils-unittest.cc".as_ptr(),
                    27,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/base/template-utils-unittest.cc".as_ptr(),
                    27,
                ),
                unique_ptr_a2aa::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<TemplateUtilsTest_MakeArraySimple_Test>>(
                        TestFactoryImpl::<TemplateUtilsTest_MakeArraySimple_Test>::internal_new_c6514(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TemplateUtilsTest_MakeArraySimple_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateUtilsTest_MakeArraySimple_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl TemplateUtilsTest_MakeArraySimple_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, i: i32) -> i32 { 1i32.wrapping_add(i.wrapping_mul(3)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateUtilsTest_MakeArrayConstexpr_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateUtilsTest_MakeArrayConstexpr_Test_vtable {
    pub destroy: unsafe fn(*mut TemplateUtilsTest_MakeArrayConstexpr_Test),
    pub delete: unsafe fn(*mut TemplateUtilsTest_MakeArrayConstexpr_Test),
    pub SetUp: unsafe fn(*mut TemplateUtilsTest_MakeArrayConstexpr_Test),
    pub TearDown: unsafe fn(*mut TemplateUtilsTest_MakeArrayConstexpr_Test),
    pub TestBody: unsafe fn(*mut TemplateUtilsTest_MakeArrayConstexpr_Test),
    pub Setup: unsafe fn(*mut TemplateUtilsTest_MakeArrayConstexpr_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TemplateUtilsTest_MakeArrayConstexpr_Test_VTABLE: rt::Const<(
    rt::VTable<TemplateUtilsTest_MakeArrayConstexpr_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TemplateUtilsTest_MakeArrayConstexpr_Test_vtable {
        destroy: TemplateUtilsTest_MakeArrayConstexpr_Test::dtor,
        delete: |p0| unsafe {
            TemplateUtilsTest_MakeArrayConstexpr_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TemplateUtilsTest_MakeArrayConstexpr_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TemplateUtilsTest_MakeArrayConstexpr_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TemplateUtilsTest_MakeArrayConstexpr_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        CheckArrayEquals_i32_3(
            TemplateUtilsTest_MakeArrayConstexpr_Test_TestBody_computed_array.p(),
            TemplateUtilsTest_MakeArrayConstexpr_Test_TestBody_expected.p(),
        );
    }
}

pub static TemplateUtilsTest_MakeArrayConstexpr_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TemplateUtilsTest_MakeArrayConstexpr_Test_test_info_() {
    *TemplateUtilsTest_MakeArrayConstexpr_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_e51a);
            <basic_string<i8>>::ctor_0(t_1.p(), c"TemplateUtilsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"MakeArrayConstexpr".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/base/template-utils-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        37,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/base/template-utils-unittest.cc".as_ptr(),
                    37,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/base/template-utils-unittest.cc".as_ptr(),
                    37,
                ),
                unique_ptr_e51a::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<TemplateUtilsTest_MakeArrayConstexpr_Test>>(
                        TestFactoryImpl::<TemplateUtilsTest_MakeArrayConstexpr_Test>::internal_new_cc199(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TemplateUtilsTest_MakeArrayConstexpr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub static TemplateUtilsTest_MakeArrayConstexpr_Test_TestBody_computed_array: rt::Const<__Cr_array_b7f31<i32, 3>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 3> { __elems_: [0, 2, 4] });

pub static TemplateUtilsTest_MakeArrayConstexpr_Test_TestBody_expected: rt::Const<__Cr_array_b7f31<i32, 3>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 3> { __elems_: [0, 2, 4] });
