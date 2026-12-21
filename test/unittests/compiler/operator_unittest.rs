// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/operator-unittest.cc

use std::ptr;
use crate::imports::strcmp;
use crate::lib::memory::{
    DefaultDeleteArray, UniquePtrArray, UniquePtrOperatorTestOperatorCountsOrderTest,
    UniquePtrOperatorTestTestOpParameterOperator1doubleTest, UniquePtrOperatorTestTestOpParameterOperator1floatTest,
    UniquePtrOperatorTestTestOpParameterOperator1intTest, UniquePtrOperatorTestTestOperator1doubleEqualsTest,
    UniquePtrOperatorTestTestOperator1doubleHashTest, UniquePtrOperatorTestTestOperator1doublePrintTest,
    UniquePtrOperatorTestTestOperator1intEqualsTest, UniquePtrOperatorTestTestOperator1intHashTest,
    UniquePtrOperatorTestTestOperator1intPrintTest, UniquePtrOperatorTestTestOperatorEqualsTest,
    UniquePtrOperatorTestTestOperatorHashTest, UniquePtrOperatorTestTestOperatorMnemonicTest,
    UniquePtrOperatorTestTestOperatorPrintTest, allocator, make_unique,
};
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_eq};
use crate::src::base::macros::arraysize;
use crate::src::compiler::operator::{
    OpEqualTo, OpEqualToF32, OpEqualToF64, OpHash, OpHashF32, OpHashF64, Operator, Operator1, OperatorProperty,
    op_parameter, print_operator,
};
use crate::src::utils::allocation::str_dup;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl, get_type_id_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTestTestOperatorMnemonicTest {
    pub base: Test,
}

rt::derives!(OperatorTestTestOperatorMnemonicTest, base: Test);

impl OperatorTestTestOperatorMnemonicTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            op1 = Operator::construct(
                10,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"ThisOne".p(),
                0,
                0,
                0,
                0,
                0,
                0
            )
        );
        check_eq!(0, strcmp(op1.mnemonic().raw(), c"ThisOne".as_ptr()), c"0 == strcmp(op1.mnemonic(), \"ThisOne\")");
        rt::local!(
            op2 = Operator::construct(
                11,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"ThatOne".p(),
                0,
                0,
                0,
                0,
                0,
                0
            )
        );
        check_eq!(0, strcmp(op2.mnemonic().raw(), c"ThatOne".as_ptr()), c"0 == strcmp(op2.mnemonic(), \"ThatOne\")");
        rt::local!(
            Operator1<i32>,
            op3 = <Operator1<i32>>::construct_i32(
                12,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Mnemonic1".p(),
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
            strcmp(op3.mnemonic().raw(), c"Mnemonic1".as_ptr()),
            c"0 == strcmp(op3.mnemonic(), \"Mnemonic1\")"
        );
        rt::local!(
            op4 = Operator1::<f64, OpEqualToF64, OpHashF64>::construct_f64(
                13,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"TheOther".p(),
                0,
                0,
                0,
                1,
                0,
                0,
                99.9
            )
        );
        check_eq!(0, strcmp(op4.mnemonic().raw(), c"TheOther".as_ptr()), c"0 == strcmp(op4.mnemonic(), \"TheOther\")");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OperatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestOperator_Mnemonic".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/operator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 24)).0), get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/compiler/operator-unittest.cc".p(), 24), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/operator-unittest.cc".p(), 24), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOperatorTestTestOperatorMnemonicTest>(TestFactoryImpl::<OperatorTestTestOperatorMnemonicTest>::new_operator_test_test_operator_mnemonic_test())).0).release().cast())
    };
}

impl OperatorTestTestOperatorMnemonicTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OPERATOR_TEST_TEST_OPERATOR_MNEMONIC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: OperatorTestTestOperatorMnemonicTestVtable {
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
pub struct OperatorTestTestOperatorHashTest {
    pub base: Test,
}

rt::derives!(OperatorTestTestOperatorHashTest, base: Test);

impl OperatorTestTestOperatorHashTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            op1 = Operator::construct(
                17,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Another".p(),
                0,
                0,
                0,
                0,
                0,
                0
            )
        );
        check_eq!(17, op1.hash_code() as i32, c"17 == static_cast<int>(op1.HashCode())");
        rt::local!(
            op2 = Operator::construct(
                18,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Falsch".p(),
                0,
                0,
                0,
                0,
                0,
                0
            )
        );
        check_eq!(18, op2.hash_code() as i32, c"18 == static_cast<int>(op2.HashCode())");
    }
}

