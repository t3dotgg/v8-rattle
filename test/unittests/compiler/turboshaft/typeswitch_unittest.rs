// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/typeswitch-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{UniquePtrTypeswitchTestSimpleTest, allocator, make_unique};
use crate::lib::string::basic_string;
use crate::lib::tuple::{TupleWord32, TupleWord32VBool, tuple};
use crate::lib::utility::{PairBoolBigInt, PairBoolSmi, PairBoolString};
use crate::src::base::logging::{check_eq, cmp_eq_impl_13, v8_fatal};
use crate::src::common::globals::{AllocationType, BranchHint, kJSArgcReceiverSlots};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, ConditionWithHint, GraphEmitterVariableReducer, Label, LabelBaseLikelyness,
    LabelBaseWord32NoLoop, ReducerBase,
};
use crate::src::compiler::turboshaft::index::{ConstOrVWord32, V, WordWithBits};
use crate::src::compiler::turboshaft::typeswitch::{
    MatchCaseBigInt, MatchCaseString, MatchCaseUndefined, TypeswitchBuilder,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::code::Code;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedSmi;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::compiler::turboshaft::call_runtime_unittest::Call;
use crate::test_::unittests::compiler::turboshaft::reducer_test::{ReducerTest, TestInstance};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerVariableReducer;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_typeswitch_test;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixinTestWithContext, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeswitchTest {
    pub base: ReducerTest,
}

impl TypeswitchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ReducerTest::construct(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) = &raw const TYPESWITCH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ReducerTest::destroy(this as *mut ReducerTest); }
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
    type_info: std::ptr::null(),
    slots: TypeswitchTestVtable {
        destroy: TypeswitchTest::destroy,
        delete: |p0| unsafe {
            TypeswitchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeswitchTestSimpleTest {
    pub base: TypeswitchTest,
}

impl TypeswitchTestSimpleTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<TypeswitchTestSimpleTestTestBodyClosure>(
                this as *mut ReducerTest,
                2,
                &TypeswitchTestSimpleTestTestBodyClosure {
                    isolate: WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext
                    )
                }
            )
        );
        // Run MachineLoweringReducer so that we can use bigint_equal and
        // StringLength.
        TestInstance::run_machine_lowering_reducer(test);
        let code = TestInstance::compile_as_js_builtin(test);
        rt::local!(
            ft = FunctionTester::construct_with_code(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                ),
                DirectHandle::<Code>::from_handle(code),
                TestInstance::get_parameter_count(test).wrapping_sub(kJSArgcReceiverSlots)
            )
        );
        // Smi
        let mut arg = DirectHandle::<Smi>::from_handle(handle::<TaggedSmi, Smi>(
            Smi::from_int(18),
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
        ));
        let mut res = FunctionTester::call_checked_direct_handle::<Smi, Smi>(ft, arg);
        check_eq!(18, res.deref_smi().base.to_smi().value(), c"18 == (*res).ToSmi().value()");
        // String
        let str_: *const i8 = c"Hello V8!".as_ptr();
        let mut res = FunctionTester::call_checked_string(ft, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, str_));
        let _cmp = cmp_eq_impl_13::<usize, i32>(rt::strlen(str_), res.deref_smi().base.to_smi().value());
        rt::check!(_cmp, v8_fatal, c"strlen(str) == (*res).ToSmi().value()");
        // Number (HeapNumber)
        let mut arg = DirectHandle::<HeapNumber>::from_handle(FactoryBase::<Factory>::new_heap_number_young(
            WithInternalIsolateMixinTestWithContext::factory(this as *const WithInternalIsolateMixinTestWithContext)
                as *mut FactoryBase<Factory>,
            3.14159,
        ));
        let mut res = FunctionTester::call_checked_direct_handle::<HeapNumber, Smi>(ft, arg);
        check_eq!(1001, res.deref_smi().base.to_smi().value(), c"1001 == (*res).ToSmi().value()");
        // BigInt
        // Unhandled case.
        let mut arg = DirectHandle::<BigInt>::from_handle(BigInt::from_uint64::<Isolate, Factory>(
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
            1888,
            AllocationType::Young,
        ));
        let mut res = FunctionTester::call_checked_direct_handle::<BigInt, Smi>(ft, arg);
        check_eq!(0, res.deref_smi().base.to_smi().value(), c"0 == (*res).ToSmi().value()");
        // Handled case.
        arg = DirectHandle::<BigInt>::from_handle(BigInt::from_uint64::<Isolate, Factory>(
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
            888,
            AllocationType::Young,
        ));
        res = FunctionTester::call_checked_direct_handle::<BigInt, Smi>(ft, arg);
        check_eq!(1002, res.deref_smi().base.to_smi().value(), c"1002 == (*res).ToSmi().value()");
        // Undefined
        let mut arg = DirectHandle::<Undefined>::from_handle(FactoryBase::<Factory>::undefined_value(
            WithInternalIsolateMixinTestWithContext::factory(this as *const WithInternalIsolateMixinTestWithContext)
                as *mut FactoryBase<Factory>,
        ));
        let mut res = FunctionTester::call_checked_direct_handle::<Undefined, Smi>(ft, arg);
        check_eq!(1003, res.deref_smi().base.to_smi().value(), c"1003 == (*res).ToSmi().value()");
        // Unhandled
        let mut arg = DirectHandle::<Boolean>::from_handle_true(FactoryBase::<Factory>::true_value(
            WithInternalIsolateMixinTestWithContext::factory(this as *const WithInternalIsolateMixinTestWithContext)
                as *mut FactoryBase<Factory>,
        ));
        let mut res = FunctionTester::call_checked_direct_handle::<Boolean, Smi>(ft, arg);
        check_eq!(0, res.deref_smi().base.to_smi().value(), c"0 == (*res).ToSmi().value()");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTypeswitchTestSimpleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TypeswitchTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Simple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/typeswitch-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    16,
                );
                t_2.live()
            },
            get_type_id_typeswitch_test(),
            SuiteApiResolver::<TypeswitchTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/typeswitch-unittest.cc".as_ptr(),
                16,
            ),
            SuiteApiResolver::<TypeswitchTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/typeswitch-unittest.cc".as_ptr(),
                16,
            ),
            UniquePtrTypeswitchTestSimpleTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<TypeswitchTestSimpleTest>>(TestFactoryImplVtable::<
                        TypeswitchTestSimpleTest,
                    >::new_typeswitch_test_simple_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeswitchTestSimpleTestTestBodyClosure {
    pub isolate: *mut Isolate,
}

impl TypeswitchTestSimpleTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let arg = TestInstance::get_parameter::<Object>(asm, 1);
        rt::object!(
            Label<WordWithBits<32>>,
            done = Label::<WordWithBits<32>>::construct::<TestInstance, AssemblerVariableReducer>(
                asm,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            typeswitch_xx = TypeswitchBuilder::construct(
                TestInstance::call(asm),
                AssemblerVariableReducer::data(TestInstance::call(asm)),
                arg
            )
        );
        while TypeswitchBuilder::next_state(typeswitch_xx) {
            let PairBoolSmi { first: mut emit, second: smi } = TypeswitchBuilder::begin_case_smi(typeswitch_xx, 23);
            while emit {
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_goto::<
                    Label<WordWithBits<32>>,
                    *const tuple<ConstOrVWord32>,
                    TupleWord32,
                    tuple<ConstOrVWord32>,
                    LabelBaseWord32NoLoop,
                >(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    done,
                    &tuple::<ConstOrVWord32>::from_u::<V<WordWithBits<32>>, WordWithBits<32>>(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterVariableReducer>,
                    >::untag_smi_2(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        smi,
                    )),
                );
                TypeswitchBuilder::end_case(typeswitch_xx, 23);
                emit = false;
            }
            let PairBoolString { first: mut emit, second: str_ } =
                TypeswitchBuilder::begin_case::<String, MatchCaseString>(typeswitch_xx, 26);
            while emit {
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_goto::<
                    Label<WordWithBits<32>>,
                    *const tuple<ConstOrVWord32>,
                    TupleWord32,
                    tuple<ConstOrVWord32>,
                    LabelBaseWord32NoLoop,
                >(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    done,
                    &tuple::<ConstOrVWord32>::from_u::<V<WordWithBits<32>>, WordWithBits<32>>(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterVariableReducer>,
                    >::string_length(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        str_,
                    )),
                );
                TypeswitchBuilder::end_case(typeswitch_xx, 26);
                emit = false;
            }
            let mut emit = TypeswitchBuilder::begin_case_number(typeswitch_xx, 29).first;
            while emit {
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_goto::<
                    Label<WordWithBits<32>>,
                    *const tuple<ConstOrVWord32>,
                    TupleWord32,
                    tuple<ConstOrVWord32>,
                    LabelBaseWord32NoLoop,
                >(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    done,
                    &tuple::<ConstOrVWord32>::from_u_i32(1001),
                );
                TypeswitchBuilder::end_case(typeswitch_xx, 29);
                emit = false;
            }
            let PairBoolBigInt { first: mut emit, second: bi } =
                TypeswitchBuilder::begin_case::<BigInt, MatchCaseBigInt>(typeswitch_xx, 32);
            while emit {
                let bi888 =
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::heap_constant_no_hole::<BigInt>(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        BigInt::from_int64::<Isolate, Factory>((*this).isolate, 888, AllocationType::Young),
                    );
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_goto_if::<
                    Label<WordWithBits<32>>,
                    *const tuple<ConstOrVWord32>,
                    TupleWord32,
                    tuple<ConstOrVWord32>,
                    LabelBaseWord32NoLoop,
                >(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    ConditionWithHint::new(
                        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::convert_boolean_to_word32(
                            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::bigint_equal(
                                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                                bi,
                                bi888,
                            ),
                        ),
                        BranchHint::None,
                    ),
                    done,
                    &tuple::<ConstOrVWord32>::from_u_i32(1002),
                );
                // Otherwise unhandled.
                TypeswitchBuilder::end_case(typeswitch_xx, 32);
                emit = false;
            }
            let mut emit = TypeswitchBuilder::begin_case::<Undefined, MatchCaseUndefined>(typeswitch_xx, 38).first;
            while emit {
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_goto::<
                    Label<WordWithBits<32>>,
                    *const tuple<ConstOrVWord32>,
                    TupleWord32,
                    tuple<ConstOrVWord32>,
                    LabelBaseWord32NoLoop,
                >(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    done,
                    &tuple::<ConstOrVWord32>::from_u_i32(1003),
                );
                TypeswitchBuilder::end_case(typeswitch_xx, 38);
                emit = false;
            }
            let mut emit = TypeswitchBuilder::begin_default(typeswitch_xx);
            while emit {
                // Fall through.
                TypeswitchBuilder::end_default(typeswitch_xx);
                emit = false;
            }
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_goto::<
            Label<WordWithBits<32>>,
            *const tuple<ConstOrVWord32>,
            TupleWord32,
            tuple<ConstOrVWord32>,
            LabelBaseWord32NoLoop,
        >(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            done,
            &tuple::<ConstOrVWord32>::from_u_i32(0),
        );
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_bind::<
            Label<WordWithBits<32>>,
            TupleWord32VBool,
            LabelBaseWord32NoLoop,
        >(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            done,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .1;
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::tag_smi_word32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                ConstOrVWord32::from_v(result),
            )
            .base,
        );
    }
}

impl TypeswitchTestSimpleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypeswitchTest::construct(this as *mut TypeswitchTest);
        *(this as *mut *const rt::Table) = &raw const TYPESWITCH_TEST_SIMPLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypeswitchTest::destroy(this as *mut TypeswitchTest); }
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
        type_info: std::ptr::null(),
        slots: TypeswitchTestSimpleTestVtable {
            destroy: TypeswitchTestSimpleTest::destroy,
            delete: |p0| unsafe {
                TypeswitchTestSimpleTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
            test_body: TypeswitchTestSimpleTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

impl Call for TypeswitchTestSimpleTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        TypeswitchTestSimpleTestTestBodyClosure::call(this, asm)
    }
}
