// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/v8-value-unittest.cc

use std::ptr;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_primitive::{Integer, NewStringType, String};
use crate::include::v8_value::{TypecheckWitness, Value};
use crate::lib::memory::{UniquePtrValueTestToUint32Test, UniquePtrValueTestTypecheckWitnessTest, allocator, make_unique};
use crate::lib::string::string;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_3, expect_false,
    expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueTestTypecheckWitnessTest {
    pub base: TestWithContext,
}

rt::derives!(ValueTestTypecheckWitnessTest, base: TestWithContext);

impl ValueTestTypecheckWitnessTest {
    pub unsafe fn test_body(&self) {
        let global = self.context().global();
        let foo = String::new_from_utf8_literal_with_type::<4, 4>(
            TestWithIsolate::isolate(self),
            Ptr::new(rt::literal(b"foo\0")),
            NewStringType::Normal,
        );
        let bar = String::new_from_utf8_literal_with_type::<4, 4>(
            TestWithIsolate::isolate(self),
            Ptr::new(rt::literal(b"bar\0")),
            NewStringType::Normal,
        );
        rt::local!(witness = TypecheckWitness::construct(TestWithIsolate::isolate(self)));
        expect_false!(
            witness.matches(Local::from_local_object(global)),
            c"../../test/unittests/api/v8-value-unittest.cc",
            c"witness.Matches(global)",
            21
        );
        expect_false!(
            witness.matches(Local::from_local(foo)),
            c"../../test/unittests/api/v8-value-unittest.cc",
            c"witness.Matches(foo)",
            22
        );
        witness.update(Local::from_local_object(global));
        expect_true!(
            witness.matches(Local::from_local_object(global)),
            c"../../test/unittests/api/v8-value-unittest.cc",
            c"witness.Matches(global)",
            24
        );
        expect_false!(
            witness.matches(Local::from_local(foo)),
            c"../../test/unittests/api/v8-value-unittest.cc",
            c"witness.Matches(foo)",
            25
        );
        witness.update(Local::from_local(foo));
        expect_false!(
            witness.matches(Local::from_local_object(global)),
            c"../../test/unittests/api/v8-value-unittest.cc",
            c"witness.Matches(global)",
            27
        );
        expect_true!(
            witness.matches(Local::from_local(foo)),
            c"../../test/unittests/api/v8-value-unittest.cc",
            c"witness.Matches(foo)",
            28
        );
        expect_true_2!(
            witness.matches(Local::from_local(bar)),
            c"../../test/unittests/api/v8-value-unittest.cc",
            c"witness.Matches(bar)",
            29
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ValueTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TypecheckWitness".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/api/v8-value-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    16,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-value-unittest.cc".p(),
                16,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-value-unittest.cc".p(),
                16,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrValueTestTypecheckWitnessTest>(
                    TestFactoryImpl::<ValueTestTypecheckWitnessTest>::new_value_test_typecheck_witness_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ValueTestTypecheckWitnessTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(VALUE_TEST_TYPECHECK_WITNESS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueTestTypecheckWitnessTestVtable {
    pub destroy: unsafe fn(*mut ValueTestTypecheckWitnessTest),
    pub delete: unsafe fn(*mut ValueTestTypecheckWitnessTest),
    pub set_up: unsafe fn(*mut ValueTestTypecheckWitnessTest),
    pub tear_down: unsafe fn(*mut ValueTestTypecheckWitnessTest),
    pub test_body: unsafe fn(*mut ValueTestTypecheckWitnessTest),
    pub setup: unsafe fn(*mut ValueTestTypecheckWitnessTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VALUE_TEST_TYPECHECK_WITNESS_TEST_VTABLE: rt::Const<(rt::VTable<ValueTestTypecheckWitnessTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ValueTestTypecheckWitnessTestVtable {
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
pub struct ValueTestToUint32Test {
    pub base: TestWithContext,
}

rt::derives!(ValueTestToUint32Test, base: TestWithContext);

impl ValueTestToUint32Test {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let pos_smi = Local::<Value>::from_local_integer(Integer::make(TestWithIsolate::isolate(self), 42));
        let pos_uint32 = Ptr::to(&mut pos_smi.to_uint32(self.context())).to_local_checked();
        expect_true!(
            pos_uint32.is_uint32(),
            c"../../test/unittests/api/v8-value-unittest.cc",
            c"pos_uint32->IsUint32()",
            37
        );
        expect_eq_3!(
            Ptr::to(&mut 42),
            Ptr::to(&mut pos_uint32.value()),
            c"42u",
            c"pos_uint32->Value()",
            c"../../test/unittests/api/v8-value-unittest.cc",
            38
        );
        expect_eq!(
            Ptr::to(&mut 42.0),
            Ptr::to(&mut pos_uint32.as_number().value()),
            f64,
            f64,
            c"42.0",
            c"pos_uint32.As<Number>()->Value()",
            c"../../test/unittests/api/v8-value-unittest.cc",
            39
        );
        expect_eq_3!(
            Ptr::to(&mut 42),
            Ptr::to(&mut Ptr::to(&mut pos_smi.uint32_value(self.context())).from_just_move()),
            c"42u",
            c"pos_smi->Uint32Value(context()).FromJust()",
            c"../../test/unittests/api/v8-value-unittest.cc",
            40
        );
        let neg_smi = Local::<Value>::from_local_integer(Integer::make(TestWithIsolate::isolate(self), -37));
        let neg_uint32 = Ptr::to(&mut neg_smi.to_uint32(self.context())).to_local_checked();
        expect_true!(
            neg_uint32.is_uint32(),
            c"../../test/unittests/api/v8-value-unittest.cc",
            c"neg_uint32->IsUint32()",
            44
        );
        expect_eq_3!(
            Ptr::to(&mut 4294967259),
            Ptr::to(&mut neg_uint32.value()),
            c"4294967259u",
            c"neg_uint32->Value()",
            c"../../test/unittests/api/v8-value-unittest.cc",
            45
        );
        expect_eq!(
            Ptr::to(&mut 4294967259.0),
            Ptr::to(&mut neg_uint32.as_number().value()),
            f64,
            f64,
            c"4294967259.0",
            c"neg_uint32.As<Number>()->Value()",
            c"../../test/unittests/api/v8-value-unittest.cc",
            46
        );
        expect_eq_3!(
            Ptr::to(&mut 4294967259),
            Ptr::to(&mut Ptr::to(&mut neg_smi.uint32_value(self.context())).from_just_move()),
            c"4294967259u",
            c"neg_smi->Uint32Value(context()).FromJust()",
            c"../../test/unittests/api/v8-value-unittest.cc",
            47
        );
        let neg_str = Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<4, 4>(
            TestWithIsolate::isolate(self),
            Ptr::new(rt::literal(b"-37\0")),
            NewStringType::Normal,
        ));
        let str_uint32 = Ptr::to(&mut neg_str.to_uint32(self.context())).to_local_checked();
        expect_true!(
            str_uint32.is_uint32(),
            c"../../test/unittests/api/v8-value-unittest.cc",
            c"str_uint32->IsUint32()",
            51
        );
        expect_eq_3!(
            Ptr::to(&mut 4294967259),
            Ptr::to(&mut str_uint32.value()),
            c"4294967259u",
            c"str_uint32->Value()",
            c"../../test/unittests/api/v8-value-unittest.cc",
            52
        );
        expect_eq!(
            Ptr::to(&mut 4294967259.0),
            Ptr::to(&mut str_uint32.as_number().value()),
            f64,
            f64,
            c"4294967259.0",
            c"str_uint32.As<Number>()->Value()",
            c"../../test/unittests/api/v8-value-unittest.cc",
            53
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"4294967259u".p(), c"neg_str->Uint32Value(context()).FromJust()".p(), Ptr::to(&mut 4294967259), Ptr::to(&mut Ptr::to(&mut neg_str.uint32_value(self.context())).from_just_move())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/api/v8-value-unittest.cc".p(),
                    54,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static VALUE_TEST_TO_UINT32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_value_test_to_uint32_test_test_info() {
    *VALUE_TEST_TO_UINT32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ValueTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ToUint32".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/api/v8-value-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    32,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-value-unittest.cc".p(),
                32,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-value-unittest.cc".p(),
                32,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrValueTestToUint32Test>(TestFactoryImpl::<
                    ValueTestToUint32Test,
                >::new_value_test_to_uint32_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ValueTestToUint32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(VALUE_TEST_TO_UINT32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueTestToUint32TestVtable {
    pub destroy: unsafe fn(*mut ValueTestToUint32Test),
    pub delete: unsafe fn(*mut ValueTestToUint32Test),
    pub set_up: unsafe fn(*mut ValueTestToUint32Test),
    pub tear_down: unsafe fn(*mut ValueTestToUint32Test),
    pub test_body: unsafe fn(*mut ValueTestToUint32Test),
    pub setup: unsafe fn(*mut ValueTestToUint32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VALUE_TEST_TO_UINT32_TEST_VTABLE: rt::Const<(rt::VTable<ValueTestToUint32TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ValueTestToUint32TestVtable {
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