pub static OPERATOR_TEST_TEST_OPERATOR_HASH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_operator_test_test_operator_hash_test_test_info() {
    *OPERATOR_TEST_TEST_OPERATOR_HASH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"OperatorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TestOperator_Hash".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/operator-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    38,
                ))
                .0,
            ),
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".p(),
                38,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".p(),
                38,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrOperatorTestTestOperatorHashTest>(
                    TestFactoryImpl::<OperatorTestTestOperatorHashTest>::new_operator_test_test_operator_hash_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl OperatorTestTestOperatorHashTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OPERATOR_TEST_TEST_OPERATOR_HASH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: OperatorTestTestOperatorHashTestVtable {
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
pub struct OperatorTestTestOperatorEqualsTest {
    pub base: Test,
}

rt::derives!(OperatorTestTestOperatorEqualsTest, base: Test);

impl OperatorTestTestOperatorEqualsTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            op1a = Operator::construct(
                19,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Another1".p(),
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
                c"Another2".p(),
                2,
                0,
                0,
                2,
                0,
                0
            )
        );
        check!(op1a.equals(op1a), c"op1a.Equals(&op1a)");
        check!(op1a.equals(op1b), c"op1a.Equals(&op1b)");
        check!(op1b.equals(op1a), c"op1b.Equals(&op1a)");
        check!(op1b.equals(op1b), c"op1b.Equals(&op1b)");
        rt::local!(
            op2a = Operator::construct(
                20,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Falsch1".p(),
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
                c"Falsch2".p(),
                1,
                0,
                0,
                1,
                0,
                0
            )
        );
        check!(op2a.equals(op2a), c"op2a.Equals(&op2a)");
        check!(op2a.equals(op2b), c"op2a.Equals(&op2b)");
        check!(op2b.equals(op2a), c"op2b.Equals(&op2a)");
        check!(op2b.equals(op2b), c"op2b.Equals(&op2b)");
        check!(!op1a.equals(op2a), c"!op1a.Equals(&op2a)");
        check!(!op1a.equals(op2b), c"!op1a.Equals(&op2b)");
        check!(!op1b.equals(op2a), c"!op1b.Equals(&op2a)");
        check!(!op1b.equals(op2b), c"!op1b.Equals(&op2b)");
        check!(!op2a.equals(op1a), c"!op2a.Equals(&op1a)");
        check!(!op2a.equals(op1b), c"!op2a.Equals(&op1b)");
        check!(!op2b.equals(op1a), c"!op2b.Equals(&op1a)");
        check!(!op2b.equals(op1b), c"!op2b.Equals(&op1b)");
    }
}

