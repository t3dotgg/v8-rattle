// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/typeswitch-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{UniquePtrTypeswitchTestSimpleTest, allocator, make_unique};
use crate::lib::string::string;
use crate::lib::tuple::{TupleBoolV, TupleConstOrV, TupleV};
use crate::lib::utility::pair;
use crate::src::base::logging::{check_eq, cmp_eq_impl_i32_lhs, v8_fatal};
use crate::src::base::template_meta_programming::list::List1_3;
use crate::src::common::globals::{AllocationType, BranchHint, kJSArgcReceiverSlots};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceMachineLoweringReducer, AssemblerOpInterfaceVariableReducer, ConditionWithHint,
    EmitProjectionReducer, Label, LabelBase, LabelBaseLikelyness,
};
use crate::src::compiler::turboshaft::index::{ConstOrV, V, Word32};
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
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
use crate::test_::unittests::compiler::turboshaft::reducer_test::{Call, ReducerTest, TestInstance};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerMachineLoweringReducer, AssemblerVariableReducer,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_typeswitch_test;
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithNativeContext};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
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
        *(this as *mut *const rt::Table) = rt::table!(TYPESWITCH_TEST_VTABLE);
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
                    isolate: TestWithNativeContext::isolate(this as *const TestWithNativeContext)
                }
            )
        );
        // Run MachineLoweringReducer so that we can use bigint_equal and
        // StringLength.
        TestInstance::run::<
            AssemblerMachineLoweringReducer,
            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
            (),
            (),
        >(test);
        let code = TestInstance::compile_as_js_builtin(test);
        rt::local!(
            ft = FunctionTester::construct_with_code(
                TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                DirectHandle::<Code>::from_handle(code),
                TestInstance::get_parameter_count(test).wrapping_sub(kJSArgcReceiverSlots)
            )
        );
        // Smi
        let mut arg = DirectHandle::<Smi>::from_handle(handle::<TaggedSmi, Smi>(
            Smi::from_int(18),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        ));
        let mut res = FunctionTester::call_checked_direct_handle::<Smi, Smi>(ft, arg);
        check_eq!(18, res.deref_smi().base.to_smi().value(), c"18 == (*res).ToSmi().value()");
        // String
        let str_: *const i8 = c"Hello V8!".as_ptr();
        let mut res =
            FunctionTester::call_checked_string(ft, TestWithIsolate::make_string(this as *mut TestWithIsolate, str_));
        let _cmp = cmp_eq_impl_i32_lhs::<usize>(rt::strlen(str_), res.deref_smi().base.to_smi().value());
        rt::check!(_cmp, v8_fatal, c"strlen(str) == (*res).ToSmi().value()");
        // Number (HeapNumber)
        let mut arg = DirectHandle::<HeapNumber>::from_handle(FactoryBase::<Factory>::new_heap_number_young(
            TestWithNativeContext::factory(this as *const TestWithNativeContext) as *mut FactoryBase<Factory>,
            3.14159,
        ));
        let mut res = FunctionTester::call_checked_direct_handle::<HeapNumber, Smi>(ft, arg);
        check_eq!(1001, res.deref_smi().base.to_smi().value(), c"1001 == (*res).ToSmi().value()");
        // BigInt
        // Unhandled case.
        let mut arg = DirectHandle::<BigInt>::from_handle(BigInt::from_uint64::<Isolate, Factory>(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            1888,
            AllocationType::Young,
        ));
        let mut res = FunctionTester::call_checked_direct_handle::<BigInt, Smi>(ft, arg);
        check_eq!(0, res.deref_smi().base.to_smi().value(), c"0 == (*res).ToSmi().value()");
        // Handled case.
        arg = DirectHandle::<BigInt>::from_handle(BigInt::from_uint64::<Isolate, Factory>(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            888,
            AllocationType::Young,
        ));
        res = FunctionTester::call_checked_direct_handle::<BigInt, Smi>(ft, arg);
        check_eq!(1002, res.deref_smi().base.to_smi().value(), c"1002 == (*res).ToSmi().value()");
        // Undefined
        let mut arg = DirectHandle::<Undefined>::from_handle(FactoryBase::<Factory>::undefined_value(
            TestWithNativeContext::factory(this as *const TestWithNativeContext) as *mut FactoryBase<Factory>,
        ));
        let mut res = FunctionTester::call_checked_direct_handle::<Undefined, Smi>(ft, arg);
        check_eq!(1003, res.deref_smi().base.to_smi().value(), c"1003 == (*res).ToSmi().value()");
        // Unhandled
        let mut arg = DirectHandle::<Boolean>::from_handle_true(FactoryBase::<Factory>::true_value(
            TestWithNativeContext::factory(this as *const TestWithNativeContext) as *mut FactoryBase<Factory>,
        ));
        let mut res = FunctionTester::call_checked_direct_handle::<Boolean, Smi>(ft, arg);
        check_eq!(0, res.deref_smi().base.to_smi().value(), c"0 == (*res).ToSmi().value()");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TypeswitchTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Simple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/turboshaft/typeswitch-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                16,
            ))
            .0,
            get_type_id_typeswitch_test(),
            SuiteApiResolver::<TypeswitchTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/typeswitch-unittest.cc".as_ptr(),
                16,
            ),
            SuiteApiResolver::<TypeswitchTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/typeswitch-unittest.cc".as_ptr(),
                16,
            ),
            UniquePtrTypeswitchTestSimpleTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TypeswitchTestSimpleTest>,
                    UniquePtrTypeswitchTestSimpleTest,
                >(
                    TestFactoryImpl::<TypeswitchTestSimpleTest>::new_typeswitch_test_simple_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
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
            Label<LabelBase<false, Word32>>,
            done = Label::<LabelBase<false, Word32>>::construct::<TestInstance, AssemblerVariableReducer>(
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
            let pair { first: mut emit, second: smi } = TypeswitchBuilder::begin_case_smi(typeswitch_xx, 23);
            while emit {
                AssemblerOpInterfaceVariableReducer::control_flow_helper_goto::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    (),
                    (),
                    (),
                    List1_3,
                >(
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                    done,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::new(AssemblerOpInterfaceVariableReducer::untag_smi_smi(
                        rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                        smi,
                    )),
                );
                TypeswitchBuilder::end_case(typeswitch_xx, 23);
                emit = false;
            }
            let pair { first: mut emit, second: str_ } =
                TypeswitchBuilder::begin_case::<String, MatchCaseString>(typeswitch_xx, 26);
            while emit {
                AssemblerOpInterfaceVariableReducer::control_flow_helper_goto::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    (),
                    (),
                    (),
                    List1_3,
                >(
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                    done,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::new(
                        AssemblerOpInterfaceVariableReducer::string_length_variable_reducer(
                            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                            str_,
                        ),
                    ),
                );
                TypeswitchBuilder::end_case(typeswitch_xx, 26);
                emit = false;
            }
            let mut emit = TypeswitchBuilder::begin_case_number(typeswitch_xx, 29).first;
            while emit {
                AssemblerOpInterfaceVariableReducer::control_flow_helper_goto::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    (),
                    (),
                    (),
                    List1_3,
                >(
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                    done,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(1001),
                );
                TypeswitchBuilder::end_case(typeswitch_xx, 29);
                emit = false;
            }
            let pair { first: mut emit, second: bi } =
                TypeswitchBuilder::begin_case::<BigInt, MatchCaseBigInt>(typeswitch_xx, 32);
            while emit {
                let bi888 = AssemblerOpInterfaceVariableReducer::heap_constant_no_hole::<BigInt>(
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                    BigInt::from_int64::<Isolate, Factory>((*this).isolate, 888, AllocationType::Young),
                );
                AssemblerOpInterfaceVariableReducer::control_flow_helper_goto_if::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    (),
                    (),
                    (),
                    List1_3,
                >(
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceVariableReducer::convert_boolean_to_word32(
                            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                            AssemblerOpInterfaceVariableReducer::bigint_equal(
                                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                bi,
                                bi888,
                            ),
                        ),
                        BranchHint::None,
                    ),
                    done,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(1002),
                );
                // Otherwise unhandled.
                TypeswitchBuilder::end_case(typeswitch_xx, 32);
                emit = false;
            }
            let mut emit = TypeswitchBuilder::begin_case::<Undefined, MatchCaseUndefined>(typeswitch_xx, 38).first;
            while emit {
                AssemblerOpInterfaceVariableReducer::control_flow_helper_goto::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    (),
                    (),
                    (),
                    List1_3,
                >(
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                    done,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(1003),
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
        AssemblerOpInterfaceVariableReducer::control_flow_helper_goto::<
            LabelBase<false, Word32>,
            *const TupleConstOrV<ConstOrV<Word32, u32>>,
            TupleV<V<Word32>>,
            TupleConstOrV<ConstOrV<Word32, u32>>,
            (),
            (),
            (),
            (),
            List1_3,
        >(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            done,
            &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(0),
        );
        let result =
            AssemblerOpInterfaceVariableReducer::control_flow_helper_bind::<
                LabelBase<false, Word32>,
                TupleBoolV<V<Word32>>,
                List1_3,
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)), done, SourceLocation::current_if_debug()
            )
            .parts()
            .1;
        AssemblerOpInterfaceVariableReducer::return_(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            AssemblerOpInterfaceVariableReducer::tag_smi::<(), (), (), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                ConstOrV::<Word32, u32>::from_v(result),
            )
            .base,
        );
    }
}

impl TypeswitchTestSimpleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypeswitchTest::construct(this as *mut TypeswitchTest);
        *(this as *mut *const rt::Table) = rt::table!(TYPESWITCH_TEST_SIMPLE_TEST_VTABLE);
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

rt::forward!(TypeswitchTestSimpleTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);
