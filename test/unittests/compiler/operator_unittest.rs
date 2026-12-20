// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/operator-unittest.cc

use crate::imports::strcmp;
use crate::lib::memory::{
    UniquePtrI8Array, UniquePtrOperatorTestOperatorCountsOrderTest,
    UniquePtrOperatorTestTestOpParameterOperator1doubleTest, UniquePtrOperatorTestTestOpParameterOperator1floatTest,
    UniquePtrOperatorTestTestOpParameterOperator1intTest, UniquePtrOperatorTestTestOperator1doubleEqualsTest,
    UniquePtrOperatorTestTestOperator1doubleHashTest, UniquePtrOperatorTestTestOperator1doublePrintTest,
    UniquePtrOperatorTestTestOperator1intEqualsTest, UniquePtrOperatorTestTestOperator1intHashTest,
    UniquePtrOperatorTestTestOperator1intPrintTest, UniquePtrOperatorTestTestOperatorEqualsTest,
    UniquePtrOperatorTestTestOperatorHashTest, UniquePtrOperatorTestTestOperatorMnemonicTest,
    UniquePtrOperatorTestTestOperatorPrintTest, allocator, make_unique,
};
use crate::lib::ostream::basic_ostream;
use crate::lib::sstream::basic_ostringstream;
use crate::lib::string::basic_string;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_eq, v8_fatal};
use crate::src::base::macros::arraysize;
use crate::src::compiler::operator::{
    OpEqualTo, OpEqualToF32, OpEqualToF64, OpHash, OpHashF32, OpHashF64, Operator, Operator1, Operator1F32,
    Operator1F64, OperatorProperty, op_parameter, print_operator,
};
use crate::src::utils::allocation::str_dup;
use crate::test_::common::copies::src::base::logging::{cmp_eq_impl_f32, cmp_eq_impl_f64};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, get_type_id_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTestTestOperatorMnemonicTest {
    pub base: Test,
}

impl OperatorTestTestOperatorMnemonicTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            op1 = Operator::construct(
                10,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"ThisOne".as_ptr(),
                0,
                0,
                0,
                0,
                0,
                0
            )
        );
        check_eq!(0, strcmp(Operator::mnemonic(op1), c"ThisOne".as_ptr()), c"0 == strcmp(op1.mnemonic(), \"ThisOne\")");
        rt::local!(
            op2 = Operator::construct(
                11,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"ThatOne".as_ptr(),
                0,
                0,
                0,
                0,
                0,
                0
            )
        );
        check_eq!(0, strcmp(Operator::mnemonic(op2), c"ThatOne".as_ptr()), c"0 == strcmp(op2.mnemonic(), \"ThatOne\")");
        rt::local!(
            Operator1<i32>,
            op3 = <Operator1<i32>>::construct_i32(
                12,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Mnemonic1".as_ptr(),
                0,
                0,
                0,
                1,
                0,
                0,
                12333
            )
        );
        check_eq!(
            0,
            strcmp(Operator::mnemonic(op3 as *const Operator), c"Mnemonic1".as_ptr()),
            c"0 == strcmp(op3.mnemonic(), \"Mnemonic1\")"
        );
        rt::local!(
            op4 = Operator1F64::construct_f64(
                13,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"TheOther".as_ptr(),
                0,
                0,
                0,
                1,
                0,
                0,
                99.9
            )
        );
        check_eq!(
            0,
            strcmp(Operator::mnemonic(op4 as *const Operator), c"TheOther".as_ptr()),
            c"0 == strcmp(op4.mnemonic(), \"TheOther\")"
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOperatorTestTestOperatorMnemonicTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestOperator_Mnemonic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    24,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                24,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                24,
            ),
            UniquePtrOperatorTestTestOperatorMnemonicTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OperatorTestTestOperatorMnemonicTest>>(TestFactoryImplVtable::<OperatorTestTestOperatorMnemonicTest>::new_operator_test_test_operator_mnemonic_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OperatorTestTestOperatorMnemonicTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const OPERATOR_TEST_TEST_OPERATOR_MNEMONIC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTestTestOperatorMnemonicTestVtable {
    pub destroy: unsafe fn(*mut OperatorTestTestOperatorMnemonicTest),
    pub delete: unsafe fn(*mut OperatorTestTestOperatorMnemonicTest),
    pub set_up: unsafe fn(*mut OperatorTestTestOperatorMnemonicTest),
    pub tear_down: unsafe fn(*mut OperatorTestTestOperatorMnemonicTest),
    pub test_body: unsafe fn(*mut OperatorTestTestOperatorMnemonicTest),
    pub setup: unsafe fn(*mut OperatorTestTestOperatorMnemonicTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OPERATOR_TEST_TEST_OPERATOR_MNEMONIC_TEST_VTABLE: rt::Const<(
    rt::VTable<OperatorTestTestOperatorMnemonicTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OperatorTestTestOperatorMnemonicTestVtable {
        destroy: OperatorTestTestOperatorMnemonicTest::destroy,
        delete: |p0| unsafe {
            OperatorTestTestOperatorMnemonicTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OperatorTestTestOperatorMnemonicTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTestTestOperatorHashTest {
    pub base: Test,
}

impl OperatorTestTestOperatorHashTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            op1 = Operator::construct(
                17,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Another".as_ptr(),
                0,
                0,
                0,
                0,
                0,
                0
            )
        );
        check_eq!(17, Operator::hash_code(op1) as i32, c"17 == static_cast<int>(op1.HashCode())");
        rt::local!(
            op2 = Operator::construct(
                18,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Falsch".as_ptr(),
                0,
                0,
                0,
                0,
                0,
                0
            )
        );
        check_eq!(18, Operator::hash_code(op2) as i32, c"18 == static_cast<int>(op2.HashCode())");
    }
}

pub static OPERATOR_TEST_TEST_OPERATOR_HASH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_operator_test_test_operator_hash_test_test_info() {
    *OPERATOR_TEST_TEST_OPERATOR_HASH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOperatorTestTestOperatorHashTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestOperator_Hash".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    38,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                38,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                38,
            ),
            UniquePtrOperatorTestTestOperatorHashTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OperatorTestTestOperatorHashTest>>(TestFactoryImplVtable::<OperatorTestTestOperatorHashTest>::new_operator_test_test_operator_hash_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OperatorTestTestOperatorHashTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const OPERATOR_TEST_TEST_OPERATOR_HASH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTestTestOperatorHashTestVtable {
    pub destroy: unsafe fn(*mut OperatorTestTestOperatorHashTest),
    pub delete: unsafe fn(*mut OperatorTestTestOperatorHashTest),
    pub set_up: unsafe fn(*mut OperatorTestTestOperatorHashTest),
    pub tear_down: unsafe fn(*mut OperatorTestTestOperatorHashTest),
    pub test_body: unsafe fn(*mut OperatorTestTestOperatorHashTest),
    pub setup: unsafe fn(*mut OperatorTestTestOperatorHashTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OPERATOR_TEST_TEST_OPERATOR_HASH_TEST_VTABLE: rt::Const<(
    rt::VTable<OperatorTestTestOperatorHashTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OperatorTestTestOperatorHashTestVtable {
        destroy: OperatorTestTestOperatorHashTest::destroy,
        delete: |p0| unsafe {
            OperatorTestTestOperatorHashTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OperatorTestTestOperatorHashTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTestTestOperatorEqualsTest {
    pub base: Test,
}

impl OperatorTestTestOperatorEqualsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            op1a = Operator::construct(
                19,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Another1".as_ptr(),
                0,
                0,
                0,
                0,
                0,
                0
            )
        );
        rt::local!(
            op1b = Operator::construct(
                19,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Foldable),
                c"Another2".as_ptr(),
                2,
                0,
                0,
                2,
                0,
                0
            )
        );
        check!(Operator::equals(op1a, op1a), c"op1a.Equals(&op1a)");
        check!(Operator::equals(op1a, op1b), c"op1a.Equals(&op1b)");
        check!(Operator::equals(op1b, op1a), c"op1b.Equals(&op1a)");
        check!(Operator::equals(op1b, op1b), c"op1b.Equals(&op1b)");
        rt::local!(
            op2a = Operator::construct(
                20,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Falsch1".as_ptr(),
                0,
                0,
                0,
                0,
                0,
                0
            )
        );
        rt::local!(
            op2b = Operator::construct(
                20,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Foldable),
                c"Falsch2".as_ptr(),
                1,
                0,
                0,
                1,
                0,
                0
            )
        );
        check!(Operator::equals(op2a, op2a), c"op2a.Equals(&op2a)");
        check!(Operator::equals(op2a, op2b), c"op2a.Equals(&op2b)");
        check!(Operator::equals(op2b, op2a), c"op2b.Equals(&op2a)");
        check!(Operator::equals(op2b, op2b), c"op2b.Equals(&op2b)");
        check!(!Operator::equals(op1a, op2a), c"!op1a.Equals(&op2a)");
        check!(!Operator::equals(op1a, op2b), c"!op1a.Equals(&op2b)");
        check!(!Operator::equals(op1b, op2a), c"!op1b.Equals(&op2a)");
        check!(!Operator::equals(op1b, op2b), c"!op1b.Equals(&op2b)");
        check!(!Operator::equals(op2a, op1a), c"!op2a.Equals(&op1a)");
        check!(!Operator::equals(op2a, op1b), c"!op2a.Equals(&op1b)");
        check!(!Operator::equals(op2b, op1a), c"!op2b.Equals(&op1a)");
        check!(!Operator::equals(op2b, op1b), c"!op2b.Equals(&op1b)");
    }
}

pub static OPERATOR_TEST_TEST_OPERATOR_EQUALS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_operator_test_test_operator_equals_test_test_info() {
    *OPERATOR_TEST_TEST_OPERATOR_EQUALS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOperatorTestTestOperatorEqualsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestOperator_Equals".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    46,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                46,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                46,
            ),
            UniquePtrOperatorTestTestOperatorEqualsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OperatorTestTestOperatorEqualsTest>>(TestFactoryImplVtable::<OperatorTestTestOperatorEqualsTest>::new_operator_test_test_operator_equals_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OperatorTestTestOperatorEqualsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const OPERATOR_TEST_TEST_OPERATOR_EQUALS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTestTestOperatorEqualsTestVtable {
    pub destroy: unsafe fn(*mut OperatorTestTestOperatorEqualsTest),
    pub delete: unsafe fn(*mut OperatorTestTestOperatorEqualsTest),
    pub set_up: unsafe fn(*mut OperatorTestTestOperatorEqualsTest),
    pub tear_down: unsafe fn(*mut OperatorTestTestOperatorEqualsTest),
    pub test_body: unsafe fn(*mut OperatorTestTestOperatorEqualsTest),
    pub setup: unsafe fn(*mut OperatorTestTestOperatorEqualsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OPERATOR_TEST_TEST_OPERATOR_EQUALS_TEST_VTABLE: rt::Const<(
    rt::VTable<OperatorTestTestOperatorEqualsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OperatorTestTestOperatorEqualsTestVtable {
        destroy: OperatorTestTestOperatorEqualsTest::destroy,
        delete: |p0| unsafe {
            OperatorTestTestOperatorEqualsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OperatorTestTestOperatorEqualsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn operator_to_string(op: *mut Operator) -> UniquePtrI8Array {
    rt::object!(os = basic_ostringstream::construct());
    print_operator(os as *mut basic_ostream, op);
    {
        rt::temp!(t, basic_string<i8>);
        basic_ostringstream::str(t.p(), os);
        UniquePtrI8Array::with_ptr(str_dup(<basic_string<i8>>::c_str(t.live())))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTestTestOperatorPrintTest {
    pub base: Test,
}

impl OperatorTestTestOperatorPrintTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            op1a = Operator::construct(
                19,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Another1".as_ptr(),
                0,
                0,
                0,
                0,
                0,
                0
            )
        );
        rt::local!(
            op1b = Operator::construct(
                19,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Foldable),
                c"Another2".as_ptr(),
                2,
                0,
                0,
                2,
                0,
                0
            )
        );
        check_eq!(
            0,
            strcmp(c"Another1".as_ptr(), rt::scoped(operator_to_string(op1a)).0.get()),
            c"0 == strcmp(\"Another1\", OperatorToString(&op1a).get())"
        );
        check_eq!(
            0,
            strcmp(c"Another2".as_ptr(), rt::scoped(operator_to_string(op1b)).0.get()),
            c"0 == strcmp(\"Another2\", OperatorToString(&op1b).get())"
        );
        rt::local!(
            op2a = Operator::construct(
                20,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Flog1".as_ptr(),
                0,
                0,
                0,
                0,
                0,
                0
            )
        );
        rt::local!(
            op2b = Operator::construct(
                20,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Foldable),
                c"Flog2".as_ptr(),
                1,
                0,
                0,
                1,
                0,
                0
            )
        );
        check_eq!(
            0,
            strcmp(c"Flog1".as_ptr(), rt::scoped(operator_to_string(op2a)).0.get()),
            c"0 == strcmp(\"Flog1\", OperatorToString(&op2a).get())"
        );
        check_eq!(
            0,
            strcmp(c"Flog2".as_ptr(), rt::scoped(operator_to_string(op2b)).0.get()),
            c"0 == strcmp(\"Flog2\", OperatorToString(&op2b).get())"
        );
    }
}

pub static OPERATOR_TEST_TEST_OPERATOR_PRINT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_operator_test_test_operator_print_test_test_info() {
    *OPERATOR_TEST_TEST_OPERATOR_PRINT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOperatorTestTestOperatorPrintTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestOperator_Print".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    80,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                80,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                80,
            ),
            UniquePtrOperatorTestTestOperatorPrintTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OperatorTestTestOperatorPrintTest>>(TestFactoryImplVtable::<OperatorTestTestOperatorPrintTest>::new_operator_test_test_operator_print_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OperatorTestTestOperatorPrintTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const OPERATOR_TEST_TEST_OPERATOR_PRINT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTestTestOperatorPrintTestVtable {
    pub destroy: unsafe fn(*mut OperatorTestTestOperatorPrintTest),
    pub delete: unsafe fn(*mut OperatorTestTestOperatorPrintTest),
    pub set_up: unsafe fn(*mut OperatorTestTestOperatorPrintTest),
    pub tear_down: unsafe fn(*mut OperatorTestTestOperatorPrintTest),
    pub test_body: unsafe fn(*mut OperatorTestTestOperatorPrintTest),
    pub setup: unsafe fn(*mut OperatorTestTestOperatorPrintTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OPERATOR_TEST_TEST_OPERATOR_PRINT_TEST_VTABLE: rt::Const<(
    rt::VTable<OperatorTestTestOperatorPrintTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OperatorTestTestOperatorPrintTestVtable {
        destroy: OperatorTestTestOperatorPrintTest::destroy,
        delete: |p0| unsafe {
            OperatorTestTestOperatorPrintTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OperatorTestTestOperatorPrintTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTestTestOperator1intHashTest {
    pub base: Test,
}

impl OperatorTestTestOperator1intHashTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            Operator1<i32>,
            op1a = <Operator1<i32>>::construct_i32(
                23,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Wolfie".as_ptr(),
                0,
                0,
                0,
                0,
                0,
                0,
                11
            )
        );
        rt::local!(
            Operator1<i32>,
            op1b = <Operator1<i32>>::construct_i32(
                23,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Foldable),
                c"Doggie".as_ptr(),
                2,
                0,
                0,
                2,
                0,
                0,
                11
            )
        );
        check!(
            <Operator1<i32>>::hash_code_i32(op1a) == <Operator1<i32>>::hash_code_i32(op1b),
            c"op1a.HashCode() == op1b.HashCode()"
        );
        rt::local!(
            Operator1<i32>,
            op2a = <Operator1<i32>>::construct_i32(
                24,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Arfie".as_ptr(),
                0,
                0,
                0,
                0,
                0,
                0,
                3
            )
        );
        rt::local!(
            Operator1<i32>,
            op2b = <Operator1<i32>>::construct_i32(
                24,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Arfie".as_ptr(),
                0,
                0,
                0,
                0,
                0,
                0,
                4
            )
        );
        check!(
            <Operator1<i32>>::hash_code_i32(op1a) != <Operator1<i32>>::hash_code_i32(op2a),
            c"op1a.HashCode() != op2a.HashCode()"
        );
        check!(
            <Operator1<i32>>::hash_code_i32(op2a) != <Operator1<i32>>::hash_code_i32(op2b),
            c"op2a.HashCode() != op2b.HashCode()"
        );
    }
}

pub static OPERATOR_TEST_TEST_OPERATOR1INT_HASH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_operator_test_test_operator1int_hash_test_test_info() {
    *OPERATOR_TEST_TEST_OPERATOR1INT_HASH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOperatorTestTestOperator1intHashTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestOperator1int_Hash".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    94,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                94,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                94,
            ),
            UniquePtrOperatorTestTestOperator1intHashTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OperatorTestTestOperator1intHashTest>>(TestFactoryImplVtable::<OperatorTestTestOperator1intHashTest>::new_operator_test_test_operator1int_hash_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OperatorTestTestOperator1intHashTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const OPERATOR_TEST_TEST_OPERATOR1INT_HASH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTestTestOperator1intHashTestVtable {
    pub destroy: unsafe fn(*mut OperatorTestTestOperator1intHashTest),
    pub delete: unsafe fn(*mut OperatorTestTestOperator1intHashTest),
    pub set_up: unsafe fn(*mut OperatorTestTestOperator1intHashTest),
    pub tear_down: unsafe fn(*mut OperatorTestTestOperator1intHashTest),
    pub test_body: unsafe fn(*mut OperatorTestTestOperator1intHashTest),
    pub setup: unsafe fn(*mut OperatorTestTestOperator1intHashTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OPERATOR_TEST_TEST_OPERATOR1INT_HASH_TEST_VTABLE: rt::Const<(
    rt::VTable<OperatorTestTestOperator1intHashTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OperatorTestTestOperator1intHashTestVtable {
        destroy: OperatorTestTestOperator1intHashTest::destroy,
        delete: |p0| unsafe {
            OperatorTestTestOperator1intHashTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OperatorTestTestOperator1intHashTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTestTestOperator1intEqualsTest {
    pub base: Test,
}

impl OperatorTestTestOperator1intEqualsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            Operator1<i32>,
            op1a = <Operator1<i32>>::construct_i32(
                23,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Scratchy".as_ptr(),
                0,
                0,
                0,
                0,
                0,
                0,
                11
            )
        );
        rt::local!(
            Operator1<i32>,
            op1b = <Operator1<i32>>::construct_i32(
                23,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Foldable),
                c"Scratchy".as_ptr(),
                2,
                0,
                0,
                2,
                0,
                0,
                11
            )
        );
        check!(<Operator1<i32>>::equals_i32(op1a, op1a as *const Operator), c"op1a.Equals(&op1a)");
        check!(<Operator1<i32>>::equals_i32(op1a, op1b as *const Operator), c"op1a.Equals(&op1b)");
        check!(<Operator1<i32>>::equals_i32(op1b, op1a as *const Operator), c"op1b.Equals(&op1a)");
        check!(<Operator1<i32>>::equals_i32(op1b, op1b as *const Operator), c"op1b.Equals(&op1b)");
        rt::local!(
            Operator1<i32>,
            op2a = <Operator1<i32>>::construct_i32(
                24,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Im".as_ptr(),
                0,
                0,
                0,
                0,
                0,
                0,
                3
            )
        );
        rt::local!(
            Operator1<i32>,
            op2b = <Operator1<i32>>::construct_i32(
                24,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Im".as_ptr(),
                0,
                0,
                0,
                0,
                0,
                0,
                4
            )
        );
        check!(<Operator1<i32>>::equals_i32(op2a, op2a as *const Operator), c"op2a.Equals(&op2a)");
        check!(!<Operator1<i32>>::equals_i32(op2a, op2b as *const Operator), c"!op2a.Equals(&op2b)");
        check!(!<Operator1<i32>>::equals_i32(op2b, op2a as *const Operator), c"!op2b.Equals(&op2a)");
        check!(<Operator1<i32>>::equals_i32(op2b, op2b as *const Operator), c"op2b.Equals(&op2b)");
        check!(!<Operator1<i32>>::equals_i32(op1a, op2a as *const Operator), c"!op1a.Equals(&op2a)");
        check!(!<Operator1<i32>>::equals_i32(op1a, op2b as *const Operator), c"!op1a.Equals(&op2b)");
        check!(!<Operator1<i32>>::equals_i32(op1b, op2a as *const Operator), c"!op1b.Equals(&op2a)");
        check!(!<Operator1<i32>>::equals_i32(op1b, op2b as *const Operator), c"!op1b.Equals(&op2b)");
        check!(!<Operator1<i32>>::equals_i32(op2a, op1a as *const Operator), c"!op2a.Equals(&op1a)");
        check!(!<Operator1<i32>>::equals_i32(op2a, op1b as *const Operator), c"!op2a.Equals(&op1b)");
        check!(!<Operator1<i32>>::equals_i32(op2b, op1a as *const Operator), c"!op2b.Equals(&op1a)");
        check!(!<Operator1<i32>>::equals_i32(op2b, op1b as *const Operator), c"!op2b.Equals(&op1b)");
        rt::local!(
            op3 = Operator::construct(
                25,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Weepy".as_ptr(),
                0,
                0,
                0,
                0,
                0,
                0
            )
        );
        check!(!<Operator1<i32>>::equals_i32(op1a, op3), c"!op1a.Equals(&op3)");
        check!(!<Operator1<i32>>::equals_i32(op1b, op3), c"!op1b.Equals(&op3)");
        check!(!<Operator1<i32>>::equals_i32(op2a, op3), c"!op2a.Equals(&op3)");
        check!(!<Operator1<i32>>::equals_i32(op2b, op3), c"!op2b.Equals(&op3)");
        check!(!Operator::equals(op3, op1a as *const Operator), c"!op3.Equals(&op1a)");
        check!(!Operator::equals(op3, op1b as *const Operator), c"!op3.Equals(&op1b)");
        check!(!Operator::equals(op3, op2a as *const Operator), c"!op3.Equals(&op2a)");
        check!(!Operator::equals(op3, op2b as *const Operator), c"!op3.Equals(&op2b)");
    }
}

pub static OPERATOR_TEST_TEST_OPERATOR1INT_EQUALS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_operator_test_test_operator1int_equals_test_test_info() {
    *OPERATOR_TEST_TEST_OPERATOR1INT_EQUALS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOperatorTestTestOperator1intEqualsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestOperator1int_Equals".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    107,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                107,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                107,
            ),
            UniquePtrOperatorTestTestOperator1intEqualsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OperatorTestTestOperator1intEqualsTest>>(TestFactoryImplVtable::<OperatorTestTestOperator1intEqualsTest>::new_operator_test_test_operator1int_equals_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OperatorTestTestOperator1intEqualsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const OPERATOR_TEST_TEST_OPERATOR1INT_EQUALS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTestTestOperator1intEqualsTestVtable {
    pub destroy: unsafe fn(*mut OperatorTestTestOperator1intEqualsTest),
    pub delete: unsafe fn(*mut OperatorTestTestOperator1intEqualsTest),
    pub set_up: unsafe fn(*mut OperatorTestTestOperator1intEqualsTest),
    pub tear_down: unsafe fn(*mut OperatorTestTestOperator1intEqualsTest),
    pub test_body: unsafe fn(*mut OperatorTestTestOperator1intEqualsTest),
    pub setup: unsafe fn(*mut OperatorTestTestOperator1intEqualsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OPERATOR_TEST_TEST_OPERATOR1INT_EQUALS_TEST_VTABLE: rt::Const<(
    rt::VTable<OperatorTestTestOperator1intEqualsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OperatorTestTestOperator1intEqualsTestVtable {
        destroy: OperatorTestTestOperator1intEqualsTest::destroy,
        delete: |p0| unsafe {
            OperatorTestTestOperator1intEqualsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OperatorTestTestOperator1intEqualsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTestTestOperator1intPrintTest {
    pub base: Test,
}

impl OperatorTestTestOperator1intPrintTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            Operator1<i32>,
            op1 = <Operator1<i32>>::construct_i32(
                12,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Op1Test".as_ptr(),
                0,
                0,
                0,
                1,
                0,
                0,
                0
            )
        );
        check_eq!(
            0,
            strcmp(c"Op1Test[0]".as_ptr(), rt::scoped(operator_to_string(op1 as *mut Operator)).0.get()),
            c"0 == strcmp(\"Op1Test[0]\", OperatorToString(&op1).get())"
        );
        rt::local!(
            Operator1<i32>,
            op2 = <Operator1<i32>>::construct_i32(
                12,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Op1Test".as_ptr(),
                0,
                0,
                0,
                1,
                0,
                0,
                66666666
            )
        );
        check_eq!(
            0,
            strcmp(c"Op1Test[66666666]".as_ptr(), rt::scoped(operator_to_string(op2 as *mut Operator)).0.get()),
            c"0 == strcmp(\"Op1Test[66666666]\", OperatorToString(&op2).get())"
        );
        rt::local!(
            Operator1<i32>,
            op3 = <Operator1<i32>>::construct_i32(
                12,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"FooBar".as_ptr(),
                0,
                0,
                0,
                1,
                0,
                0,
                2347
            )
        );
        check_eq!(
            0,
            strcmp(c"FooBar[2347]".as_ptr(), rt::scoped(operator_to_string(op3 as *mut Operator)).0.get()),
            c"0 == strcmp(\"FooBar[2347]\", OperatorToString(&op3).get())"
        );
        rt::local!(
            Operator1<i32>,
            op4 = <Operator1<i32>>::construct_i32(
                12,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"BarFoo".as_ptr(),
                0,
                0,
                0,
                1,
                0,
                0,
                -879
            )
        );
        check_eq!(
            0,
            strcmp(c"BarFoo[-879]".as_ptr(), rt::scoped(operator_to_string(op4 as *mut Operator)).0.get()),
            c"0 == strcmp(\"BarFoo[-879]\", OperatorToString(&op4).get())"
        );
    }
}

pub static OPERATOR_TEST_TEST_OPERATOR1INT_PRINT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_operator_test_test_operator1int_print_test_test_info() {
    *OPERATOR_TEST_TEST_OPERATOR1INT_PRINT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOperatorTestTestOperator1intPrintTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestOperator1int_Print".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    147,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                147,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                147,
            ),
            UniquePtrOperatorTestTestOperator1intPrintTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OperatorTestTestOperator1intPrintTest>>(TestFactoryImplVtable::<OperatorTestTestOperator1intPrintTest>::new_operator_test_test_operator1int_print_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OperatorTestTestOperator1intPrintTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const OPERATOR_TEST_TEST_OPERATOR1INT_PRINT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTestTestOperator1intPrintTestVtable {
    pub destroy: unsafe fn(*mut OperatorTestTestOperator1intPrintTest),
    pub delete: unsafe fn(*mut OperatorTestTestOperator1intPrintTest),
    pub set_up: unsafe fn(*mut OperatorTestTestOperator1intPrintTest),
    pub tear_down: unsafe fn(*mut OperatorTestTestOperator1intPrintTest),
    pub test_body: unsafe fn(*mut OperatorTestTestOperator1intPrintTest),
    pub setup: unsafe fn(*mut OperatorTestTestOperator1intPrintTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OPERATOR_TEST_TEST_OPERATOR1INT_PRINT_TEST_VTABLE: rt::Const<(
    rt::VTable<OperatorTestTestOperator1intPrintTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OperatorTestTestOperator1intPrintTestVtable {
        destroy: OperatorTestTestOperator1intPrintTest::destroy,
        delete: |p0| unsafe {
            OperatorTestTestOperator1intPrintTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OperatorTestTestOperator1intPrintTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTestTestOperator1doubleHashTest {
    pub base: Test,
}

impl OperatorTestTestOperator1doubleHashTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            op1a = Operator1F64::construct_f64(
                23,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Wolfie".as_ptr(),
                0,
                0,
                0,
                0,
                0,
                0,
                11.77
            )
        );
        rt::local!(
            op1b = Operator1F64::construct_f64(
                23,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Foldable),
                c"Doggie".as_ptr(),
                2,
                0,
                0,
                2,
                0,
                0,
                11.77
            )
        );
        check!(
            Operator1F64::hash_code_f64(op1a) == Operator1F64::hash_code_f64(op1b),
            c"op1a.HashCode() == op1b.HashCode()"
        );
        rt::local!(
            op2a = Operator1F64::construct_f64(
                24,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Arfie".as_ptr(),
                0,
                0,
                0,
                0,
                0,
                0,
                -6.7
            )
        );
        rt::local!(
            op2b = Operator1F64::construct_f64(
                24,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Arfie".as_ptr(),
                0,
                0,
                0,
                0,
                0,
                0,
                -6.8
            )
        );
        check!(
            Operator1F64::hash_code_f64(op1a) != Operator1F64::hash_code_f64(op2a),
            c"op1a.HashCode() != op2a.HashCode()"
        );
        check!(
            Operator1F64::hash_code_f64(op2a) != Operator1F64::hash_code_f64(op2b),
            c"op2a.HashCode() != op2b.HashCode()"
        );
    }
}

pub static OPERATOR_TEST_TEST_OPERATOR1DOUBLE_HASH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_operator_test_test_operator1double_hash_test_test_info() {
    *OPERATOR_TEST_TEST_OPERATOR1DOUBLE_HASH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOperatorTestTestOperator1doubleHashTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestOperator1double_Hash".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    161,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                161,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                161,
            ),
            UniquePtrOperatorTestTestOperator1doubleHashTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OperatorTestTestOperator1doubleHashTest>>(TestFactoryImplVtable::<OperatorTestTestOperator1doubleHashTest>::new_operator_test_test_operator1double_hash_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OperatorTestTestOperator1doubleHashTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const OPERATOR_TEST_TEST_OPERATOR1DOUBLE_HASH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTestTestOperator1doubleHashTestVtable {
    pub destroy: unsafe fn(*mut OperatorTestTestOperator1doubleHashTest),
    pub delete: unsafe fn(*mut OperatorTestTestOperator1doubleHashTest),
    pub set_up: unsafe fn(*mut OperatorTestTestOperator1doubleHashTest),
    pub tear_down: unsafe fn(*mut OperatorTestTestOperator1doubleHashTest),
    pub test_body: unsafe fn(*mut OperatorTestTestOperator1doubleHashTest),
    pub setup: unsafe fn(*mut OperatorTestTestOperator1doubleHashTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OPERATOR_TEST_TEST_OPERATOR1DOUBLE_HASH_TEST_VTABLE: rt::Const<(
    rt::VTable<OperatorTestTestOperator1doubleHashTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OperatorTestTestOperator1doubleHashTestVtable {
        destroy: OperatorTestTestOperator1doubleHashTest::destroy,
        delete: |p0| unsafe {
            OperatorTestTestOperator1doubleHashTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OperatorTestTestOperator1doubleHashTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTestTestOperator1doublePrintTest {
    pub base: Test,
}

impl OperatorTestTestOperator1doublePrintTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            op1a = Operator1F64::construct_f64(
                23,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Canary".as_ptr(),
                0,
                0,
                0,
                0,
                0,
                0,
                0.5
            )
        );
        rt::local!(
            op1b = Operator1F64::construct_f64(
                23,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Foldable),
                c"Finch".as_ptr(),
                2,
                0,
                0,
                2,
                0,
                0,
                -1.5
            )
        );
        check_eq!(
            0,
            strcmp(c"Canary[0.5]".as_ptr(), rt::scoped(operator_to_string(op1a as *mut Operator)).0.get()),
            c"0 == strcmp(\"Canary[0.5]\", OperatorToString(&op1a).get())"
        );
        check_eq!(
            0,
            strcmp(c"Finch[-1.5]".as_ptr(), rt::scoped(operator_to_string(op1b as *mut Operator)).0.get()),
            c"0 == strcmp(\"Finch[-1.5]\", OperatorToString(&op1b).get())"
        );
    }
}

pub static OPERATOR_TEST_TEST_OPERATOR1DOUBLE_PRINT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_operator_test_test_operator1double_print_test_test_info() {
    *OPERATOR_TEST_TEST_OPERATOR1DOUBLE_PRINT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOperatorTestTestOperator1doublePrintTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestOperator1doublePrint".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    174,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                174,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                174,
            ),
            UniquePtrOperatorTestTestOperator1doublePrintTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OperatorTestTestOperator1doublePrintTest>>(TestFactoryImplVtable::<OperatorTestTestOperator1doublePrintTest>::new_operator_test_test_operator1double_print_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OperatorTestTestOperator1doublePrintTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const OPERATOR_TEST_TEST_OPERATOR1DOUBLE_PRINT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTestTestOperator1doublePrintTestVtable {
    pub destroy: unsafe fn(*mut OperatorTestTestOperator1doublePrintTest),
    pub delete: unsafe fn(*mut OperatorTestTestOperator1doublePrintTest),
    pub set_up: unsafe fn(*mut OperatorTestTestOperator1doublePrintTest),
    pub tear_down: unsafe fn(*mut OperatorTestTestOperator1doublePrintTest),
    pub test_body: unsafe fn(*mut OperatorTestTestOperator1doublePrintTest),
    pub setup: unsafe fn(*mut OperatorTestTestOperator1doublePrintTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OPERATOR_TEST_TEST_OPERATOR1DOUBLE_PRINT_TEST_VTABLE: rt::Const<(
    rt::VTable<OperatorTestTestOperator1doublePrintTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OperatorTestTestOperator1doublePrintTestVtable {
        destroy: OperatorTestTestOperator1doublePrintTest::destroy,
        delete: |p0| unsafe {
            OperatorTestTestOperator1doublePrintTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OperatorTestTestOperator1doublePrintTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTestTestOperator1doubleEqualsTest {
    pub base: Test,
}

impl OperatorTestTestOperator1doubleEqualsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            op1a = Operator1F64::construct_f64(
                23,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Scratchy".as_ptr(),
                0,
                0,
                0,
                0,
                0,
                0,
                11.77
            )
        );
        rt::local!(
            op1b = Operator1F64::construct_f64(
                23,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Foldable),
                c"Scratchy".as_ptr(),
                2,
                0,
                0,
                2,
                0,
                0,
                11.77
            )
        );
        check!(Operator1F64::equals_f64(op1a, op1a as *const Operator), c"op1a.Equals(&op1a)");
        check!(Operator1F64::equals_f64(op1a, op1b as *const Operator), c"op1a.Equals(&op1b)");
        check!(Operator1F64::equals_f64(op1b, op1a as *const Operator), c"op1b.Equals(&op1a)");
        check!(Operator1F64::equals_f64(op1b, op1b as *const Operator), c"op1b.Equals(&op1b)");
        rt::local!(
            op2a = Operator1F64::construct_f64(
                24,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Im".as_ptr(),
                0,
                0,
                0,
                0,
                0,
                0,
                3.1
            )
        );
        rt::local!(
            op2b = Operator1F64::construct_f64(
                24,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Im".as_ptr(),
                0,
                0,
                0,
                0,
                0,
                0,
                3.2
            )
        );
        check!(Operator1F64::equals_f64(op2a, op2a as *const Operator), c"op2a.Equals(&op2a)");
        check!(!Operator1F64::equals_f64(op2a, op2b as *const Operator), c"!op2a.Equals(&op2b)");
        check!(!Operator1F64::equals_f64(op2b, op2a as *const Operator), c"!op2b.Equals(&op2a)");
        check!(Operator1F64::equals_f64(op2b, op2b as *const Operator), c"op2b.Equals(&op2b)");
        check!(!Operator1F64::equals_f64(op1a, op2a as *const Operator), c"!op1a.Equals(&op2a)");
        check!(!Operator1F64::equals_f64(op1a, op2b as *const Operator), c"!op1a.Equals(&op2b)");
        check!(!Operator1F64::equals_f64(op1b, op2a as *const Operator), c"!op1b.Equals(&op2a)");
        check!(!Operator1F64::equals_f64(op1b, op2b as *const Operator), c"!op1b.Equals(&op2b)");
        check!(!Operator1F64::equals_f64(op2a, op1a as *const Operator), c"!op2a.Equals(&op1a)");
        check!(!Operator1F64::equals_f64(op2a, op1b as *const Operator), c"!op2a.Equals(&op1b)");
        check!(!Operator1F64::equals_f64(op2b, op1a as *const Operator), c"!op2b.Equals(&op1a)");
        check!(!Operator1F64::equals_f64(op2b, op1b as *const Operator), c"!op2b.Equals(&op1b)");
        rt::local!(
            op3 = Operator1F64::construct_f64(
                25,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Weepy".as_ptr(),
                0,
                0,
                0,
                0,
                0,
                0,
                1.1
            )
        );
        check!(!Operator1F64::equals_f64(op1a, op3 as *const Operator), c"!op1a.Equals(&op3)");
        check!(!Operator1F64::equals_f64(op1b, op3 as *const Operator), c"!op1b.Equals(&op3)");
        check!(!Operator1F64::equals_f64(op2a, op3 as *const Operator), c"!op2a.Equals(&op3)");
        check!(!Operator1F64::equals_f64(op2b, op3 as *const Operator), c"!op2b.Equals(&op3)");
        check!(!Operator1F64::equals_f64(op3, op1a as *const Operator), c"!op3.Equals(&op1a)");
        check!(!Operator1F64::equals_f64(op3, op1b as *const Operator), c"!op3.Equals(&op1b)");
        check!(!Operator1F64::equals_f64(op3, op2a as *const Operator), c"!op3.Equals(&op2a)");
        check!(!Operator1F64::equals_f64(op3, op2b as *const Operator), c"!op3.Equals(&op2b)");
        rt::local!(
            op4a = Operator1F64::construct_f64(
                24,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Bashful".as_ptr(),
                0,
                0,
                0,
                0,
                0,
                0,
                1.0
            )
        );
        rt::local!(
            op4b = Operator1F64::construct_f64(
                24,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Bashful".as_ptr(),
                0,
                0,
                0,
                0,
                0,
                0,
                1.0
            )
        );
        check!(Operator1F64::equals_f64(op4a, op4a as *const Operator), c"op4a.Equals(&op4a)");
        check!(Operator1F64::equals_f64(op4a, op4b as *const Operator), c"op4a.Equals(&op4b)");
        check!(Operator1F64::equals_f64(op4b, op4a as *const Operator), c"op4b.Equals(&op4a)");
        check!(Operator1F64::equals_f64(op4b, op4b as *const Operator), c"op4b.Equals(&op4b)");
        check!(!Operator1F64::equals_f64(op3, op4a as *const Operator), c"!op3.Equals(&op4a)");
        check!(!Operator1F64::equals_f64(op3, op4b as *const Operator), c"!op3.Equals(&op4b)");
        check!(!Operator1F64::equals_f64(op3, op4a as *const Operator), c"!op3.Equals(&op4a)");
        check!(!Operator1F64::equals_f64(op3, op4b as *const Operator), c"!op3.Equals(&op4b)");
    }
}

pub static OPERATOR_TEST_TEST_OPERATOR1DOUBLE_EQUALS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_operator_test_test_operator1double_equals_test_test_info() {
    *OPERATOR_TEST_TEST_OPERATOR1DOUBLE_EQUALS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOperatorTestTestOperator1doubleEqualsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestOperator1double_Equals".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    182,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                182,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                182,
            ),
            UniquePtrOperatorTestTestOperator1doubleEqualsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OperatorTestTestOperator1doubleEqualsTest>>(TestFactoryImplVtable::<OperatorTestTestOperator1doubleEqualsTest>::new_operator_test_test_operator1double_equals_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OperatorTestTestOperator1doubleEqualsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const OPERATOR_TEST_TEST_OPERATOR1DOUBLE_EQUALS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTestTestOperator1doubleEqualsTestVtable {
    pub destroy: unsafe fn(*mut OperatorTestTestOperator1doubleEqualsTest),
    pub delete: unsafe fn(*mut OperatorTestTestOperator1doubleEqualsTest),
    pub set_up: unsafe fn(*mut OperatorTestTestOperator1doubleEqualsTest),
    pub tear_down: unsafe fn(*mut OperatorTestTestOperator1doubleEqualsTest),
    pub test_body: unsafe fn(*mut OperatorTestTestOperator1doubleEqualsTest),
    pub setup: unsafe fn(*mut OperatorTestTestOperator1doubleEqualsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OPERATOR_TEST_TEST_OPERATOR1DOUBLE_EQUALS_TEST_VTABLE: rt::Const<(
    rt::VTable<OperatorTestTestOperator1doubleEqualsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OperatorTestTestOperator1doubleEqualsTestVtable {
        destroy: OperatorTestTestOperator1doubleEqualsTest::destroy,
        delete: |p0| unsafe {
            OperatorTestTestOperator1doubleEqualsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OperatorTestTestOperator1doubleEqualsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTestTestOpParameterOperator1doubleTest {
    pub base: Test,
}

impl OperatorTestTestOpParameterOperator1doubleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut values: [f64; 5] = [7777.5, -66.0, 0.0, 11.0, 0.1];
        let mut i: usize = 0;
        while i < arraysize!(values) {
            {
                rt::local!(
                    op = Operator1F64::construct_f64(
                        33,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                        c"Scurvy".as_ptr(),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        *(&raw mut values as *mut f64).add(i)
                    )
                );
                let _cmp = cmp_eq_impl_f64(
                    *(&raw mut values as *mut f64).add(i),
                    *op_parameter::<f64, OpEqualToF64, OpHashF64>(op as *const Operator),
                );
                rt::check!(_cmp, v8_fatal, c"values[i] == OpParameter<double>(&op)");
            }
            i += 1;
        }
    }
}

pub static OPERATOR_TEST_TEST_OP_PARAMETER_OPERATOR1DOUBLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_operator_test_test_op_parameter_operator1double_test_test_info() {
    *OPERATOR_TEST_TEST_OP_PARAMETER_OPERATOR1DOUBLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOperatorTestTestOpParameterOperator1doubleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestOpParameter_Operator1double".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    235,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                235,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                235,
            ),
            UniquePtrOperatorTestTestOpParameterOperator1doubleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OperatorTestTestOpParameterOperator1doubleTest>>(TestFactoryImplVtable::<OperatorTestTestOpParameterOperator1doubleTest>::new_operator_test_test_op_parameter_operator1double_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OperatorTestTestOpParameterOperator1doubleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const OPERATOR_TEST_TEST_OP_PARAMETER_OPERATOR1DOUBLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTestTestOpParameterOperator1doubleTestVtable {
    pub destroy: unsafe fn(*mut OperatorTestTestOpParameterOperator1doubleTest),
    pub delete: unsafe fn(*mut OperatorTestTestOpParameterOperator1doubleTest),
    pub set_up: unsafe fn(*mut OperatorTestTestOpParameterOperator1doubleTest),
    pub tear_down: unsafe fn(*mut OperatorTestTestOpParameterOperator1doubleTest),
    pub test_body: unsafe fn(*mut OperatorTestTestOpParameterOperator1doubleTest),
    pub setup: unsafe fn(*mut OperatorTestTestOpParameterOperator1doubleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OPERATOR_TEST_TEST_OP_PARAMETER_OPERATOR1DOUBLE_TEST_VTABLE: rt::Const<(
    rt::VTable<OperatorTestTestOpParameterOperator1doubleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OperatorTestTestOpParameterOperator1doubleTestVtable {
        destroy: OperatorTestTestOpParameterOperator1doubleTest::destroy,
        delete: |p0| unsafe {
            OperatorTestTestOpParameterOperator1doubleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OperatorTestTestOpParameterOperator1doubleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTestTestOpParameterOperator1floatTest {
    pub base: Test,
}

impl OperatorTestTestOpParameterOperator1floatTest {
    pub unsafe fn test_body(this: *mut Self) {
        // thanks C++.
        let mut values: [f32; 5] = [7777.5f64 as f32, -66.0, 0.0, 11.0, 0.1f64 as f32];
        let mut i: usize = 0;
        while i < arraysize!(values) {
            {
                rt::local!(
                    op = Operator1F32::construct_f32(
                        33,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                        c"Scurvy".as_ptr(),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        *(&raw mut values as *mut f32).add(i)
                    )
                );
                let _cmp = cmp_eq_impl_f32(
                    *(&raw mut values as *mut f32).add(i),
                    *op_parameter::<f32, OpEqualToF32, OpHashF32>(op as *const Operator),
                );
                rt::check!(_cmp, v8_fatal, c"values[i] == OpParameter<float>(&op)");
            }
            i += 1;
        }
    }
}

pub static OPERATOR_TEST_TEST_OP_PARAMETER_OPERATOR1FLOAT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_operator_test_test_op_parameter_operator1float_test_test_info() {
    *OPERATOR_TEST_TEST_OP_PARAMETER_OPERATOR1FLOAT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOperatorTestTestOpParameterOperator1floatTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestOpParameter_Operator1float".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    244,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                244,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                244,
            ),
            UniquePtrOperatorTestTestOpParameterOperator1floatTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OperatorTestTestOpParameterOperator1floatTest>>(TestFactoryImplVtable::<OperatorTestTestOpParameterOperator1floatTest>::new_operator_test_test_op_parameter_operator1float_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OperatorTestTestOpParameterOperator1floatTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const OPERATOR_TEST_TEST_OP_PARAMETER_OPERATOR1FLOAT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTestTestOpParameterOperator1floatTestVtable {
    pub destroy: unsafe fn(*mut OperatorTestTestOpParameterOperator1floatTest),
    pub delete: unsafe fn(*mut OperatorTestTestOpParameterOperator1floatTest),
    pub set_up: unsafe fn(*mut OperatorTestTestOpParameterOperator1floatTest),
    pub tear_down: unsafe fn(*mut OperatorTestTestOpParameterOperator1floatTest),
    pub test_body: unsafe fn(*mut OperatorTestTestOpParameterOperator1floatTest),
    pub setup: unsafe fn(*mut OperatorTestTestOpParameterOperator1floatTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OPERATOR_TEST_TEST_OP_PARAMETER_OPERATOR1FLOAT_TEST_VTABLE: rt::Const<(
    rt::VTable<OperatorTestTestOpParameterOperator1floatTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OperatorTestTestOpParameterOperator1floatTestVtable {
        destroy: OperatorTestTestOpParameterOperator1floatTest::destroy,
        delete: |p0| unsafe {
            OperatorTestTestOpParameterOperator1floatTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OperatorTestTestOpParameterOperator1floatTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTestTestOpParameterOperator1intTest {
    pub base: Test,
}

impl OperatorTestTestOpParameterOperator1intTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut values: [i32; 6] = [7777, -66, 0, 11, 1, 0x666AFF];
        let mut i: usize = 0;
        while i < arraysize!(values) {
            {
                rt::local!(
                    Operator1<i32>,
                    op = <Operator1<i32>>::construct_i32(
                        33,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                        c"Scurvy".as_ptr(),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        *(&raw mut values as *mut i32).add(i)
                    )
                );
                check_eq!(
                    *(&raw mut values as *mut i32).add(i),
                    *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(op as *const Operator),
                    c"values[i] == OpParameter<int>(&op)"
                );
            }
            i += 1;
        }
    }
}

pub static OPERATOR_TEST_TEST_OP_PARAMETER_OPERATOR1INT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_operator_test_test_op_parameter_operator1int_test_test_info() {
    *OPERATOR_TEST_TEST_OP_PARAMETER_OPERATOR1INT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOperatorTestTestOpParameterOperator1intTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestOpParameter_Operator1int".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    256,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                256,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                256,
            ),
            UniquePtrOperatorTestTestOpParameterOperator1intTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OperatorTestTestOpParameterOperator1intTest>>(TestFactoryImplVtable::<OperatorTestTestOpParameterOperator1intTest>::new_operator_test_test_op_parameter_operator1int_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OperatorTestTestOpParameterOperator1intTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const OPERATOR_TEST_TEST_OP_PARAMETER_OPERATOR1INT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTestTestOpParameterOperator1intTestVtable {
    pub destroy: unsafe fn(*mut OperatorTestTestOpParameterOperator1intTest),
    pub delete: unsafe fn(*mut OperatorTestTestOpParameterOperator1intTest),
    pub set_up: unsafe fn(*mut OperatorTestTestOpParameterOperator1intTest),
    pub tear_down: unsafe fn(*mut OperatorTestTestOpParameterOperator1intTest),
    pub test_body: unsafe fn(*mut OperatorTestTestOpParameterOperator1intTest),
    pub setup: unsafe fn(*mut OperatorTestTestOpParameterOperator1intTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OPERATOR_TEST_TEST_OP_PARAMETER_OPERATOR1INT_TEST_VTABLE: rt::Const<(
    rt::VTable<OperatorTestTestOpParameterOperator1intTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OperatorTestTestOpParameterOperator1intTestVtable {
        destroy: OperatorTestTestOpParameterOperator1intTest::destroy,
        delete: |p0| unsafe {
            OperatorTestTestOpParameterOperator1intTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OperatorTestTestOpParameterOperator1intTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTestOperatorCountsOrderTest {
    pub base: Test,
}

impl OperatorTestOperatorCountsOrderTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            op = Operator::construct(
                29,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Flashy".as_ptr(),
                11,
                22,
                33,
                44,
                55,
                66
            )
        );
        check_eq!(11, Operator::value_input_count(op), c"11 == op.ValueInputCount()");
        check_eq!(22, Operator::effect_input_count(op), c"22 == op.EffectInputCount()");
        check_eq!(33, Operator::control_input_count(op), c"33 == op.ControlInputCount()");
        check_eq!(44, Operator::value_output_count(op), c"44 == op.ValueOutputCount()");
        check_eq!(55, Operator::effect_output_count(op), c"55 == op.EffectOutputCount()");
        check_eq!(66, Operator::control_output_count(op), c"66 == op.ControlOutputCount()");
    }
}

pub static OPERATOR_TEST_OPERATOR_COUNTS_ORDER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_operator_test_operator_counts_order_test_test_info() {
    *OPERATOR_TEST_OPERATOR_COUNTS_ORDER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOperatorTestOperatorCountsOrderTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Operator_CountsOrder".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    265,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                265,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".as_ptr(),
                265,
            ),
            UniquePtrOperatorTestOperatorCountsOrderTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OperatorTestOperatorCountsOrderTest>>(TestFactoryImplVtable::<OperatorTestOperatorCountsOrderTest>::new_operator_test_operator_counts_order_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OperatorTestOperatorCountsOrderTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const OPERATOR_TEST_OPERATOR_COUNTS_ORDER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTestOperatorCountsOrderTestVtable {
    pub destroy: unsafe fn(*mut OperatorTestOperatorCountsOrderTest),
    pub delete: unsafe fn(*mut OperatorTestOperatorCountsOrderTest),
    pub set_up: unsafe fn(*mut OperatorTestOperatorCountsOrderTest),
    pub tear_down: unsafe fn(*mut OperatorTestOperatorCountsOrderTest),
    pub test_body: unsafe fn(*mut OperatorTestOperatorCountsOrderTest),
    pub setup: unsafe fn(*mut OperatorTestOperatorCountsOrderTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OPERATOR_TEST_OPERATOR_COUNTS_ORDER_TEST_VTABLE: rt::Const<(
    rt::VTable<OperatorTestOperatorCountsOrderTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OperatorTestOperatorCountsOrderTestVtable {
        destroy: OperatorTestOperatorCountsOrderTest::destroy,
        delete: |p0| unsafe {
            OperatorTestOperatorCountsOrderTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OperatorTestOperatorCountsOrderTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