pub static OPERATOR_TEST_TEST_OPERATOR_EQUALS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_operator_test_test_operator_equals_test_test_info() {
    *OPERATOR_TEST_TEST_OPERATOR_EQUALS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"OperatorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TestOperator_Equals".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/operator-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    46,
                ))
                .0,
            ),
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".p(),
                46,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".p(),
                46,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrOperatorTestTestOperatorEqualsTest>(
                    TestFactoryImpl::<OperatorTestTestOperatorEqualsTest>::new_operator_test_test_operator_equals_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl OperatorTestTestOperatorEqualsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OPERATOR_TEST_TEST_OPERATOR_EQUALS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: OperatorTestTestOperatorEqualsTestVtable {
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

pub unsafe fn operator_to_string(op: Ptr<Operator>) -> UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8> {
    rt::object!(os = ostringstream::construct());
    print_operator(os.cast(), op);
    rt::object!(string, t = os.str());
    UniquePtrArray::with_ptr(str_dup(t.c_str()))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorTestTestOperatorPrintTest {
    pub base: Test,
}

rt::derives!(OperatorTestTestOperatorPrintTest, base: Test);

impl OperatorTestTestOperatorPrintTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            op1a = Operator::construct(
                19,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Another1".p(),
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
                c"Another2".p(),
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
            strcmp(c"Another1".as_ptr(), rt::scoped(operator_to_string(op1a)).0.get().raw()),
            c"0 == strcmp(\"Another1\", OperatorToString(&op1a).get())"
        );
        check_eq!(
            0,
            strcmp(c"Another2".as_ptr(), rt::scoped(operator_to_string(op1b)).0.get().raw()),
            c"0 == strcmp(\"Another2\", OperatorToString(&op1b).get())"
        );
        rt::local!(
            op2a = Operator::construct(
                20,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Flog1".p(),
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
                c"Flog2".p(),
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
            strcmp(c"Flog1".as_ptr(), rt::scoped(operator_to_string(op2a)).0.get().raw()),
            c"0 == strcmp(\"Flog1\", OperatorToString(&op2a).get())"
        );
        check_eq!(
            0,
            strcmp(c"Flog2".as_ptr(), rt::scoped(operator_to_string(op2b)).0.get().raw()),
            c"0 == strcmp(\"Flog2\", OperatorToString(&op2b).get())"
        );
    }
}

pub static OPERATOR_TEST_TEST_OPERATOR_PRINT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_operator_test_test_operator_print_test_test_info() {
    *OPERATOR_TEST_TEST_OPERATOR_PRINT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"OperatorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TestOperator_Print".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/operator-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    80,
                ))
                .0,
            ),
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".p(),
                80,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/operator-unittest.cc".p(),
                80,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrOperatorTestTestOperatorPrintTest>(
                    TestFactoryImpl::<OperatorTestTestOperatorPrintTest>::new_operator_test_test_operator_print_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl OperatorTestTestOperatorPrintTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OPERATOR_TEST_TEST_OPERATOR_PRINT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: OperatorTestTestOperatorPrintTestVtable {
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
pub struct OperatorTestTestOperator1intHashTest {
    pub base: Test,
}

rt::derives!(OperatorTestTestOperator1intHashTest, base: Test);

impl OperatorTestTestOperator1intHashTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            Operator1<i32>,
            op1a = <Operator1<i32>>::construct_i32(
                23,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Wolfie".p(),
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
                c"Doggie".p(),
                2,
                0,
                0,
                2,
                0,
                0,
                11
            )
        );
        check!(op1a.hash_code_i32() == op1b.hash_code_i32(), c"op1a.HashCode() == op1b.HashCode()");
        rt::local!(
            Operator1<i32>,
            op2a = <Operator1<i32>>::construct_i32(
                24,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Arfie".p(),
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
                c"Arfie".p(),
                0,
                0,
                0,
                0,
                0,
                0,
                4
            )
        );
        check!(op1a.hash_code_i32() != op2a.hash_code_i32(), c"op1a.HashCode() != op2a.HashCode()");
        check!(op2a.hash_code_i32() != op2b.hash_code_i32(), c"op2a.HashCode() != op2b.HashCode()");
    }
}

pub static OPERATOR_TEST_TEST_OPERATOR1INT_HASH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_operator_test_test_operator1int_hash_test_test_info() {
    *OPERATOR_TEST_TEST_OPERATOR1INT_HASH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OperatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestOperator1int_Hash".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/operator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 94)).0), get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/compiler/operator-unittest.cc".p(), 94), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/operator-unittest.cc".p(), 94), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOperatorTestTestOperator1intHashTest>(TestFactoryImpl::<OperatorTestTestOperator1intHashTest>::new_operator_test_test_operator1int_hash_test())).0).release().cast())
    };
}

