// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/smi-lexicographic-compare-unittest.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::HandleScope;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Smi;
use crate::test_::unittests::copies::lib::__algorithm::lexicographical_compare::lexicographical_compare_5cce;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{make_unique_1032, unique_ptr_e82c};
use crate::test_::unittests::copies::lib::__tree::{
    __tree_const_iterator_Tagged_Smi_9902, op_ne___tree_const_iterator_Tagged_Smi_9902_ref,
};
use crate::test_::unittests::copies::lib::set::set_Tagged_Smi;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    internal_GetTypeId_TestWithIsolate_417_06a64, internal_SuiteApiResolver_TestWithIsolate_ac8b2,
};
use crate::test_::unittests::test_utils::{internal_TestWithIsolate, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;
use crate::third_party::libc__::src::src::string::to_string_i32;

pub unsafe fn AddSigned(smis: *mut set_Tagged_Smi, x: isize) {
    if !Smi::IsValid_isize(x) {
        return;
    }
    set_Tagged_Smi::insert(smis, &mut Smi::FromInt(x as i32));
    set_Tagged_Smi::insert(smis, &mut Smi::FromInt(x.wrapping_neg() as i32));
}

// Uses std::lexicographical_compare twice to convert the result to -1, 0 or 1.
pub unsafe fn ExpectedCompareResult(a: Tagged_Smi, b: Tagged_Smi) -> i32 {
    let mut str_a = rt::room!(string);
    to_string_i32(&raw mut str_a, a.value());
    let _str_a = rt::guard(&raw mut str_a);
    let mut str_b = rt::room!(string);
    to_string_i32(&raw mut str_b, b.value());
    let _str_b = rt::guard(&raw mut str_b);
    let expected_a_lt_b = lexicographical_compare_5cce(
        string::begin(&raw mut str_a),
        string::end(&raw mut str_a),
        string::begin(&raw mut str_b),
        string::end(&raw mut str_b),
    );
    let expected_b_lt_a = lexicographical_compare_5cce(
        string::begin(&raw mut str_b),
        string::end(&raw mut str_b),
        string::begin(&raw mut str_a),
        string::end(&raw mut str_a),
    );
    if !expected_a_lt_b && !expected_b_lt_a {
        0
    } else if expected_a_lt_b {
        -1
    } else {
        rt::check!(expected_b_lt_a, V8_Fatal, c"expected_b_lt_a");
        1
    }
}

pub unsafe fn TestLexicographicCompare(isolate: *mut Isolate, a: Tagged_Smi, b: Tagged_Smi) -> bool {
    let actual: i32 = Tagged_Smi::new_usize(Smi::LexicographicCompare(isolate, a, b)).value();
    let expected = ExpectedCompareResult(a, b);
    actual == expected
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmiLexicographicCompareTest_TestSmiLexicographicCompare_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmiLexicographicCompareTest_TestSmiLexicographicCompare_Test_vtable {
    pub destroy: unsafe fn(*mut SmiLexicographicCompareTest_TestSmiLexicographicCompare_Test),
    pub delete: unsafe fn(*mut SmiLexicographicCompareTest_TestSmiLexicographicCompare_Test),
    pub SetUp: unsafe fn(*mut SmiLexicographicCompareTest_TestSmiLexicographicCompare_Test),
    pub TearDown: unsafe fn(*mut SmiLexicographicCompareTest_TestSmiLexicographicCompare_Test),
    pub TestBody: unsafe fn(*mut SmiLexicographicCompareTest_TestSmiLexicographicCompare_Test),
    pub Setup: unsafe fn(
        *mut SmiLexicographicCompareTest_TestSmiLexicographicCompare_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SmiLexicographicCompareTest_TestSmiLexicographicCompare_Test_VTABLE: rt::Const<(
    rt::VTable<SmiLexicographicCompareTest_TestSmiLexicographicCompare_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SmiLexicographicCompareTest_TestSmiLexicographicCompare_Test_vtable {
        destroy: SmiLexicographicCompareTest_TestSmiLexicographicCompare_Test::dtor,
        delete: |p0| unsafe {
            SmiLexicographicCompareTest_TestSmiLexicographicCompare_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SmiLexicographicCompareTest_TestSmiLexicographicCompare_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SmiLexicographicCompareTest_TestSmiLexicographicCompare_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SmiLexicographicCompareTest_TestSmiLexicographicCompare_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut smis = rt::room!(set_Tagged_Smi);
        set_Tagged_Smi::ctor(&raw mut smis);
        let _smis = rt::guard(&raw mut smis);
        let mut xb: isize = 1;
        while xb <= Smi::kMaxValue as isize {
            let mut xf: isize = 0;
            while xf <= 9 {
                let mut xo: isize = -1;
                while xo <= 1 {
                    AddSigned(&raw mut smis, xb.wrapping_mul(xf).wrapping_add(xo));
                    xo = xo.wrapping_add(1);
                }
                xf = xf.wrapping_add(1);
            }
            xb = xb.wrapping_mul(10);
        }
        let mut yb: isize = 1;
        while yb <= Smi::kMaxValue as isize {
            let mut yo: isize = -2;
            while yo <= 2 {
                AddSigned(&raw mut smis, yb.wrapping_add(yo));
                yo = yo.wrapping_add(1);
            }
            yb = yb.wrapping_mul(2);
        }
        let mut begin_1 = set_Tagged_Smi::begin(&raw mut smis);
        let end_1 = set_Tagged_Smi::end(&raw mut smis);
        while op_ne___tree_const_iterator_Tagged_Smi_9902_ref(begin_1, end_1) {
            let a = *__tree_const_iterator_Tagged_Smi_9902::op_deref(&raw const begin_1);
            let mut begin_2 = set_Tagged_Smi::begin(&raw mut smis);
            let end_2 = set_Tagged_Smi::end(&raw mut smis);
            while op_ne___tree_const_iterator_Tagged_Smi_9902_ref(begin_2, end_2) {
                let b = *__tree_const_iterator_Tagged_Smi_9902::op_deref(&raw const begin_2);
                rt::check!(
                    TestLexicographicCompare(isolate, a, b),
                    V8_Fatal,
                    c"TestLexicographicCompare(isolate, a, b)"
                );
                __tree_const_iterator_Tagged_Smi_9902::op_inc(&raw mut begin_2);
            }
            __tree_const_iterator_Tagged_Smi_9902::op_inc(&raw mut begin_1);
        }
    }
}

pub static SmiLexicographicCompareTest_TestSmiLexicographicCompare_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SmiLexicographicCompareTest_TestSmiLexicographicCompare_Test_test_info_() {
    *SmiLexicographicCompareTest_TestSmiLexicographicCompare_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e82c);
        string::ctor_0(t_1.p(), c"SmiLexicographicCompareTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestSmiLexicographicCompare".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/smi-lexicographic-compare-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    55,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/smi-lexicographic-compare-unittest.cc".as_ptr(),
                55,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/smi-lexicographic-compare-unittest.cc".as_ptr(),
                55,
            ),
            unique_ptr_e82c::release({
                *t_4.p() = make_unique_1032();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmiLexicographicCompareTest_TestSmiLexicographicCompare_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}
