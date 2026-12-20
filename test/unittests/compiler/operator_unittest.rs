// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/operator-unittest.cc

use crate::imports::strcmp;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__ostream::basic_ostream::ostream;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::compiler::operator::{
    OpParameter_f32, OpParameter_f64, OpParameter_i32, Operator, Operator1_f32, Operator1_f64, Operator1_i32, op_shl,
};
use crate::src::copies::base::flags::Flags_Property_u8;
use crate::src::utils::allocation::StrDup;
use crate::test_::shared::copies::src::base::logging::{CmpEQImpl_f32_f32, CmpEQImpl_f64_f64};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_3f73_712_83f73, __Cr_unique_ptr_9968_e9968, __Cr_unique_ptr_ffb4_6ffb4, make_unique_0db5,
    make_unique_4c9c, make_unique_5277, make_unique_6b41, make_unique_70de, make_unique_83b3, make_unique_846e,
    make_unique_a092, make_unique_b074, make_unique_b347, make_unique_bac7, make_unique_eb06, make_unique_f923,
    unique_ptr_0b51, unique_ptr_0eb9, unique_ptr_1353, unique_ptr_2f3c, unique_ptr_3815, unique_ptr_4e54,
    unique_ptr_798d, unique_ptr_7db8, unique_ptr_977e, unique_ptr_99ba, unique_ptr_a7ee, unique_ptr_dd35,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, GetTypeId_Test, SuiteApiResolver_Test, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTest_TestOperator_Mnemonic_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTest_TestOperator_Mnemonic_Test_vtable {
    pub destroy: unsafe fn(*mut OperatorTest_TestOperator_Mnemonic_Test),
    pub delete: unsafe fn(*mut OperatorTest_TestOperator_Mnemonic_Test),
    pub SetUp: unsafe fn(*mut OperatorTest_TestOperator_Mnemonic_Test),
    pub TearDown: unsafe fn(*mut OperatorTest_TestOperator_Mnemonic_Test),
    pub TestBody: unsafe fn(*mut OperatorTest_TestOperator_Mnemonic_Test),
    pub Setup: unsafe fn(*mut OperatorTest_TestOperator_Mnemonic_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OperatorTest_TestOperator_Mnemonic_Test_VTABLE: rt::Const<(
    rt::VTable<OperatorTest_TestOperator_Mnemonic_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OperatorTest_TestOperator_Mnemonic_Test_vtable {
        destroy: OperatorTest_TestOperator_Mnemonic_Test::dtor,
        delete: |p0| unsafe {
            OperatorTest_TestOperator_Mnemonic_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OperatorTest_TestOperator_Mnemonic_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OperatorTest_TestOperator_Mnemonic_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const OperatorTest_TestOperator_Mnemonic_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut op1 = rt::room!(Operator);
        Operator::ctor(
            &raw mut op1,
            10,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"ThisOne".as_ptr(),
            0,
            0,
            0,
            0,
            0,
            0,
        );
        let _cmp = CmpEQImpl_i32_i32(0, strcmp(Operator::mnemonic(&raw const op1), c"ThisOne".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(op1.mnemonic(), \"ThisOne\")");
        let mut op2 = rt::room!(Operator);
        Operator::ctor(
            &raw mut op2,
            11,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"ThatOne".as_ptr(),
            0,
            0,
            0,
            0,
            0,
            0,
        );
        let _cmp = CmpEQImpl_i32_i32(0, strcmp(Operator::mnemonic(&raw const op2), c"ThatOne".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(op2.mnemonic(), \"ThatOne\")");
        let mut op3 = rt::room!(Operator1_i32);
        Operator1_i32::ctor(
            &raw mut op3,
            12,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"Mnemonic1".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            12333,
        );
        let _cmp = CmpEQImpl_i32_i32(0, strcmp(Operator::mnemonic(&raw const op3.base), c"Mnemonic1".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(op3.mnemonic(), \"Mnemonic1\")");
        let mut op4 = rt::room!(Operator1_f64);
        Operator1_f64::ctor(
            &raw mut op4,
            13,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"TheOther".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            99.9,
        );
        let _cmp = CmpEQImpl_i32_i32(0, strcmp(Operator::mnemonic(&raw const op4.base), c"TheOther".as_ptr()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(op4.mnemonic(), \"TheOther\")");
    }
}

pub static OperatorTest_TestOperator_Mnemonic_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OperatorTest_TestOperator_Mnemonic_Test_test_info_() {
    *OperatorTest_TestOperator_Mnemonic_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4e54);
        string::ctor_0(t_1.p(), c"OperatorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestOperator_Mnemonic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    24,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                24,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                24,
            ),
            unique_ptr_4e54::release({
                *t_4.p() = make_unique_eb06();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OperatorTest_TestOperator_Mnemonic_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTest_TestOperator_Hash_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTest_TestOperator_Hash_Test_vtable {
    pub destroy: unsafe fn(*mut OperatorTest_TestOperator_Hash_Test),
    pub delete: unsafe fn(*mut OperatorTest_TestOperator_Hash_Test),
    pub SetUp: unsafe fn(*mut OperatorTest_TestOperator_Hash_Test),
    pub TearDown: unsafe fn(*mut OperatorTest_TestOperator_Hash_Test),
    pub TestBody: unsafe fn(*mut OperatorTest_TestOperator_Hash_Test),
    pub Setup: unsafe fn(*mut OperatorTest_TestOperator_Hash_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OperatorTest_TestOperator_Hash_Test_VTABLE: rt::Const<(
    rt::VTable<OperatorTest_TestOperator_Hash_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OperatorTest_TestOperator_Hash_Test_vtable {
        destroy: OperatorTest_TestOperator_Hash_Test::dtor,
        delete: |p0| unsafe {
            OperatorTest_TestOperator_Hash_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OperatorTest_TestOperator_Hash_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OperatorTest_TestOperator_Hash_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const OperatorTest_TestOperator_Hash_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut op1 = rt::room!(Operator);
        Operator::ctor(
            &raw mut op1,
            17,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"Another".as_ptr(),
            0,
            0,
            0,
            0,
            0,
            0,
        );
        let _cmp = CmpEQImpl_i32_i32(17, Operator::HashCode(&raw const op1) as i32);
        rt::check!(_cmp, V8_Fatal, c"17 == static_cast<int>(op1.HashCode())");
        let mut op2 = rt::room!(Operator);
        Operator::ctor(
            &raw mut op2,
            18,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"Falsch".as_ptr(),
            0,
            0,
            0,
            0,
            0,
            0,
        );
        let _cmp = CmpEQImpl_i32_i32(18, Operator::HashCode(&raw const op2) as i32);
        rt::check!(_cmp, V8_Fatal, c"18 == static_cast<int>(op2.HashCode())");
    }
}

pub static OperatorTest_TestOperator_Hash_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OperatorTest_TestOperator_Hash_Test_test_info_() {
    *OperatorTest_TestOperator_Hash_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_977e);
        string::ctor_0(t_1.p(), c"OperatorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestOperator_Hash".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    38,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                38,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                38,
            ),
            unique_ptr_977e::release({
                *t_4.p() = make_unique_83b3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OperatorTest_TestOperator_Hash_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTest_TestOperator_Equals_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTest_TestOperator_Equals_Test_vtable {
    pub destroy: unsafe fn(*mut OperatorTest_TestOperator_Equals_Test),
    pub delete: unsafe fn(*mut OperatorTest_TestOperator_Equals_Test),
    pub SetUp: unsafe fn(*mut OperatorTest_TestOperator_Equals_Test),
    pub TearDown: unsafe fn(*mut OperatorTest_TestOperator_Equals_Test),
    pub TestBody: unsafe fn(*mut OperatorTest_TestOperator_Equals_Test),
    pub Setup: unsafe fn(*mut OperatorTest_TestOperator_Equals_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OperatorTest_TestOperator_Equals_Test_VTABLE: rt::Const<(
    rt::VTable<OperatorTest_TestOperator_Equals_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OperatorTest_TestOperator_Equals_Test_vtable {
        destroy: OperatorTest_TestOperator_Equals_Test::dtor,
        delete: |p0| unsafe {
            OperatorTest_TestOperator_Equals_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OperatorTest_TestOperator_Equals_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OperatorTest_TestOperator_Equals_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const OperatorTest_TestOperator_Equals_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut op1a = rt::room!(Operator);
        Operator::ctor(
            &raw mut op1a,
            19,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"Another1".as_ptr(),
            0,
            0,
            0,
            0,
            0,
            0,
        );
        let mut op1b = rt::room!(Operator);
        Operator::ctor(
            &raw mut op1b,
            19,
            Flags_Property_u8::new_Property(Operator::kFoldable),
            c"Another2".as_ptr(),
            2,
            0,
            0,
            2,
            0,
            0,
        );
        rt::check!(Operator::Equals(&raw const op1a, &raw const op1a), V8_Fatal, c"op1a.Equals(&op1a)");
        rt::check!(Operator::Equals(&raw const op1a, &raw const op1b), V8_Fatal, c"op1a.Equals(&op1b)");
        rt::check!(Operator::Equals(&raw const op1b, &raw const op1a), V8_Fatal, c"op1b.Equals(&op1a)");
        rt::check!(Operator::Equals(&raw const op1b, &raw const op1b), V8_Fatal, c"op1b.Equals(&op1b)");
        let mut op2a = rt::room!(Operator);
        Operator::ctor(
            &raw mut op2a,
            20,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"Falsch1".as_ptr(),
            0,
            0,
            0,
            0,
            0,
            0,
        );
        let mut op2b = rt::room!(Operator);
        Operator::ctor(
            &raw mut op2b,
            20,
            Flags_Property_u8::new_Property(Operator::kFoldable),
            c"Falsch2".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            0,
        );
        rt::check!(Operator::Equals(&raw const op2a, &raw const op2a), V8_Fatal, c"op2a.Equals(&op2a)");
        rt::check!(Operator::Equals(&raw const op2a, &raw const op2b), V8_Fatal, c"op2a.Equals(&op2b)");
        rt::check!(Operator::Equals(&raw const op2b, &raw const op2a), V8_Fatal, c"op2b.Equals(&op2a)");
        rt::check!(Operator::Equals(&raw const op2b, &raw const op2b), V8_Fatal, c"op2b.Equals(&op2b)");
        rt::check!(!Operator::Equals(&raw const op1a, &raw const op2a), V8_Fatal, c"!op1a.Equals(&op2a)");
        rt::check!(!Operator::Equals(&raw const op1a, &raw const op2b), V8_Fatal, c"!op1a.Equals(&op2b)");
        rt::check!(!Operator::Equals(&raw const op1b, &raw const op2a), V8_Fatal, c"!op1b.Equals(&op2a)");
        rt::check!(!Operator::Equals(&raw const op1b, &raw const op2b), V8_Fatal, c"!op1b.Equals(&op2b)");
        rt::check!(!Operator::Equals(&raw const op2a, &raw const op1a), V8_Fatal, c"!op2a.Equals(&op1a)");
        rt::check!(!Operator::Equals(&raw const op2a, &raw const op1b), V8_Fatal, c"!op2a.Equals(&op1b)");
        rt::check!(!Operator::Equals(&raw const op2b, &raw const op1a), V8_Fatal, c"!op2b.Equals(&op1a)");
        rt::check!(!Operator::Equals(&raw const op2b, &raw const op1b), V8_Fatal, c"!op2b.Equals(&op1b)");
    }
}

pub static OperatorTest_TestOperator_Equals_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OperatorTest_TestOperator_Equals_Test_test_info_() {
    *OperatorTest_TestOperator_Equals_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1353);
        string::ctor_0(t_1.p(), c"OperatorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestOperator_Equals".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    46,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                46,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                46,
            ),
            unique_ptr_1353::release({
                *t_4.p() = make_unique_0db5();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OperatorTest_TestOperator_Equals_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub unsafe fn OperatorToString(op: *mut Operator) -> unique_ptr_i8_array {
    rt::large!(os, ostringstream);
    ostringstream::ctor(os);
    let _os = rt::guard(os);
    op_shl(os as *mut ostream, op);
    {
        rt::temp!(t_1, string);
        ostringstream::str__const(t_1.p(), os);
        unique_ptr_i8_array::new_i8_ptr_496f(StrDup(string::c_str(t_1.live())))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTest_TestOperator_Print_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTest_TestOperator_Print_Test_vtable {
    pub destroy: unsafe fn(*mut OperatorTest_TestOperator_Print_Test),
    pub delete: unsafe fn(*mut OperatorTest_TestOperator_Print_Test),
    pub SetUp: unsafe fn(*mut OperatorTest_TestOperator_Print_Test),
    pub TearDown: unsafe fn(*mut OperatorTest_TestOperator_Print_Test),
    pub TestBody: unsafe fn(*mut OperatorTest_TestOperator_Print_Test),
    pub Setup: unsafe fn(*mut OperatorTest_TestOperator_Print_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OperatorTest_TestOperator_Print_Test_VTABLE: rt::Const<(
    rt::VTable<OperatorTest_TestOperator_Print_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OperatorTest_TestOperator_Print_Test_vtable {
        destroy: OperatorTest_TestOperator_Print_Test::dtor,
        delete: |p0| unsafe {
            OperatorTest_TestOperator_Print_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OperatorTest_TestOperator_Print_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OperatorTest_TestOperator_Print_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const OperatorTest_TestOperator_Print_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut op1a = rt::room!(Operator);
        Operator::ctor(
            &raw mut op1a,
            19,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"Another1".as_ptr(),
            0,
            0,
            0,
            0,
            0,
            0,
        );
        let mut op1b = rt::room!(Operator);
        Operator::ctor(
            &raw mut op1b,
            19,
            Flags_Property_u8::new_Property(Operator::kFoldable),
            c"Another2".as_ptr(),
            2,
            0,
            0,
            2,
            0,
            0,
        );
        let _cmp =
            CmpEQImpl_i32_i32(0, strcmp(c"Another1".as_ptr(), rt::scoped(OperatorToString(&raw mut op1a)).0.get()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"Another1\", OperatorToString(&op1a).get())");
        let _cmp =
            CmpEQImpl_i32_i32(0, strcmp(c"Another2".as_ptr(), rt::scoped(OperatorToString(&raw mut op1b)).0.get()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"Another2\", OperatorToString(&op1b).get())");
        let mut op2a = rt::room!(Operator);
        Operator::ctor(
            &raw mut op2a,
            20,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"Flog1".as_ptr(),
            0,
            0,
            0,
            0,
            0,
            0,
        );
        let mut op2b = rt::room!(Operator);
        Operator::ctor(
            &raw mut op2b,
            20,
            Flags_Property_u8::new_Property(Operator::kFoldable),
            c"Flog2".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            0,
        );
        let _cmp = CmpEQImpl_i32_i32(0, strcmp(c"Flog1".as_ptr(), rt::scoped(OperatorToString(&raw mut op2a)).0.get()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"Flog1\", OperatorToString(&op2a).get())");
        let _cmp = CmpEQImpl_i32_i32(0, strcmp(c"Flog2".as_ptr(), rt::scoped(OperatorToString(&raw mut op2b)).0.get()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"Flog2\", OperatorToString(&op2b).get())");
    }
}

pub static OperatorTest_TestOperator_Print_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OperatorTest_TestOperator_Print_Test_test_info_() {
    *OperatorTest_TestOperator_Print_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_99ba);
        string::ctor_0(t_1.p(), c"OperatorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestOperator_Print".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    80,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                80,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                80,
            ),
            unique_ptr_99ba::release({
                *t_4.p() = make_unique_5277();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OperatorTest_TestOperator_Print_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTest_TestOperator1int_Hash_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTest_TestOperator1int_Hash_Test_vtable {
    pub destroy: unsafe fn(*mut OperatorTest_TestOperator1int_Hash_Test),
    pub delete: unsafe fn(*mut OperatorTest_TestOperator1int_Hash_Test),
    pub SetUp: unsafe fn(*mut OperatorTest_TestOperator1int_Hash_Test),
    pub TearDown: unsafe fn(*mut OperatorTest_TestOperator1int_Hash_Test),
    pub TestBody: unsafe fn(*mut OperatorTest_TestOperator1int_Hash_Test),
    pub Setup: unsafe fn(*mut OperatorTest_TestOperator1int_Hash_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OperatorTest_TestOperator1int_Hash_Test_VTABLE: rt::Const<(
    rt::VTable<OperatorTest_TestOperator1int_Hash_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OperatorTest_TestOperator1int_Hash_Test_vtable {
        destroy: OperatorTest_TestOperator1int_Hash_Test::dtor,
        delete: |p0| unsafe {
            OperatorTest_TestOperator1int_Hash_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OperatorTest_TestOperator1int_Hash_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OperatorTest_TestOperator1int_Hash_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const OperatorTest_TestOperator1int_Hash_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut op1a = rt::room!(Operator1_i32);
        Operator1_i32::ctor(
            &raw mut op1a,
            23,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"Wolfie".as_ptr(),
            0,
            0,
            0,
            0,
            0,
            0,
            11,
        );
        let mut op1b = rt::room!(Operator1_i32);
        Operator1_i32::ctor(
            &raw mut op1b,
            23,
            Flags_Property_u8::new_Property(Operator::kFoldable),
            c"Doggie".as_ptr(),
            2,
            0,
            0,
            2,
            0,
            0,
            11,
        );
        rt::check!(
            Operator1_i32::HashCode(&raw const op1a) == Operator1_i32::HashCode(&raw const op1b),
            V8_Fatal,
            c"op1a.HashCode() == op1b.HashCode()"
        );
        let mut op2a = rt::room!(Operator1_i32);
        Operator1_i32::ctor(
            &raw mut op2a,
            24,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"Arfie".as_ptr(),
            0,
            0,
            0,
            0,
            0,
            0,
            3,
        );
        let mut op2b = rt::room!(Operator1_i32);
        Operator1_i32::ctor(
            &raw mut op2b,
            24,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"Arfie".as_ptr(),
            0,
            0,
            0,
            0,
            0,
            0,
            4,
        );
        rt::check!(
            Operator1_i32::HashCode(&raw const op1a) != Operator1_i32::HashCode(&raw const op2a),
            V8_Fatal,
            c"op1a.HashCode() != op2a.HashCode()"
        );
        rt::check!(
            Operator1_i32::HashCode(&raw const op2a) != Operator1_i32::HashCode(&raw const op2b),
            V8_Fatal,
            c"op2a.HashCode() != op2b.HashCode()"
        );
    }
}

pub static OperatorTest_TestOperator1int_Hash_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OperatorTest_TestOperator1int_Hash_Test_test_info_() {
    *OperatorTest_TestOperator1int_Hash_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2f3c);
        string::ctor_0(t_1.p(), c"OperatorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestOperator1int_Hash".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    94,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                94,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                94,
            ),
            unique_ptr_2f3c::release({
                *t_4.p() = make_unique_70de();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OperatorTest_TestOperator1int_Hash_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTest_TestOperator1int_Equals_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTest_TestOperator1int_Equals_Test_vtable {
    pub destroy: unsafe fn(*mut OperatorTest_TestOperator1int_Equals_Test),
    pub delete: unsafe fn(*mut OperatorTest_TestOperator1int_Equals_Test),
    pub SetUp: unsafe fn(*mut OperatorTest_TestOperator1int_Equals_Test),
    pub TearDown: unsafe fn(*mut OperatorTest_TestOperator1int_Equals_Test),
    pub TestBody: unsafe fn(*mut OperatorTest_TestOperator1int_Equals_Test),
    pub Setup: unsafe fn(*mut OperatorTest_TestOperator1int_Equals_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OperatorTest_TestOperator1int_Equals_Test_VTABLE: rt::Const<(
    rt::VTable<OperatorTest_TestOperator1int_Equals_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OperatorTest_TestOperator1int_Equals_Test_vtable {
        destroy: OperatorTest_TestOperator1int_Equals_Test::dtor,
        delete: |p0| unsafe {
            OperatorTest_TestOperator1int_Equals_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OperatorTest_TestOperator1int_Equals_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OperatorTest_TestOperator1int_Equals_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const OperatorTest_TestOperator1int_Equals_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut op1a = rt::room!(Operator1_i32);
        Operator1_i32::ctor(
            &raw mut op1a,
            23,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"Scratchy".as_ptr(),
            0,
            0,
            0,
            0,
            0,
            0,
            11,
        );
        let mut op1b = rt::room!(Operator1_i32);
        Operator1_i32::ctor(
            &raw mut op1b,
            23,
            Flags_Property_u8::new_Property(Operator::kFoldable),
            c"Scratchy".as_ptr(),
            2,
            0,
            0,
            2,
            0,
            0,
            11,
        );
        rt::check!(
            Operator1_i32::Equals(&raw const op1a, &raw mut op1a as *const Operator),
            V8_Fatal,
            c"op1a.Equals(&op1a)"
        );
        rt::check!(
            Operator1_i32::Equals(&raw const op1a, &raw mut op1b as *const Operator),
            V8_Fatal,
            c"op1a.Equals(&op1b)"
        );
        rt::check!(
            Operator1_i32::Equals(&raw const op1b, &raw mut op1a as *const Operator),
            V8_Fatal,
            c"op1b.Equals(&op1a)"
        );
        rt::check!(
            Operator1_i32::Equals(&raw const op1b, &raw mut op1b as *const Operator),
            V8_Fatal,
            c"op1b.Equals(&op1b)"
        );
        let mut op2a = rt::room!(Operator1_i32);
        Operator1_i32::ctor(
            &raw mut op2a,
            24,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"Im".as_ptr(),
            0,
            0,
            0,
            0,
            0,
            0,
            3,
        );
        let mut op2b = rt::room!(Operator1_i32);
        Operator1_i32::ctor(
            &raw mut op2b,
            24,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"Im".as_ptr(),
            0,
            0,
            0,
            0,
            0,
            0,
            4,
        );
        rt::check!(
            Operator1_i32::Equals(&raw const op2a, &raw mut op2a as *const Operator),
            V8_Fatal,
            c"op2a.Equals(&op2a)"
        );
        rt::check!(
            !Operator1_i32::Equals(&raw const op2a, &raw mut op2b as *const Operator),
            V8_Fatal,
            c"!op2a.Equals(&op2b)"
        );
        rt::check!(
            !Operator1_i32::Equals(&raw const op2b, &raw mut op2a as *const Operator),
            V8_Fatal,
            c"!op2b.Equals(&op2a)"
        );
        rt::check!(
            Operator1_i32::Equals(&raw const op2b, &raw mut op2b as *const Operator),
            V8_Fatal,
            c"op2b.Equals(&op2b)"
        );
        rt::check!(
            !Operator1_i32::Equals(&raw const op1a, &raw mut op2a as *const Operator),
            V8_Fatal,
            c"!op1a.Equals(&op2a)"
        );
        rt::check!(
            !Operator1_i32::Equals(&raw const op1a, &raw mut op2b as *const Operator),
            V8_Fatal,
            c"!op1a.Equals(&op2b)"
        );
        rt::check!(
            !Operator1_i32::Equals(&raw const op1b, &raw mut op2a as *const Operator),
            V8_Fatal,
            c"!op1b.Equals(&op2a)"
        );
        rt::check!(
            !Operator1_i32::Equals(&raw const op1b, &raw mut op2b as *const Operator),
            V8_Fatal,
            c"!op1b.Equals(&op2b)"
        );
        rt::check!(
            !Operator1_i32::Equals(&raw const op2a, &raw mut op1a as *const Operator),
            V8_Fatal,
            c"!op2a.Equals(&op1a)"
        );
        rt::check!(
            !Operator1_i32::Equals(&raw const op2a, &raw mut op1b as *const Operator),
            V8_Fatal,
            c"!op2a.Equals(&op1b)"
        );
        rt::check!(
            !Operator1_i32::Equals(&raw const op2b, &raw mut op1a as *const Operator),
            V8_Fatal,
            c"!op2b.Equals(&op1a)"
        );
        rt::check!(
            !Operator1_i32::Equals(&raw const op2b, &raw mut op1b as *const Operator),
            V8_Fatal,
            c"!op2b.Equals(&op1b)"
        );
        let mut op3 = rt::room!(Operator);
        Operator::ctor(
            &raw mut op3,
            25,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"Weepy".as_ptr(),
            0,
            0,
            0,
            0,
            0,
            0,
        );
        rt::check!(!Operator1_i32::Equals(&raw const op1a, &raw const op3), V8_Fatal, c"!op1a.Equals(&op3)");
        rt::check!(!Operator1_i32::Equals(&raw const op1b, &raw const op3), V8_Fatal, c"!op1b.Equals(&op3)");
        rt::check!(!Operator1_i32::Equals(&raw const op2a, &raw const op3), V8_Fatal, c"!op2a.Equals(&op3)");
        rt::check!(!Operator1_i32::Equals(&raw const op2b, &raw const op3), V8_Fatal, c"!op2b.Equals(&op3)");
        rt::check!(
            !Operator::Equals(&raw const op3, &raw mut op1a as *const Operator),
            V8_Fatal,
            c"!op3.Equals(&op1a)"
        );
        rt::check!(
            !Operator::Equals(&raw const op3, &raw mut op1b as *const Operator),
            V8_Fatal,
            c"!op3.Equals(&op1b)"
        );
        rt::check!(
            !Operator::Equals(&raw const op3, &raw mut op2a as *const Operator),
            V8_Fatal,
            c"!op3.Equals(&op2a)"
        );
        rt::check!(
            !Operator::Equals(&raw const op3, &raw mut op2b as *const Operator),
            V8_Fatal,
            c"!op3.Equals(&op2b)"
        );
    }
}

pub static OperatorTest_TestOperator1int_Equals_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OperatorTest_TestOperator1int_Equals_Test_test_info_() {
    *OperatorTest_TestOperator1int_Equals_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_798d);
        string::ctor_0(t_1.p(), c"OperatorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestOperator1int_Equals".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    107,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                107,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                107,
            ),
            unique_ptr_798d::release({
                *t_4.p() = make_unique_f923();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OperatorTest_TestOperator1int_Equals_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTest_TestOperator1int_Print_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTest_TestOperator1int_Print_Test_vtable {
    pub destroy: unsafe fn(*mut OperatorTest_TestOperator1int_Print_Test),
    pub delete: unsafe fn(*mut OperatorTest_TestOperator1int_Print_Test),
    pub SetUp: unsafe fn(*mut OperatorTest_TestOperator1int_Print_Test),
    pub TearDown: unsafe fn(*mut OperatorTest_TestOperator1int_Print_Test),
    pub TestBody: unsafe fn(*mut OperatorTest_TestOperator1int_Print_Test),
    pub Setup: unsafe fn(*mut OperatorTest_TestOperator1int_Print_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OperatorTest_TestOperator1int_Print_Test_VTABLE: rt::Const<(
    rt::VTable<OperatorTest_TestOperator1int_Print_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OperatorTest_TestOperator1int_Print_Test_vtable {
        destroy: OperatorTest_TestOperator1int_Print_Test::dtor,
        delete: |p0| unsafe {
            OperatorTest_TestOperator1int_Print_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OperatorTest_TestOperator1int_Print_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OperatorTest_TestOperator1int_Print_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const OperatorTest_TestOperator1int_Print_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut op1 = rt::room!(Operator1_i32);
        Operator1_i32::ctor(
            &raw mut op1,
            12,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"Op1Test".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            0,
        );
        let _cmp = CmpEQImpl_i32_i32(
            0,
            strcmp(c"Op1Test[0]".as_ptr(), rt::scoped(OperatorToString(&raw mut op1 as *mut Operator)).0.get()),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"Op1Test[0]\", OperatorToString(&op1).get())");
        let mut op2 = rt::room!(Operator1_i32);
        Operator1_i32::ctor(
            &raw mut op2,
            12,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"Op1Test".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            66666666,
        );
        let _cmp = CmpEQImpl_i32_i32(
            0,
            strcmp(c"Op1Test[66666666]".as_ptr(), rt::scoped(OperatorToString(&raw mut op2 as *mut Operator)).0.get()),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"Op1Test[66666666]\", OperatorToString(&op2).get())");
        let mut op3 = rt::room!(Operator1_i32);
        Operator1_i32::ctor(
            &raw mut op3,
            12,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"FooBar".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            2347,
        );
        let _cmp = CmpEQImpl_i32_i32(
            0,
            strcmp(c"FooBar[2347]".as_ptr(), rt::scoped(OperatorToString(&raw mut op3 as *mut Operator)).0.get()),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"FooBar[2347]\", OperatorToString(&op3).get())");
        let mut op4 = rt::room!(Operator1_i32);
        Operator1_i32::ctor(
            &raw mut op4,
            12,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"BarFoo".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            -879,
        );
        let _cmp = CmpEQImpl_i32_i32(
            0,
            strcmp(c"BarFoo[-879]".as_ptr(), rt::scoped(OperatorToString(&raw mut op4 as *mut Operator)).0.get()),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"BarFoo[-879]\", OperatorToString(&op4).get())");
    }
}

pub static OperatorTest_TestOperator1int_Print_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OperatorTest_TestOperator1int_Print_Test_test_info_() {
    *OperatorTest_TestOperator1int_Print_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dd35);
        string::ctor_0(t_1.p(), c"OperatorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestOperator1int_Print".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    147,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                147,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                147,
            ),
            unique_ptr_dd35::release({
                *t_4.p() = make_unique_b347();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OperatorTest_TestOperator1int_Print_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTest_TestOperator1double_Hash_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTest_TestOperator1double_Hash_Test_vtable {
    pub destroy: unsafe fn(*mut OperatorTest_TestOperator1double_Hash_Test),
    pub delete: unsafe fn(*mut OperatorTest_TestOperator1double_Hash_Test),
    pub SetUp: unsafe fn(*mut OperatorTest_TestOperator1double_Hash_Test),
    pub TearDown: unsafe fn(*mut OperatorTest_TestOperator1double_Hash_Test),
    pub TestBody: unsafe fn(*mut OperatorTest_TestOperator1double_Hash_Test),
    pub Setup: unsafe fn(*mut OperatorTest_TestOperator1double_Hash_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OperatorTest_TestOperator1double_Hash_Test_VTABLE: rt::Const<(
    rt::VTable<OperatorTest_TestOperator1double_Hash_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OperatorTest_TestOperator1double_Hash_Test_vtable {
        destroy: OperatorTest_TestOperator1double_Hash_Test::dtor,
        delete: |p0| unsafe {
            OperatorTest_TestOperator1double_Hash_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OperatorTest_TestOperator1double_Hash_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OperatorTest_TestOperator1double_Hash_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const OperatorTest_TestOperator1double_Hash_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut op1a = rt::room!(Operator1_f64);
        Operator1_f64::ctor(
            &raw mut op1a,
            23,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"Wolfie".as_ptr(),
            0,
            0,
            0,
            0,
            0,
            0,
            11.77,
        );
        let mut op1b = rt::room!(Operator1_f64);
        Operator1_f64::ctor(
            &raw mut op1b,
            23,
            Flags_Property_u8::new_Property(Operator::kFoldable),
            c"Doggie".as_ptr(),
            2,
            0,
            0,
            2,
            0,
            0,
            11.77,
        );
        rt::check!(
            Operator1_f64::HashCode(&raw const op1a) == Operator1_f64::HashCode(&raw const op1b),
            V8_Fatal,
            c"op1a.HashCode() == op1b.HashCode()"
        );
        let mut op2a = rt::room!(Operator1_f64);
        Operator1_f64::ctor(
            &raw mut op2a,
            24,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"Arfie".as_ptr(),
            0,
            0,
            0,
            0,
            0,
            0,
            -6.7,
        );
        let mut op2b = rt::room!(Operator1_f64);
        Operator1_f64::ctor(
            &raw mut op2b,
            24,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"Arfie".as_ptr(),
            0,
            0,
            0,
            0,
            0,
            0,
            -6.8,
        );
        rt::check!(
            Operator1_f64::HashCode(&raw const op1a) != Operator1_f64::HashCode(&raw const op2a),
            V8_Fatal,
            c"op1a.HashCode() != op2a.HashCode()"
        );
        rt::check!(
            Operator1_f64::HashCode(&raw const op2a) != Operator1_f64::HashCode(&raw const op2b),
            V8_Fatal,
            c"op2a.HashCode() != op2b.HashCode()"
        );
    }
}

pub static OperatorTest_TestOperator1double_Hash_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OperatorTest_TestOperator1double_Hash_Test_test_info_() {
    *OperatorTest_TestOperator1double_Hash_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9968_e9968);
        string::ctor_0(t_1.p(), c"OperatorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestOperator1double_Hash".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    161,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                161,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                161,
            ),
            __Cr_unique_ptr_9968_e9968::release({
                *t_4.p() = make_unique_846e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OperatorTest_TestOperator1double_Hash_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTest_TestOperator1doublePrint_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTest_TestOperator1doublePrint_Test_vtable {
    pub destroy: unsafe fn(*mut OperatorTest_TestOperator1doublePrint_Test),
    pub delete: unsafe fn(*mut OperatorTest_TestOperator1doublePrint_Test),
    pub SetUp: unsafe fn(*mut OperatorTest_TestOperator1doublePrint_Test),
    pub TearDown: unsafe fn(*mut OperatorTest_TestOperator1doublePrint_Test),
    pub TestBody: unsafe fn(*mut OperatorTest_TestOperator1doublePrint_Test),
    pub Setup: unsafe fn(*mut OperatorTest_TestOperator1doublePrint_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OperatorTest_TestOperator1doublePrint_Test_VTABLE: rt::Const<(
    rt::VTable<OperatorTest_TestOperator1doublePrint_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OperatorTest_TestOperator1doublePrint_Test_vtable {
        destroy: OperatorTest_TestOperator1doublePrint_Test::dtor,
        delete: |p0| unsafe {
            OperatorTest_TestOperator1doublePrint_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OperatorTest_TestOperator1doublePrint_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OperatorTest_TestOperator1doublePrint_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const OperatorTest_TestOperator1doublePrint_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut op1a = rt::room!(Operator1_f64);
        Operator1_f64::ctor(
            &raw mut op1a,
            23,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"Canary".as_ptr(),
            0,
            0,
            0,
            0,
            0,
            0,
            0.5,
        );
        let mut op1b = rt::room!(Operator1_f64);
        Operator1_f64::ctor(
            &raw mut op1b,
            23,
            Flags_Property_u8::new_Property(Operator::kFoldable),
            c"Finch".as_ptr(),
            2,
            0,
            0,
            2,
            0,
            0,
            -1.5,
        );
        let _cmp = CmpEQImpl_i32_i32(
            0,
            strcmp(c"Canary[0.5]".as_ptr(), rt::scoped(OperatorToString(&raw mut op1a as *mut Operator)).0.get()),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"Canary[0.5]\", OperatorToString(&op1a).get())");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            strcmp(c"Finch[-1.5]".as_ptr(), rt::scoped(OperatorToString(&raw mut op1b as *mut Operator)).0.get()),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"Finch[-1.5]\", OperatorToString(&op1b).get())");
    }
}

pub static OperatorTest_TestOperator1doublePrint_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OperatorTest_TestOperator1doublePrint_Test_test_info_() {
    *OperatorTest_TestOperator1doublePrint_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3815);
        string::ctor_0(t_1.p(), c"OperatorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestOperator1doublePrint".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    174,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                174,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                174,
            ),
            unique_ptr_3815::release({
                *t_4.p() = make_unique_6b41();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OperatorTest_TestOperator1doublePrint_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTest_TestOperator1double_Equals_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTest_TestOperator1double_Equals_Test_vtable {
    pub destroy: unsafe fn(*mut OperatorTest_TestOperator1double_Equals_Test),
    pub delete: unsafe fn(*mut OperatorTest_TestOperator1double_Equals_Test),
    pub SetUp: unsafe fn(*mut OperatorTest_TestOperator1double_Equals_Test),
    pub TearDown: unsafe fn(*mut OperatorTest_TestOperator1double_Equals_Test),
    pub TestBody: unsafe fn(*mut OperatorTest_TestOperator1double_Equals_Test),
    pub Setup: unsafe fn(*mut OperatorTest_TestOperator1double_Equals_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OperatorTest_TestOperator1double_Equals_Test_VTABLE: rt::Const<(
    rt::VTable<OperatorTest_TestOperator1double_Equals_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OperatorTest_TestOperator1double_Equals_Test_vtable {
        destroy: OperatorTest_TestOperator1double_Equals_Test::dtor,
        delete: |p0| unsafe {
            OperatorTest_TestOperator1double_Equals_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OperatorTest_TestOperator1double_Equals_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OperatorTest_TestOperator1double_Equals_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const OperatorTest_TestOperator1double_Equals_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut op1a = rt::room!(Operator1_f64);
        Operator1_f64::ctor(
            &raw mut op1a,
            23,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"Scratchy".as_ptr(),
            0,
            0,
            0,
            0,
            0,
            0,
            11.77,
        );
        let mut op1b = rt::room!(Operator1_f64);
        Operator1_f64::ctor(
            &raw mut op1b,
            23,
            Flags_Property_u8::new_Property(Operator::kFoldable),
            c"Scratchy".as_ptr(),
            2,
            0,
            0,
            2,
            0,
            0,
            11.77,
        );
        rt::check!(
            Operator1_f64::Equals(&raw const op1a, &raw mut op1a as *const Operator),
            V8_Fatal,
            c"op1a.Equals(&op1a)"
        );
        rt::check!(
            Operator1_f64::Equals(&raw const op1a, &raw mut op1b as *const Operator),
            V8_Fatal,
            c"op1a.Equals(&op1b)"
        );
        rt::check!(
            Operator1_f64::Equals(&raw const op1b, &raw mut op1a as *const Operator),
            V8_Fatal,
            c"op1b.Equals(&op1a)"
        );
        rt::check!(
            Operator1_f64::Equals(&raw const op1b, &raw mut op1b as *const Operator),
            V8_Fatal,
            c"op1b.Equals(&op1b)"
        );
        let mut op2a = rt::room!(Operator1_f64);
        Operator1_f64::ctor(
            &raw mut op2a,
            24,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"Im".as_ptr(),
            0,
            0,
            0,
            0,
            0,
            0,
            3.1,
        );
        let mut op2b = rt::room!(Operator1_f64);
        Operator1_f64::ctor(
            &raw mut op2b,
            24,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"Im".as_ptr(),
            0,
            0,
            0,
            0,
            0,
            0,
            3.2,
        );
        rt::check!(
            Operator1_f64::Equals(&raw const op2a, &raw mut op2a as *const Operator),
            V8_Fatal,
            c"op2a.Equals(&op2a)"
        );
        rt::check!(
            !Operator1_f64::Equals(&raw const op2a, &raw mut op2b as *const Operator),
            V8_Fatal,
            c"!op2a.Equals(&op2b)"
        );
        rt::check!(
            !Operator1_f64::Equals(&raw const op2b, &raw mut op2a as *const Operator),
            V8_Fatal,
            c"!op2b.Equals(&op2a)"
        );
        rt::check!(
            Operator1_f64::Equals(&raw const op2b, &raw mut op2b as *const Operator),
            V8_Fatal,
            c"op2b.Equals(&op2b)"
        );
        rt::check!(
            !Operator1_f64::Equals(&raw const op1a, &raw mut op2a as *const Operator),
            V8_Fatal,
            c"!op1a.Equals(&op2a)"
        );
        rt::check!(
            !Operator1_f64::Equals(&raw const op1a, &raw mut op2b as *const Operator),
            V8_Fatal,
            c"!op1a.Equals(&op2b)"
        );
        rt::check!(
            !Operator1_f64::Equals(&raw const op1b, &raw mut op2a as *const Operator),
            V8_Fatal,
            c"!op1b.Equals(&op2a)"
        );
        rt::check!(
            !Operator1_f64::Equals(&raw const op1b, &raw mut op2b as *const Operator),
            V8_Fatal,
            c"!op1b.Equals(&op2b)"
        );
        rt::check!(
            !Operator1_f64::Equals(&raw const op2a, &raw mut op1a as *const Operator),
            V8_Fatal,
            c"!op2a.Equals(&op1a)"
        );
        rt::check!(
            !Operator1_f64::Equals(&raw const op2a, &raw mut op1b as *const Operator),
            V8_Fatal,
            c"!op2a.Equals(&op1b)"
        );
        rt::check!(
            !Operator1_f64::Equals(&raw const op2b, &raw mut op1a as *const Operator),
            V8_Fatal,
            c"!op2b.Equals(&op1a)"
        );
        rt::check!(
            !Operator1_f64::Equals(&raw const op2b, &raw mut op1b as *const Operator),
            V8_Fatal,
            c"!op2b.Equals(&op1b)"
        );
        let mut op3 = rt::room!(Operator1_f64);
        Operator1_f64::ctor(
            &raw mut op3,
            25,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"Weepy".as_ptr(),
            0,
            0,
            0,
            0,
            0,
            0,
            1.1,
        );
        rt::check!(
            !Operator1_f64::Equals(&raw const op1a, &raw mut op3 as *const Operator),
            V8_Fatal,
            c"!op1a.Equals(&op3)"
        );
        rt::check!(
            !Operator1_f64::Equals(&raw const op1b, &raw mut op3 as *const Operator),
            V8_Fatal,
            c"!op1b.Equals(&op3)"
        );
        rt::check!(
            !Operator1_f64::Equals(&raw const op2a, &raw mut op3 as *const Operator),
            V8_Fatal,
            c"!op2a.Equals(&op3)"
        );
        rt::check!(
            !Operator1_f64::Equals(&raw const op2b, &raw mut op3 as *const Operator),
            V8_Fatal,
            c"!op2b.Equals(&op3)"
        );
        rt::check!(
            !Operator1_f64::Equals(&raw const op3, &raw mut op1a as *const Operator),
            V8_Fatal,
            c"!op3.Equals(&op1a)"
        );
        rt::check!(
            !Operator1_f64::Equals(&raw const op3, &raw mut op1b as *const Operator),
            V8_Fatal,
            c"!op3.Equals(&op1b)"
        );
        rt::check!(
            !Operator1_f64::Equals(&raw const op3, &raw mut op2a as *const Operator),
            V8_Fatal,
            c"!op3.Equals(&op2a)"
        );
        rt::check!(
            !Operator1_f64::Equals(&raw const op3, &raw mut op2b as *const Operator),
            V8_Fatal,
            c"!op3.Equals(&op2b)"
        );
        let mut op4a = rt::room!(Operator1_f64);
        Operator1_f64::ctor(
            &raw mut op4a,
            24,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"Bashful".as_ptr(),
            0,
            0,
            0,
            0,
            0,
            0,
            1.0,
        );
        let mut op4b = rt::room!(Operator1_f64);
        Operator1_f64::ctor(
            &raw mut op4b,
            24,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"Bashful".as_ptr(),
            0,
            0,
            0,
            0,
            0,
            0,
            1.0,
        );
        rt::check!(
            Operator1_f64::Equals(&raw const op4a, &raw mut op4a as *const Operator),
            V8_Fatal,
            c"op4a.Equals(&op4a)"
        );
        rt::check!(
            Operator1_f64::Equals(&raw const op4a, &raw mut op4b as *const Operator),
            V8_Fatal,
            c"op4a.Equals(&op4b)"
        );
        rt::check!(
            Operator1_f64::Equals(&raw const op4b, &raw mut op4a as *const Operator),
            V8_Fatal,
            c"op4b.Equals(&op4a)"
        );
        rt::check!(
            Operator1_f64::Equals(&raw const op4b, &raw mut op4b as *const Operator),
            V8_Fatal,
            c"op4b.Equals(&op4b)"
        );
        rt::check!(
            !Operator1_f64::Equals(&raw const op3, &raw mut op4a as *const Operator),
            V8_Fatal,
            c"!op3.Equals(&op4a)"
        );
        rt::check!(
            !Operator1_f64::Equals(&raw const op3, &raw mut op4b as *const Operator),
            V8_Fatal,
            c"!op3.Equals(&op4b)"
        );
        rt::check!(
            !Operator1_f64::Equals(&raw const op3, &raw mut op4a as *const Operator),
            V8_Fatal,
            c"!op3.Equals(&op4a)"
        );
        rt::check!(
            !Operator1_f64::Equals(&raw const op3, &raw mut op4b as *const Operator),
            V8_Fatal,
            c"!op3.Equals(&op4b)"
        );
    }
}

pub static OperatorTest_TestOperator1double_Equals_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OperatorTest_TestOperator1double_Equals_Test_test_info_() {
    *OperatorTest_TestOperator1double_Equals_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ffb4_6ffb4);
        string::ctor_0(t_1.p(), c"OperatorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestOperator1double_Equals".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    182,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                182,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                182,
            ),
            __Cr_unique_ptr_ffb4_6ffb4::release({
                *t_4.p() = make_unique_bac7();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OperatorTest_TestOperator1double_Equals_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTest_TestOpParameter_Operator1double_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTest_TestOpParameter_Operator1double_Test_vtable {
    pub destroy: unsafe fn(*mut OperatorTest_TestOpParameter_Operator1double_Test),
    pub delete: unsafe fn(*mut OperatorTest_TestOpParameter_Operator1double_Test),
    pub SetUp: unsafe fn(*mut OperatorTest_TestOpParameter_Operator1double_Test),
    pub TearDown: unsafe fn(*mut OperatorTest_TestOpParameter_Operator1double_Test),
    pub TestBody: unsafe fn(*mut OperatorTest_TestOpParameter_Operator1double_Test),
    pub Setup:
        unsafe fn(*mut OperatorTest_TestOpParameter_Operator1double_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OperatorTest_TestOpParameter_Operator1double_Test_VTABLE: rt::Const<(
    rt::VTable<OperatorTest_TestOpParameter_Operator1double_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OperatorTest_TestOpParameter_Operator1double_Test_vtable {
        destroy: OperatorTest_TestOpParameter_Operator1double_Test::dtor,
        delete: |p0| unsafe {
            OperatorTest_TestOpParameter_Operator1double_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OperatorTest_TestOpParameter_Operator1double_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OperatorTest_TestOpParameter_Operator1double_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const OperatorTest_TestOpParameter_Operator1double_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut values: [f64; 5] = [7777.5, -66.0, 0.0, 11.0, 0.1];
        let mut i: usize = 0;
        while i < size_of::<[i8; 5]>() {
            {
                let mut op = rt::room!(Operator1_f64);
                Operator1_f64::ctor(
                    &raw mut op,
                    33,
                    Flags_Property_u8::new_Property(Operator::kNoProperties),
                    c"Scurvy".as_ptr(),
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    *(&raw mut values as *mut f64).add(i),
                );
                let _cmp = CmpEQImpl_f64_f64(
                    *(&raw mut values as *mut f64).add(i),
                    *OpParameter_f64(&raw mut op as *const Operator),
                );
                rt::check!(_cmp, V8_Fatal, c"values[i] == OpParameter<double>(&op)");
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static OperatorTest_TestOpParameter_Operator1double_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OperatorTest_TestOpParameter_Operator1double_Test_test_info_() {
    *OperatorTest_TestOpParameter_Operator1double_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a7ee);
        string::ctor_0(t_1.p(), c"OperatorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestOpParameter_Operator1double".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    235,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                235,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                235,
            ),
            unique_ptr_a7ee::release({
                *t_4.p() = make_unique_b074();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OperatorTest_TestOpParameter_Operator1double_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTest_TestOpParameter_Operator1float_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTest_TestOpParameter_Operator1float_Test_vtable {
    pub destroy: unsafe fn(*mut OperatorTest_TestOpParameter_Operator1float_Test),
    pub delete: unsafe fn(*mut OperatorTest_TestOpParameter_Operator1float_Test),
    pub SetUp: unsafe fn(*mut OperatorTest_TestOpParameter_Operator1float_Test),
    pub TearDown: unsafe fn(*mut OperatorTest_TestOpParameter_Operator1float_Test),
    pub TestBody: unsafe fn(*mut OperatorTest_TestOpParameter_Operator1float_Test),
    pub Setup:
        unsafe fn(*mut OperatorTest_TestOpParameter_Operator1float_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OperatorTest_TestOpParameter_Operator1float_Test_VTABLE: rt::Const<(
    rt::VTable<OperatorTest_TestOpParameter_Operator1float_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OperatorTest_TestOpParameter_Operator1float_Test_vtable {
        destroy: OperatorTest_TestOpParameter_Operator1float_Test::dtor,
        delete: |p0| unsafe {
            OperatorTest_TestOpParameter_Operator1float_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OperatorTest_TestOpParameter_Operator1float_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OperatorTest_TestOpParameter_Operator1float_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const OperatorTest_TestOpParameter_Operator1float_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut values: [f32; 5] = [7777.5f64 as f32, -66.0, 0.0, 11.0, 0.1f64 as f32];
        let mut i: usize = 0;
        while i < size_of::<[i8; 5]>() {
            {
                let mut op = rt::room!(Operator1_f32);
                Operator1_f32::ctor(
                    &raw mut op,
                    33,
                    Flags_Property_u8::new_Property(Operator::kNoProperties),
                    c"Scurvy".as_ptr(),
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    *(&raw mut values as *mut f32).add(i),
                );
                let _cmp = CmpEQImpl_f32_f32(
                    *(&raw mut values as *mut f32).add(i),
                    *OpParameter_f32(&raw mut op as *const Operator),
                );
                rt::check!(_cmp, V8_Fatal, c"values[i] == OpParameter<float>(&op)");
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static OperatorTest_TestOpParameter_Operator1float_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OperatorTest_TestOpParameter_Operator1float_Test_test_info_() {
    *OperatorTest_TestOpParameter_Operator1float_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7db8);
        string::ctor_0(t_1.p(), c"OperatorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestOpParameter_Operator1float".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    244,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                244,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                244,
            ),
            unique_ptr_7db8::release({
                *t_4.p() = make_unique_4c9c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OperatorTest_TestOpParameter_Operator1float_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTest_TestOpParameter_Operator1int_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTest_TestOpParameter_Operator1int_Test_vtable {
    pub destroy: unsafe fn(*mut OperatorTest_TestOpParameter_Operator1int_Test),
    pub delete: unsafe fn(*mut OperatorTest_TestOpParameter_Operator1int_Test),
    pub SetUp: unsafe fn(*mut OperatorTest_TestOpParameter_Operator1int_Test),
    pub TearDown: unsafe fn(*mut OperatorTest_TestOpParameter_Operator1int_Test),
    pub TestBody: unsafe fn(*mut OperatorTest_TestOpParameter_Operator1int_Test),
    pub Setup:
        unsafe fn(*mut OperatorTest_TestOpParameter_Operator1int_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OperatorTest_TestOpParameter_Operator1int_Test_VTABLE: rt::Const<(
    rt::VTable<OperatorTest_TestOpParameter_Operator1int_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OperatorTest_TestOpParameter_Operator1int_Test_vtable {
        destroy: OperatorTest_TestOpParameter_Operator1int_Test::dtor,
        delete: |p0| unsafe {
            OperatorTest_TestOpParameter_Operator1int_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OperatorTest_TestOpParameter_Operator1int_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OperatorTest_TestOpParameter_Operator1int_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const OperatorTest_TestOpParameter_Operator1int_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut values: [i32; 6] = [7777, -66, 0, 11, 1, 0x666AFF];
        let mut i: usize = 0;
        while i < size_of::<[i8; 6]>() {
            {
                let mut op = rt::room!(Operator1_i32);
                Operator1_i32::ctor(
                    &raw mut op,
                    33,
                    Flags_Property_u8::new_Property(Operator::kNoProperties),
                    c"Scurvy".as_ptr(),
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    *(&raw mut values as *mut i32).add(i),
                );
                let _cmp = CmpEQImpl_i32_i32(
                    *(&raw mut values as *mut i32).add(i),
                    *OpParameter_i32(&raw mut op as *const Operator),
                );
                rt::check!(_cmp, V8_Fatal, c"values[i] == OpParameter<int>(&op)");
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static OperatorTest_TestOpParameter_Operator1int_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OperatorTest_TestOpParameter_Operator1int_Test_test_info_() {
    *OperatorTest_TestOpParameter_Operator1int_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0eb9);
        string::ctor_0(t_1.p(), c"OperatorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestOpParameter_Operator1int".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    256,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                256,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                256,
            ),
            unique_ptr_0eb9::release({
                *t_4.p() = __Cr_make_unique_3f73_712_83f73();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OperatorTest_TestOpParameter_Operator1int_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTest_Operator_CountsOrder_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTest_Operator_CountsOrder_Test_vtable {
    pub destroy: unsafe fn(*mut OperatorTest_Operator_CountsOrder_Test),
    pub delete: unsafe fn(*mut OperatorTest_Operator_CountsOrder_Test),
    pub SetUp: unsafe fn(*mut OperatorTest_Operator_CountsOrder_Test),
    pub TearDown: unsafe fn(*mut OperatorTest_Operator_CountsOrder_Test),
    pub TestBody: unsafe fn(*mut OperatorTest_Operator_CountsOrder_Test),
    pub Setup: unsafe fn(*mut OperatorTest_Operator_CountsOrder_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OperatorTest_Operator_CountsOrder_Test_VTABLE: rt::Const<(
    rt::VTable<OperatorTest_Operator_CountsOrder_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OperatorTest_Operator_CountsOrder_Test_vtable {
        destroy: OperatorTest_Operator_CountsOrder_Test::dtor,
        delete: |p0| unsafe {
            OperatorTest_Operator_CountsOrder_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OperatorTest_Operator_CountsOrder_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OperatorTest_Operator_CountsOrder_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const OperatorTest_Operator_CountsOrder_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut op = rt::room!(Operator);
        Operator::ctor(
            &raw mut op,
            29,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"Flashy".as_ptr(),
            11,
            22,
            33,
            44,
            55,
            66,
        );
        let _cmp = CmpEQImpl_i32_i32(11, Operator::ValueInputCount(&raw const op));
        rt::check!(_cmp, V8_Fatal, c"11 == op.ValueInputCount()");
        let _cmp = CmpEQImpl_i32_i32(22, Operator::EffectInputCount(&raw const op));
        rt::check!(_cmp, V8_Fatal, c"22 == op.EffectInputCount()");
        let _cmp = CmpEQImpl_i32_i32(33, Operator::ControlInputCount(&raw const op));
        rt::check!(_cmp, V8_Fatal, c"33 == op.ControlInputCount()");
        let _cmp = CmpEQImpl_i32_i32(44, Operator::ValueOutputCount(&raw const op));
        rt::check!(_cmp, V8_Fatal, c"44 == op.ValueOutputCount()");
        let _cmp = CmpEQImpl_i32_i32(55, Operator::EffectOutputCount(&raw const op));
        rt::check!(_cmp, V8_Fatal, c"55 == op.EffectOutputCount()");
        let _cmp = CmpEQImpl_i32_i32(66, Operator::ControlOutputCount(&raw const op));
        rt::check!(_cmp, V8_Fatal, c"66 == op.ControlOutputCount()");
    }
}

pub static OperatorTest_Operator_CountsOrder_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OperatorTest_Operator_CountsOrder_Test_test_info_() {
    *OperatorTest_Operator_CountsOrder_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0b51);
        string::ctor_0(t_1.p(), c"OperatorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Operator_CountsOrder".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    265,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                265,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                265,
            ),
            unique_ptr_0b51::release({
                *t_4.p() = make_unique_a092();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OperatorTest_Operator_CountsOrder_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