impl OperatorTestTestOperator1intHashTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OPERATOR_TEST_TEST_OPERATOR1INT_HASH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: OperatorTestTestOperator1intHashTestVtable {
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
pub struct OperatorTestTestOperator1intEqualsTest {
    pub base: Test,
}

rt::derives!(OperatorTestTestOperator1intEqualsTest, base: Test);

impl OperatorTestTestOperator1intEqualsTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            Operator1<i32>,
            op1a = <Operator1<i32>>::construct_i32(
                23,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Scratchy".p(),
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
                c"Scratchy".p(),
                2,
                0,
                0,
                2,
                0,
                0,
                11
            )
        );
        check!(op1a.equals(op1a.cast()), c"op1a.Equals(&op1a)");
        check!(op1a.equals(op1b.cast()), c"op1a.Equals(&op1b)");
        check!(op1b.equals(op1a.cast()), c"op1b.Equals(&op1a)");
        check!(op1b.equals(op1b.cast()), c"op1b.Equals(&op1b)");
        rt::local!(
            Operator1<i32>,
            op2a = <Operator1<i32>>::construct_i32(
                24,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Im".p(),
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
                c"Im".p(),
                0,
                0,
                0,
                0,
                0,
                0,
                4
            )
        );
        check!(op2a.equals(op2a.cast()), c"op2a.Equals(&op2a)");
        check!(!op2a.equals(op2b.cast()), c"!op2a.Equals(&op2b)");
        check!(!op2b.equals(op2a.cast()), c"!op2b.Equals(&op2a)");
        check!(op2b.equals(op2b.cast()), c"op2b.Equals(&op2b)");
        check!(!op1a.equals(op2a.cast()), c"!op1a.Equals(&op2a)");
        check!(!op1a.equals(op2b.cast()), c"!op1a.Equals(&op2b)");
        check!(!op1b.equals(op2a.cast()), c"!op1b.Equals(&op2a)");
        check!(!op1b.equals(op2b.cast()), c"!op1b.Equals(&op2b)");
        check!(!op2a.equals(op1a.cast()), c"!op2a.Equals(&op1a)");
        check!(!op2a.equals(op1b.cast()), c"!op2a.Equals(&op1b)");
        check!(!op2b.equals(op1a.cast()), c"!op2b.Equals(&op1a)");
        check!(!op2b.equals(op1b.cast()), c"!op2b.Equals(&op1b)");
        rt::local!(
            op3 = Operator::construct(
                25,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Weepy".p(),
                0,
                0,
                0,
                0,
                0,
                0
            )
        );
        check!(!op1a.equals(op3), c"!op1a.Equals(&op3)");
        check!(!op1b.equals(op3), c"!op1b.Equals(&op3)");
        check!(!op2a.equals(op3), c"!op2a.Equals(&op3)");
        check!(!op2b.equals(op3), c"!op2b.Equals(&op3)");
        check!(!op3.equals(op1a.cast()), c"!op3.Equals(&op1a)");
        check!(!op3.equals(op1b.cast()), c"!op3.Equals(&op1b)");
        check!(!op3.equals(op2a.cast()), c"!op3.Equals(&op2a)");
        check!(!op3.equals(op2b.cast()), c"!op3.Equals(&op2b)");
    }
}

pub static OPERATOR_TEST_TEST_OPERATOR1INT_EQUALS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_operator_test_test_operator1int_equals_test_test_info() {
    *OPERATOR_TEST_TEST_OPERATOR1INT_EQUALS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OperatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestOperator1int_Equals".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/operator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 107)).0), get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/compiler/operator-unittest.cc".p(), 107), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/operator-unittest.cc".p(), 107), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOperatorTestTestOperator1intEqualsTest>(TestFactoryImpl::<OperatorTestTestOperator1intEqualsTest>::new_operator_test_test_operator1int_equals_test())).0).release().cast())
    };
}

impl OperatorTestTestOperator1intEqualsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OPERATOR_TEST_TEST_OPERATOR1INT_EQUALS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: OperatorTestTestOperator1intEqualsTestVtable {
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
pub struct OperatorTestTestOperator1intPrintTest {
    pub base: Test,
}

rt::derives!(OperatorTestTestOperator1intPrintTest, base: Test);

impl OperatorTestTestOperator1intPrintTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            Operator1<i32>,
            op1 = <Operator1<i32>>::construct_i32(
                12,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Op1Test".p(),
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
            strcmp(c"Op1Test[0]".as_ptr(), rt::scoped(operator_to_string(op1.cast())).0.get().raw()),
            c"0 == strcmp(\"Op1Test[0]\", OperatorToString(&op1).get())"
        );
        rt::local!(
            Operator1<i32>,
            op2 = <Operator1<i32>>::construct_i32(
                12,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Op1Test".p(),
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
            strcmp(c"Op1Test[66666666]".as_ptr(), rt::scoped(operator_to_string(op2.cast())).0.get().raw()),
            c"0 == strcmp(\"Op1Test[66666666]\", OperatorToString(&op2).get())"
        );
        rt::local!(
            Operator1<i32>,
            op3 = <Operator1<i32>>::construct_i32(
                12,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"FooBar".p(),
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
            strcmp(c"FooBar[2347]".as_ptr(), rt::scoped(operator_to_string(op3.cast())).0.get().raw()),
            c"0 == strcmp(\"FooBar[2347]\", OperatorToString(&op3).get())"
        );
        rt::local!(
            Operator1<i32>,
            op4 = <Operator1<i32>>::construct_i32(
                12,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"BarFoo".p(),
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
            strcmp(c"BarFoo[-879]".as_ptr(), rt::scoped(operator_to_string(op4.cast())).0.get().raw()),
            c"0 == strcmp(\"BarFoo[-879]\", OperatorToString(&op4).get())"
        );
    }
}

pub static OPERATOR_TEST_TEST_OPERATOR1INT_PRINT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_operator_test_test_operator1int_print_test_test_info() {
    *OPERATOR_TEST_TEST_OPERATOR1INT_PRINT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OperatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestOperator1int_Print".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/operator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 147)).0), get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/compiler/operator-unittest.cc".p(), 147), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/operator-unittest.cc".p(), 147), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOperatorTestTestOperator1intPrintTest>(TestFactoryImpl::<OperatorTestTestOperator1intPrintTest>::new_operator_test_test_operator1int_print_test())).0).release().cast())
    };
}

