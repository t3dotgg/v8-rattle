// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/typeswitch-unittest.cc

use std::ptr;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{UniquePtrTypeswitchTestSimpleTest, allocator, make_unique};
use crate::lib::string::string;
use crate::lib::tuple::TupleConstOrV;
use crate::lib::utility::pair;
use crate::src::base::logging::{check_eq, cmp_eq_impl_i32_lhs, v8_fatal};
use crate::src::common::globals::{AllocationType, BranchHint, kJSArgcReceiverSlots};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceMachineLoweringReducer, AssemblerOpInterfaceVariableReducer, ConditionWithHint,
    EmitProjectionReducer, Label, LabelBase, LabelBaseLikelyness,
};
use crate::src::compiler::turboshaft::index::{ConstOrV, Word32};
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
use crate::src::compiler::turboshaft::typeswitch::{
    MatchCaseBigInt, MatchCaseString, MatchCaseUndefined, TypeswitchBuilder,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, handle};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::compiler::turboshaft::reducer_test::{ReducerTest, TestInstance};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerMachineLoweringReducer;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_typeswitch_test;
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithNativeContext};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeswitchTest {
    pub base: ReducerTest,
}

rt::derives!(TypeswitchTest, base: ReducerTest);

impl TypeswitchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPESWITCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeswitchTestVtable {
    pub destroy: unsafe fn(*mut TypeswitchTest),
    pub delete: unsafe fn(*mut TypeswitchTest),
    pub set_up: unsafe fn(*mut TypeswitchTest),
    pub tear_down: unsafe fn(*mut TypeswitchTest),
    pub test_body: unsafe fn(*mut TypeswitchTest),
    pub setup: unsafe fn(*mut TypeswitchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPESWITCH_TEST_VTABLE: rt::Const<(rt::VTable<TypeswitchTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TypeswitchTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeswitchTestSimpleTest {
    pub base: TypeswitchTest,
}

rt::derives!(TypeswitchTestSimpleTest, base: TypeswitchTest);

impl TypeswitchTestSimpleTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            TestInstance,
            test = self.create_from_graph::<TypeswitchTestSimpleTestTestBodyClosure>(
                2,
                Ptr::to(&mut TypeswitchTestSimpleTestTestBodyClosure { isolate: TestWithNativeContext::isolate(self) })
            )
        );
        // Run MachineLoweringReducer so that we can use bigint_equal and
        // StringLength.
        test.run::<AssemblerMachineLoweringReducer, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>();
        let code = test.compile_as_js_builtin();
        rt::local!(
            ft = FunctionTester::construct_with_code(
                TestWithNativeContext::isolate(self),
                DirectHandle::from_handle(code),
                test.get_parameter_count().wrapping_sub(kJSArgcReceiverSlots)
            )
        );
        // Smi
        let mut arg = DirectHandle::<Smi, Handle<Smi>>::from_handle(handle::<_, Handle<Smi>>(
            Smi::from_int(18),
            TestWithNativeContext::isolate(self),
        ));
        let mut res = ft.call_checked_3::<Smi, _, Handle<Smi>>(arg);
        check_eq!(18, res.deref_smi().to_smi().value(), c"18 == (*res).ToSmi().value()");
        // String
        let str_ = c"Hello V8!".p();
        let mut res = ft.call_checked_3::<Smi, _, Handle<Smi>>(TestWithIsolate::make_string(self, str_));
        let _cmp = cmp_eq_impl_i32_lhs::<usize>(rt::strlen(str_), res.deref_smi().to_smi().value());
        rt::check!(_cmp, v8_fatal, c"strlen(str) == (*res).ToSmi().value()");
        // Number (HeapNumber)
        let mut arg = <DirectHandle<HeapNumber>>::from_handle(
            TestWithNativeContext::factory(self).new_heap_number_young(3.14159),
        );
        let mut res = ft.call_checked_3::<Smi, _, Handle<Smi>>(arg);
        check_eq!(1001, res.deref_smi().to_smi().value(), c"1001 == (*res).ToSmi().value()");
        // BigInt
        // Unhandled case.
        let mut arg = <DirectHandle<BigInt>>::from_handle(BigInt::from_uint64_isolate(
            TestWithNativeContext::isolate(self),
            1888,
            AllocationType::Young,
        ));
        let mut res = ft.call_checked_3::<Smi, _, Handle<Smi>>(arg);
        check_eq!(0, res.deref_smi().to_smi().value(), c"0 == (*res).ToSmi().value()");
        // Handled case.
        arg = <DirectHandle<BigInt>>::from_handle(BigInt::from_uint64_isolate(
            TestWithNativeContext::isolate(self),
            888,
            AllocationType::Young,
        ));
        res = ft.call_checked_3::<Smi, _, Handle<Smi>>(arg);
        check_eq!(1002, res.deref_smi().to_smi().value(), c"1002 == (*res).ToSmi().value()");
        // Undefined
        let mut arg = <DirectHandle<Undefined>>::from_handle(TestWithNativeContext::factory(self).undefined_value());
        let mut res = ft.call_checked_3::<Smi, _, Handle<Smi>>(arg);
        check_eq!(1003, res.deref_smi().to_smi().value(), c"1003 == (*res).ToSmi().value()");
        // Unhandled
        let mut arg = <DirectHandle<Boolean>>::from_handle_true(TestWithNativeContext::factory(self).true_value());
        let mut res = ft.call_checked_3::<Smi, _, Handle<Smi>>(arg);
        check_eq!(0, res.deref_smi().to_smi().value(), c"0 == (*res).ToSmi().value()");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TypeswitchTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Simple".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/turboshaft/typeswitch-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    16,
                ))
                .0,
            ),
            get_type_id_typeswitch_test(),
            SuiteApiResolver::<TypeswitchTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/typeswitch-unittest.cc".p(),
                16,
            ),
            SuiteApiResolver::<TypeswitchTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/typeswitch-unittest.cc".p(),
                16,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTypeswitchTestSimpleTest>(TestFactoryImpl::<
                    TypeswitchTestSimpleTest,
                >::new_typeswitch_test_simple_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeswitchTestSimpleTestTestBodyClosure {
    pub isolate: Ptr<Isolate>,
}

impl TypeswitchTestSimpleTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let arg = asm.get_parameter::<Object>(1);
        rt::object!(
            done = Label::<LabelBase<false, Word32>>::construct_word32(
                asm,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(typeswitch_xx = TypeswitchBuilder::construct(asm.call(), asm.call().data(), arg));
        while typeswitch_xx.next_state() {
            let pair { first: emit, second: smi } = typeswitch_xx.begin_case_smi(23);
            if emit {
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .control_flow_helper_goto(
                        done,
                        Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::new(
                            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                .untag_smi_smi(smi),
                        )),
                    );
                typeswitch_xx.end_case(23);
            }
            let pair { first: emit, second: str_ } = typeswitch_xx.begin_case::<String, MatchCaseString>(26);
            if emit {
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .control_flow_helper_goto(
                        done,
                        Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::new(
                            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                .string_length(str_),
                        )),
                    );
                typeswitch_xx.end_case(26);
            }
            let emit = typeswitch_xx.begin_case_number(29).first;
            if emit {
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .control_flow_helper_goto(
                        done,
                        Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(1001)),
                    );
                typeswitch_xx.end_case(29);
            }
            let pair { first: emit, second: bi } = typeswitch_xx.begin_case::<BigInt, MatchCaseBigInt>(32);
            if emit {
                let bi888 = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .heap_constant_no_hole(BigInt::from_int64_isolate(self.isolate, 888, AllocationType::Young));
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .control_flow_helper_goto_if(
                        ConditionWithHint::new(
                            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                .convert_boolean_to_word32(
                                    rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                        .bigint_equal(bi, bi888),
                                ),
                            BranchHint::None,
                        ),
                        done,
                        Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(1002)),
                    );
                // Otherwise unhandled.
                typeswitch_xx.end_case(32);
            }
            let emit = typeswitch_xx.begin_case::<Undefined, MatchCaseUndefined>(38).first;
            if emit {
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .control_flow_helper_goto(
                        done,
                        Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(1003)),
                    );
                typeswitch_xx.end_case(38);
            }
            if typeswitch_xx.begin_default() {
                // Fall through.
                typeswitch_xx.end_default();
            }
        }
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .control_flow_helper_goto(done, Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(0)));
        let result = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .control_flow_helper_bind(done, SourceLocation::current_if_debug())
            .parts()
            .1;
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .tag_smi(ConstOrV::from_v(result))
                .base,
        );
    }
}

impl TypeswitchTestSimpleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TypeswitchTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPESWITCH_TEST_SIMPLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypeswitchTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeswitchTestSimpleTestVtable {
    pub destroy: unsafe fn(*mut TypeswitchTestSimpleTest),
    pub delete: unsafe fn(*mut TypeswitchTestSimpleTest),
    pub set_up: unsafe fn(*mut TypeswitchTestSimpleTest),
    pub tear_down: unsafe fn(*mut TypeswitchTestSimpleTest),
    pub test_body: unsafe fn(*mut TypeswitchTestSimpleTest),
    pub setup: unsafe fn(*mut TypeswitchTestSimpleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPESWITCH_TEST_SIMPLE_TEST_VTABLE: rt::Const<(rt::VTable<TypeswitchTestSimpleTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypeswitchTestSimpleTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));