impl OperatorTestTestOperator1intPrintTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OPERATOR_TEST_TEST_OPERATOR1INT_PRINT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: OperatorTestTestOperator1intPrintTestVtable {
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
pub struct OperatorTestTestOperator1doubleHashTest {
    pub base: Test,
}

rt::derives!(OperatorTestTestOperator1doubleHashTest, base: Test);

impl OperatorTestTestOperator1doubleHashTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            op1a = Operator1::<f64, OpEqualToF64, OpHashF64>::construct_f64(
                23,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Wolfie".p(),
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
            op1b = Operator1::<f64, OpEqualToF64, OpHashF64>::construct_f64(
                23,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Foldable),
                c"Doggie".p(),
                2,
                0,
                0,
                2,
                0,
                0,
                11.77
            )
        );
        check!(op1a.hash_code() == op1b.hash_code(), c"op1a.HashCode() == op1b.HashCode()");
        rt::local!(
            op2a = Operator1::<f64, OpEqualToF64, OpHashF64>::construct_f64(
                24,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Arfie".p(),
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
            op2b = Operator1::<f64, OpEqualToF64, OpHashF64>::construct_f64(
                24,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Arfie".p(),
                0,
                0,
                0,
                0,
                0,
                0,
                -6.8
            )
        );
        check!(op1a.hash_code() != op2a.hash_code(), c"op1a.HashCode() != op2a.HashCode()");
        check!(op2a.hash_code() != op2b.hash_code(), c"op2a.HashCode() != op2b.HashCode()");
    }
}

pub static OPERATOR_TEST_TEST_OPERATOR1DOUBLE_HASH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_operator_test_test_operator1double_hash_test_test_info() {
    *OPERATOR_TEST_TEST_OPERATOR1DOUBLE_HASH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OperatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestOperator1double_Hash".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/operator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 161)).0), get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/compiler/operator-unittest.cc".p(), 161), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/operator-unittest.cc".p(), 161), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOperatorTestTestOperator1doubleHashTest>(TestFactoryImpl::<OperatorTestTestOperator1doubleHashTest>::new_operator_test_test_operator1double_hash_test())).0).release().cast())
    };
}

impl OperatorTestTestOperator1doubleHashTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OPERATOR_TEST_TEST_OPERATOR1DOUBLE_HASH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: OperatorTestTestOperator1doubleHashTestVtable {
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
pub struct OperatorTestTestOperator1doublePrintTest {
    pub base: Test,
}

rt::derives!(OperatorTestTestOperator1doublePrintTest, base: Test);

impl OperatorTestTestOperator1doublePrintTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            op1a = Operator1::<f64, OpEqualToF64, OpHashF64>::construct_f64(
                23,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Canary".p(),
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
            op1b = Operator1::<f64, OpEqualToF64, OpHashF64>::construct_f64(
                23,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Foldable),
                c"Finch".p(),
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
            strcmp(c"Canary[0.5]".as_ptr(), rt::scoped(operator_to_string(op1a.cast())).0.get().raw()),
            c"0 == strcmp(\"Canary[0.5]\", OperatorToString(&op1a).get())"
        );
        check_eq!(
            0,
            strcmp(c"Finch[-1.5]".as_ptr(), rt::scoped(operator_to_string(op1b.cast())).0.get().raw()),
            c"0 == strcmp(\"Finch[-1.5]\", OperatorToString(&op1b).get())"
        );
    }
}

pub static OPERATOR_TEST_TEST_OPERATOR1DOUBLE_PRINT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_operator_test_test_operator1double_print_test_test_info() {
    *OPERATOR_TEST_TEST_OPERATOR1DOUBLE_PRINT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OperatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestOperator1doublePrint".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/operator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 174)).0), get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/compiler/operator-unittest.cc".p(), 174), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/operator-unittest.cc".p(), 174), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOperatorTestTestOperator1doublePrintTest>(TestFactoryImpl::<OperatorTestTestOperator1doublePrintTest>::new_operator_test_test_operator1double_print_test())).0).release().cast())
    };
}

impl OperatorTestTestOperator1doublePrintTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OPERATOR_TEST_TEST_OPERATOR1DOUBLE_PRINT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: OperatorTestTestOperator1doublePrintTestVtable {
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
pub struct OperatorTestTestOperator1doubleEqualsTest {
    pub base: Test,
}

rt::derives!(OperatorTestTestOperator1doubleEqualsTest, base: Test);

impl OperatorTestTestOperator1doubleEqualsTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            op1a = Operator1::<f64, OpEqualToF64, OpHashF64>::construct_f64(
                23,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Scratchy".p(),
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
            op1b = Operator1::<f64, OpEqualToF64, OpHashF64>::construct_f64(
                23,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Foldable),
                c"Scratchy".p(),
                2,
                0,
                0,
                2,
                0,
                0,
                11.77
            )
        );
        check!(op1a.equals(op1a.cast()), c"op1a.Equals(&op1a)");
        check!(op1a.equals(op1b.cast()), c"op1a.Equals(&op1b)");
        check!(op1b.equals(op1a.cast()), c"op1b.Equals(&op1a)");
        check!(op1b.equals(op1b.cast()), c"op1b.Equals(&op1b)");
        rt::local!(
            op2a = Operator1::<f64, OpEqualToF64, OpHashF64>::construct_f64(
                24,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Im".p(),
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
            op2b = Operator1::<f64, OpEqualToF64, OpHashF64>::construct_f64(
                24,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Im".p(),
                0,
                0,
                0,
                0,
                0,
                0,
                3.2
            )
        );
        check!(op2a.equals(op2a.cast()), c"op2a.Equals(&op2a)");
        check!(!op2a.equals(op2b.cast()), c"!op2a.Equals(&op2b)");
        check!(!op2b.equals(op2a.cast()), c"!op2b.Equals(&op2a)");
        check!(op2b.equals(op2b.cast()), c"op2b.Equals(&op2b)");
        check!(!op1a.equals(op2a.cast()), c"!op1a.Equals(&op2a)");
        check!(!op1a.equals(op2b.cast()), c"!op1a.Equals(&op2b)");
        check!(!op1b.equals(op2a.cast()), c"!op1b.Equals(&op2a)");
        check!(!op1b.equals(op2b.cast()), c"!op1b.Equals(&op2b)");
        check!(!op2a.equals(op1a.cast()), c"!op2a.Equals(&op1a)");
        check!(!op2a.equals(op1b.cast()), c"!op2a.Equals(&op1b)");
        check!(!op2b.equals(op1a.cast()), c"!op2b.Equals(&op1a)");
        check!(!op2b.equals(op1b.cast()), c"!op2b.Equals(&op1b)");
        rt::local!(
            op3 = Operator1::<f64, OpEqualToF64, OpHashF64>::construct_f64(
                25,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Weepy".p(),
                0,
                0,
                0,
                0,
                0,
                0,
                1.1
            )
        );
        check!(!op1a.equals(op3.cast()), c"!op1a.Equals(&op3)");
        check!(!op1b.equals(op3.cast()), c"!op1b.Equals(&op3)");
        check!(!op2a.equals(op3.cast()), c"!op2a.Equals(&op3)");
        check!(!op2b.equals(op3.cast()), c"!op2b.Equals(&op3)");
        check!(!op3.equals(op1a.cast()), c"!op3.Equals(&op1a)");
        check!(!op3.equals(op1b.cast()), c"!op3.Equals(&op1b)");
        check!(!op3.equals(op2a.cast()), c"!op3.Equals(&op2a)");
        check!(!op3.equals(op2b.cast()), c"!op3.Equals(&op2b)");
        rt::local!(
            op4a = Operator1::<f64, OpEqualToF64, OpHashF64>::construct_f64(
                24,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Bashful".p(),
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
            op4b = Operator1::<f64, OpEqualToF64, OpHashF64>::construct_f64(
                24,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Bashful".p(),
                0,
                0,
                0,
                0,
                0,
                0,
                1.0
            )
        );
        check!(op4a.equals(op4a.cast()), c"op4a.Equals(&op4a)");
        check!(op4a.equals(op4b.cast()), c"op4a.Equals(&op4b)");
        check!(op4b.equals(op4a.cast()), c"op4b.Equals(&op4a)");
        check!(op4b.equals(op4b.cast()), c"op4b.Equals(&op4b)");
        check!(!op3.equals(op4a.cast()), c"!op3.Equals(&op4a)");
        check!(!op3.equals(op4b.cast()), c"!op3.Equals(&op4b)");
        check!(!op3.equals(op4a.cast()), c"!op3.Equals(&op4a)");
        check!(!op3.equals(op4b.cast()), c"!op3.Equals(&op4b)");
    }
}

pub static OPERATOR_TEST_TEST_OPERATOR1DOUBLE_EQUALS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_operator_test_test_operator1double_equals_test_test_info() {
    *OPERATOR_TEST_TEST_OPERATOR1DOUBLE_EQUALS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OperatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestOperator1double_Equals".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/operator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 182)).0), get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/compiler/operator-unittest.cc".p(), 182), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/operator-unittest.cc".p(), 182), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOperatorTestTestOperator1doubleEqualsTest>(TestFactoryImpl::<OperatorTestTestOperator1doubleEqualsTest>::new_operator_test_test_operator1double_equals_test())).0).release().cast())
    };
}

impl OperatorTestTestOperator1doubleEqualsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OPERATOR_TEST_TEST_OPERATOR1DOUBLE_EQUALS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: OperatorTestTestOperator1doubleEqualsTestVtable {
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
pub struct OperatorTestTestOpParameterOperator1doubleTest {
    pub base: Test,
}

rt::derives!(OperatorTestTestOpParameterOperator1doubleTest, base: Test);

impl OperatorTestTestOpParameterOperator1doubleTest {
    pub unsafe fn test_body(&self) {
        let mut values: [f64; 5] = [7777.5, -66.0, 0.0, 11.0, 0.1];
        let mut i: usize = 0;
        while i < arraysize!(values) {
            {
                rt::local!(
                    op = Operator1::<f64, OpEqualToF64, OpHashF64>::construct_f64(
                        33,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                        c"Scurvy".p(),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        *values.p().cast::<f64>().add(i)
                    )
                );
                check_eq!(
                    *values.p().cast::<f64>().add(i),
                    *op_parameter::<f64, OpEqualToF64, OpHashF64>(op.cast()),
                    c"values[i] == OpParameter<double>(&op)"
                );
            }
            i += 1;
        }
    }
}

pub static OPERATOR_TEST_TEST_OP_PARAMETER_OPERATOR1DOUBLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_operator_test_test_op_parameter_operator1double_test_test_info() {
    *OPERATOR_TEST_TEST_OP_PARAMETER_OPERATOR1DOUBLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OperatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestOpParameter_Operator1double".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/operator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 235)).0), get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/compiler/operator-unittest.cc".p(), 235), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/operator-unittest.cc".p(), 235), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOperatorTestTestOpParameterOperator1doubleTest>(TestFactoryImpl::<OperatorTestTestOpParameterOperator1doubleTest>::new_operator_test_test_op_parameter_operator1double_test())).0).release().cast())
    };
}

impl OperatorTestTestOpParameterOperator1doubleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OPERATOR_TEST_TEST_OP_PARAMETER_OPERATOR1DOUBLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: OperatorTestTestOpParameterOperator1doubleTestVtable {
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
pub struct OperatorTestTestOpParameterOperator1floatTest {
    pub base: Test,
}

rt::derives!(OperatorTestTestOpParameterOperator1floatTest, base: Test);

impl OperatorTestTestOpParameterOperator1floatTest {
    pub unsafe fn test_body(&self) {
        // thanks C++.
        let mut values: [f32; 5] = [7777.5f64 as f32, -66.0, 0.0, 11.0, 0.1f64 as f32];
        let mut i: usize = 0;
        while i < arraysize!(values) {
            {
                rt::local!(
                    op = Operator1::<f32, OpEqualToF32, OpHashF32>::construct_f32(
                        33,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                        c"Scurvy".p(),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        *values.p().cast::<f32>().add(i)
                    )
                );
                check_eq!(
                    *values.p().cast::<f32>().add(i),
                    *op_parameter::<f32, OpEqualToF32, OpHashF32>(op.cast()),
                    c"values[i] == OpParameter<float>(&op)"
                );
            }
            i += 1;
        }
    }
}

pub static OPERATOR_TEST_TEST_OP_PARAMETER_OPERATOR1FLOAT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_operator_test_test_op_parameter_operator1float_test_test_info() {
    *OPERATOR_TEST_TEST_OP_PARAMETER_OPERATOR1FLOAT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OperatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestOpParameter_Operator1float".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/operator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 244)).0), get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/compiler/operator-unittest.cc".p(), 244), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/operator-unittest.cc".p(), 244), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOperatorTestTestOpParameterOperator1floatTest>(TestFactoryImpl::<OperatorTestTestOpParameterOperator1floatTest>::new_operator_test_test_op_parameter_operator1float_test())).0).release().cast())
    };
}

impl OperatorTestTestOpParameterOperator1floatTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OPERATOR_TEST_TEST_OP_PARAMETER_OPERATOR1FLOAT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: OperatorTestTestOpParameterOperator1floatTestVtable {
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
pub struct OperatorTestTestOpParameterOperator1intTest {
    pub base: Test,
}

rt::derives!(OperatorTestTestOpParameterOperator1intTest, base: Test);

impl OperatorTestTestOpParameterOperator1intTest {
    pub unsafe fn test_body(&self) {
        let mut values: [i32; 6] = [7777, -66, 0, 11, 1, 0x666AFF];
        let mut i: usize = 0;
        while i < arraysize!(values) {
            {
                rt::local!(
                    Operator1<i32>,
                    op = <Operator1<i32>>::construct_i32(
                        33,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                        c"Scurvy".p(),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        *values.p().cast::<i32>().add(i)
                    )
                );
                check_eq!(
                    *values.p().cast::<i32>().add(i),
                    *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(op.cast()),
                    c"values[i] == OpParameter<int>(&op)"
                );
            }
            i += 1;
        }
    }
}

pub static OPERATOR_TEST_TEST_OP_PARAMETER_OPERATOR1INT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_operator_test_test_op_parameter_operator1int_test_test_info() {
    *OPERATOR_TEST_TEST_OP_PARAMETER_OPERATOR1INT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OperatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestOpParameter_Operator1int".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/operator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 256)).0), get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/compiler/operator-unittest.cc".p(), 256), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/operator-unittest.cc".p(), 256), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOperatorTestTestOpParameterOperator1intTest>(TestFactoryImpl::<OperatorTestTestOpParameterOperator1intTest>::new_operator_test_test_op_parameter_operator1int_test())).0).release().cast())
    };
}

impl OperatorTestTestOpParameterOperator1intTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OPERATOR_TEST_TEST_OP_PARAMETER_OPERATOR1INT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: OperatorTestTestOpParameterOperator1intTestVtable {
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
pub struct OperatorTestOperatorCountsOrderTest {
    pub base: Test,
}

rt::derives!(OperatorTestOperatorCountsOrderTest, base: Test);

impl OperatorTestOperatorCountsOrderTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            op = Operator::construct(
                29,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"Flashy".p(),
                11,
                22,
                33,
                44,
                55,
                66
            )
        );
        check_eq!(11, op.value_input_count(), c"11 == op.ValueInputCount()");
        check_eq!(22, op.effect_input_count(), c"22 == op.EffectInputCount()");
        check_eq!(33, op.control_input_count(), c"33 == op.ControlInputCount()");
        check_eq!(44, op.value_output_count(), c"44 == op.ValueOutputCount()");
        check_eq!(55, op.effect_output_count(), c"55 == op.EffectOutputCount()");
        check_eq!(66, op.control_output_count(), c"66 == op.ControlOutputCount()");
    }
}

pub static OPERATOR_TEST_OPERATOR_COUNTS_ORDER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_operator_test_operator_counts_order_test_test_info() {
    *OPERATOR_TEST_OPERATOR_COUNTS_ORDER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OperatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"Operator_CountsOrder".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/operator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 265)).0), get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/compiler/operator-unittest.cc".p(), 265), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/operator-unittest.cc".p(), 265), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOperatorTestOperatorCountsOrderTest>(TestFactoryImpl::<OperatorTestOperatorCountsOrderTest>::new_operator_test_operator_counts_order_test())).0).release().cast())
    };
}

impl OperatorTestOperatorCountsOrderTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OPERATOR_TEST_OPERATOR_COUNTS_ORDER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: OperatorTestOperatorCountsOrderTestVtable {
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
