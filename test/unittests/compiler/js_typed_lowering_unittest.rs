// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/js-typed-lowering-unittest.cc

use crate::lib::__math::traits::isnan_f64;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_1f06_b1f06, __Cr_unique_ptr_48bb_148bb, __Cr_unique_ptr_9ffd_69ffd, __Cr_unique_ptr_c394_9c394,
    make_unique_T_712, unique_ptr_0457, unique_ptr_0738, unique_ptr_17db, unique_ptr_1f09, unique_ptr_237b,
    unique_ptr_239f, unique_ptr_2550, unique_ptr_329a, unique_ptr_4bf9, unique_ptr_4d17, unique_ptr_5510,
    unique_ptr_55e6, unique_ptr_58ce, unique_ptr_6086, unique_ptr_61de, unique_ptr_6596, unique_ptr_67b7,
    unique_ptr_6ed7, unique_ptr_7129, unique_ptr_8cd1, unique_ptr_8d43, unique_ptr_8f48, unique_ptr_9519,
    unique_ptr_9b68, unique_ptr_9c77, unique_ptr_a7b1, unique_ptr_a839, unique_ptr_a8dc, unique_ptr_c008,
    unique_ptr_c3b9, unique_ptr_c596, unique_ptr_c6a1, unique_ptr_cd33, unique_ptr_d991, unique_ptr_d9be,
    unique_ptr_dad0, unique_ptr_f56f, unique_ptr_fb96, unique_ptr_fd94,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::__Cr_vector_Node_ptr_6063a;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{
    CmpLTImpl_i32_i32, V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_88ed3,
    base_CmpEQImpl_T_T_424_a67a9, base_CmpEQImpl_T_T_424_c67f9, base_CmpEQImpl_T_T_424_eb435,
};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, machine_representation};
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::common::globals::branch_hint;
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, HeapConstantOf, SparseInputMask, branch_semantics};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::{OutputFrameStateCombine, frame_state_type};
use crate::src::compiler::graph_reducer::{AdvancedReducer_Editor, GraphReducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_operator::{JSOperator, JSOperatorBuilder};
use crate::src::compiler::js_typed_lowering::JSTypedLowering;
use crate::src::compiler::machine_operator::{MachineOperatorBuilder, MachineOperatorBuilder_AlignmentRequirements};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::ObserveNodeManager;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcode_Value};
use crate::src::compiler::operator::{OpEqualTo_f64, OpHash_f64, OpParameter, Operator};
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::simplified_operator::{FieldAccess, SimplifiedOperatorBuilder};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_typer::Typer;
use crate::src::compiler::turbofan_types::Type;
use crate::src::copies::base::logging::CmpNEImpl_Node_ptr_Node_ptr;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::{FastD2I, FastD2UI};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::Context;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::TheHole;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::type_hints::compare_operation_hint;
use crate::src::utils::utils::{BytecodeOffset, FeedbackSlot};
use crate::src::zone::zone::Zone;
use crate::test_::common::copies::src::base::logging::CmpEQImpl_f64_f64;
use crate::test_::unittests::compiler::graph_unittest::{GraphTest, TypedGraphTest};
use crate::test_::unittests::compiler::js_heap_broker_base::JSHeapBrokerTestBase;
use crate::test_::unittests::compiler::node_test_utils::{
    IsHeapConstant, IsLoadField, IsNumberConstant, IsNumberShiftLeft, IsNumberShiftRight, IsNumberShiftRightLogical,
    IsPhi, IsPlainPrimitiveToNumber, IsReferenceEqual, IsSelect, IsStoreField, IsStringConcat, IsStringLength,
};
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_b471;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::MakePredicateFormatterFromMatcher_Matcher_Node_ptr;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_JSTypedLoweringTest, GetTypeId_TestWithNativeContextAndZone,
};
use crate::test_::unittests::test_utils::{
    TestWithNativeContext, WithDefaultPlatformMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
    WithZoneMixin,
};
use crate::testing::gmock_support::{BitEq, BitEqMatcherP};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    MatcherBaseImpl_BitEqMatcherP_f64, PredicateFormatterFromMatcher_Matcher_Node_ptr, unused__,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

pub static kIndices: rt::Const<[usize; 5]> = rt::Const::new([0, 1, 42, 100, 1024]);

pub static kJSTypes: rt::Late<[Type; 6]> = rt::Late::zeroed();

pub unsafe fn start_kJSTypes() {
    *kJSTypes.start() =
        [Type::Undefined(), Type::Null(), Type::Boolean(), Type::Number(), Type::String_(), Type::Object()];
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest {
    pub base: TypedGraphTest,
    pub javascript_: JSOperatorBuilder,
    pub deps_: CompilationDependencies,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTest),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTest),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTest),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTest),
    pub Setup: unsafe fn(*mut JSTypedLoweringTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTest_VTABLE: rt::Const<(rt::VTable<JSTypedLoweringTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSTypedLoweringTest_vtable {
            destroy: JSTypedLoweringTest::dtor,
            delete: |p0| unsafe {
                JSTypedLoweringTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl JSTypedLoweringTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypedGraphTest::ctor(this as *mut TypedGraphTest, 3);
        *(this as *mut *const rt::Table) = &raw const JSTypedLoweringTest_VTABLE.0.0.slots as *const rt::Table;
        JSOperatorBuilder::ctor(
            &raw mut (*this).javascript_,
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
        );
        CompilationDependencies::ctor(
            &raw mut (*this).deps_,
            GraphTest::broker(this as *mut GraphTest),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const JSTypedLoweringTest_VTABLE.0.0.slots as *const rt::Table;
        CompilationDependencies::dtor(&raw mut (*this).deps_);
        TypedGraphTest::dtor(this as *mut TypedGraphTest);
    }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(machine, MachineOperatorBuilder);
        MachineOperatorBuilder::ctor(
            machine,
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
        rt::local!(simplified, SimplifiedOperatorBuilder);
        SimplifiedOperatorBuilder::ctor(
            simplified,
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
        );
        rt::local!(jsgraph, JSGraph);
        JSGraph::ctor(
            jsgraph,
            TestWithNativeContext::isolate::<WithDefaultPlatformMixin<Test>, 0>(this as *const TestWithNativeContext),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            Self::javascript(this),
            simplified,
            machine,
        );
        let _jsgraph = rt::guard(jsgraph);
        rt::local!(graph_reducer, GraphReducer);
        GraphReducer::ctor(
            graph_reducer,
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::tick_counter(this as *mut GraphTest),
            GraphTest::broker(this as *mut GraphTest),
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<ObserveNodeManager>(),
        );
        let _graph_reducer = rt::guard(graph_reducer);
        rt::local!(reducer, JSTypedLowering);
        JSTypedLowering::ctor(
            reducer,
            graph_reducer as *mut AdvancedReducer_Editor,
            jsgraph,
            GraphTest::broker(this as *mut GraphTest),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
        );
        JSTypedLowering::Reduce(reducer, node)
    }

    #[inline]
    pub unsafe fn javascript(this: *mut Self) -> *mut JSOperatorBuilder { &raw mut (*this).javascript_ }
}

// -----------------------------------------------------------------------------
// JSToName

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSToNameWithString_Test {
    pub base: JSTypedLoweringTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSToNameWithString_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTest_JSToNameWithString_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTest_JSToNameWithString_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTest_JSToNameWithString_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTest_JSToNameWithString_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTest_JSToNameWithString_Test),
    pub Setup: unsafe fn(*mut JSTypedLoweringTest_JSToNameWithString_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTest_JSToNameWithString_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTest_JSToNameWithString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTest_JSToNameWithString_Test_vtable {
        destroy: JSTypedLoweringTest_JSToNameWithString_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTest_JSToNameWithString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTest_JSToNameWithString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTest_JSToNameWithString_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSTypedLoweringTest::ctor(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTest_JSToNameWithString_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // JSToName
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let input = GraphTest::Parameter_Type(this as *mut GraphTest, Type::String_(), 0);
        let context = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 1);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSTypedLoweringTest::Reduce(
            this as *mut JSTypedLoweringTest,
            TFGraph::NewNode_Node_ptr_6ece(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::ToName(JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest)),
                input,
                context,
                GraphTest::EmptyFrameState(this as *mut GraphTest),
                effect,
                control,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        84,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"input".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const input,
                &r.replacement(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                        85,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static JSTypedLoweringTest_JSToNameWithString_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTest_JSToNameWithString_Test_test_info_() {
    *JSTypedLoweringTest_JSToNameWithString_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4d17);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSToNameWithString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    77,
                );
                t_2.live()
            },
            GetTypeId_JSTypedLoweringTest(),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                77,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                77,
            ),
            unique_ptr_4d17::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTest_JSToNameWithString_Test>>(
                    TestFactoryImpl::<JSTypedLoweringTest_JSToNameWithString_Test>::internal_new_fb0e4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTest_JSToNameWithString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTypedLoweringTest::dtor(this as *mut JSTypedLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSToNameWithSymbol_Test {
    pub base: JSTypedLoweringTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSToNameWithSymbol_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTest_JSToNameWithSymbol_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTest_JSToNameWithSymbol_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTest_JSToNameWithSymbol_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTest_JSToNameWithSymbol_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTest_JSToNameWithSymbol_Test),
    pub Setup: unsafe fn(*mut JSTypedLoweringTest_JSToNameWithSymbol_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTest_JSToNameWithSymbol_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTest_JSToNameWithSymbol_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTest_JSToNameWithSymbol_Test_vtable {
        destroy: JSTypedLoweringTest_JSToNameWithSymbol_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTest_JSToNameWithSymbol_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTest_JSToNameWithSymbol_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTest_JSToNameWithSymbol_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSTypedLoweringTest::ctor(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTest_JSToNameWithSymbol_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let input = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Symbol(), 0);
        let context = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 1);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSTypedLoweringTest::Reduce(
            this as *mut JSTypedLoweringTest,
            TFGraph::NewNode_Node_ptr_6ece(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::ToName(JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest)),
                input,
                context,
                GraphTest::EmptyFrameState(this as *mut GraphTest),
                effect,
                control,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        95,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"input".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const input,
                &r.replacement(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                        96,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static JSTypedLoweringTest_JSToNameWithSymbol_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTest_JSToNameWithSymbol_Test_test_info_() {
    *JSTypedLoweringTest_JSToNameWithSymbol_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_67b7);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSToNameWithSymbol".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    88,
                );
                t_2.live()
            },
            GetTypeId_JSTypedLoweringTest(),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                88,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                88,
            ),
            unique_ptr_67b7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTest_JSToNameWithSymbol_Test>>(
                    TestFactoryImpl::<JSTypedLoweringTest_JSToNameWithSymbol_Test>::internal_new_19e18(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTest_JSToNameWithSymbol_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTypedLoweringTest::dtor(this as *mut JSTypedLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSToNameWithAny_Test {
    pub base: JSTypedLoweringTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSToNameWithAny_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTest_JSToNameWithAny_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTest_JSToNameWithAny_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTest_JSToNameWithAny_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTest_JSToNameWithAny_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTest_JSToNameWithAny_Test),
    pub Setup: unsafe fn(*mut JSTypedLoweringTest_JSToNameWithAny_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTest_JSToNameWithAny_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTest_JSToNameWithAny_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTest_JSToNameWithAny_Test_vtable {
        destroy: JSTypedLoweringTest_JSToNameWithAny_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTest_JSToNameWithAny_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTest_JSToNameWithAny_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTest_JSToNameWithAny_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSTypedLoweringTest::ctor(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTest_JSToNameWithAny_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let input = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let context = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 1);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSTypedLoweringTest::Reduce(
            this as *mut JSTypedLoweringTest,
            TFGraph::NewNode_Node_ptr_6ece(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::ToName(JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest)),
                input,
                context,
                GraphTest::EmptyFrameState(this as *mut GraphTest),
                effect,
                control,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        106,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
    }
}

pub static JSTypedLoweringTest_JSToNameWithAny_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTest_JSToNameWithAny_Test_test_info_() {
    *JSTypedLoweringTest_JSToNameWithAny_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_fb96);
            string::ctor_0(t_1.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"JSToNameWithAny".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        99,
                    );
                    t_2.live()
                },
                GetTypeId_JSTypedLoweringTest(),
                SuiteApiResolver::<JSTypedLoweringTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                    99,
                ),
                SuiteApiResolver::<JSTypedLoweringTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                    99,
                ),
                unique_ptr_fb96::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTest_JSToNameWithAny_Test>>(
                        TestFactoryImpl::<JSTypedLoweringTest_JSToNameWithAny_Test>::internal_new_69049(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl JSTypedLoweringTest_JSToNameWithAny_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTypedLoweringTest::dtor(this as *mut JSTypedLoweringTest); }
}

// -----------------------------------------------------------------------------
// JSToNumber

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSToNumberWithPlainPrimitive_Test {
    pub base: JSTypedLoweringTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSToNumberWithPlainPrimitive_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTest_JSToNumberWithPlainPrimitive_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTest_JSToNumberWithPlainPrimitive_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTest_JSToNumberWithPlainPrimitive_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTest_JSToNumberWithPlainPrimitive_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTest_JSToNumberWithPlainPrimitive_Test),
    pub Setup: unsafe fn(
        *mut JSTypedLoweringTest_JSToNumberWithPlainPrimitive_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTest_JSToNumberWithPlainPrimitive_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTest_JSToNumberWithPlainPrimitive_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTest_JSToNumberWithPlainPrimitive_Test_vtable {
        destroy: JSTypedLoweringTest_JSToNumberWithPlainPrimitive_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTest_JSToNumberWithPlainPrimitive_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTest_JSToNumberWithPlainPrimitive_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTest_JSToNumberWithPlainPrimitive_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSTypedLoweringTest::ctor(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTest_JSToNumberWithPlainPrimitive_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // JSToNumber
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let input = GraphTest::Parameter_Type(this as *mut GraphTest, Type::PlainPrimitive(), 0);
        let context = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 1);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSTypedLoweringTest::Reduce(
            this as *mut JSTypedLoweringTest,
            TFGraph::NewNode_Node_ptr_6ece(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::ToNumber(JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest)),
                input,
                context,
                GraphTest::EmptyFrameState(this as *mut GraphTest),
                effect,
                control,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        120,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_7, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_6, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsPlainPrimitiveToNumber(t_6.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_7.p(), input);
                        t_7.live()
                    });
                    t_6.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                        121,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

pub static JSTypedLoweringTest_JSToNumberWithPlainPrimitive_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTest_JSToNumberWithPlainPrimitive_Test_test_info_() {
    *JSTypedLoweringTest_JSToNumberWithPlainPrimitive_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_61de);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSToNumberWithPlainPrimitive".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    112,
                );
                t_2.live()
            },
            GetTypeId_JSTypedLoweringTest(),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                112,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                112,
            ),
            unique_ptr_61de::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTest_JSToNumberWithPlainPrimitive_Test>>(
                    TestFactoryImpl::<JSTypedLoweringTest_JSToNumberWithPlainPrimitive_Test>::internal_new_77aad(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTest_JSToNumberWithPlainPrimitive_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTypedLoweringTest::dtor(this as *mut JSTypedLoweringTest); }
}

// -----------------------------------------------------------------------------
// JSToObject

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSToObjectWithAny_Test {
    pub base: JSTypedLoweringTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSToObjectWithAny_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTest_JSToObjectWithAny_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTest_JSToObjectWithAny_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTest_JSToObjectWithAny_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTest_JSToObjectWithAny_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTest_JSToObjectWithAny_Test),
    pub Setup: unsafe fn(*mut JSTypedLoweringTest_JSToObjectWithAny_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTest_JSToObjectWithAny_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTest_JSToObjectWithAny_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTest_JSToObjectWithAny_Test_vtable {
        destroy: JSTypedLoweringTest_JSToObjectWithAny_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTest_JSToObjectWithAny_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTest_JSToObjectWithAny_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTest_JSToObjectWithAny_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSTypedLoweringTest::ctor(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTest_JSToObjectWithAny_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // JSToObject
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let input = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let context = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 1);
        let frame_state = GraphTest::EmptyFrameState(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSTypedLoweringTest::Reduce(
            this as *mut JSTypedLoweringTest,
            TFGraph::NewNode_Node_ptr_6ece(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::ToObject(JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest)),
                input,
                context,
                frame_state,
                effect,
                control,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        137,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_7, Matcher<MachineRepresentation, MachineRepresentation>);
                rt::temp!(t_8, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_9, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_10, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_6, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsPhi(
                        t_6.p(),
                        {
                            Matcher::<MachineRepresentation, MachineRepresentation>::ctor_MachineRepresentation(
                                t_7.p(),
                                machine_representation::kTagged,
                            );
                            t_7.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_8.p(), unused__.p());
                            t_8.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_9.p(), unused__.p());
                            t_9.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_10.p(), unused__.p());
                            t_10.live()
                        },
                    );
                    t_6.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static JSTypedLoweringTest_JSToObjectWithAny_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTest_JSToObjectWithAny_Test_test_info_() {
    *JSTypedLoweringTest_JSToObjectWithAny_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7129);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSToObjectWithAny".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    129,
                );
                t_2.live()
            },
            GetTypeId_JSTypedLoweringTest(),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                129,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                129,
            ),
            unique_ptr_7129::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTest_JSToObjectWithAny_Test>>(
                    TestFactoryImpl::<JSTypedLoweringTest_JSToObjectWithAny_Test>::internal_new_8b195(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTest_JSToObjectWithAny_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTypedLoweringTest::dtor(this as *mut JSTypedLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSToObjectWithReceiver_Test {
    pub base: JSTypedLoweringTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSToObjectWithReceiver_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTest_JSToObjectWithReceiver_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTest_JSToObjectWithReceiver_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTest_JSToObjectWithReceiver_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTest_JSToObjectWithReceiver_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTest_JSToObjectWithReceiver_Test),
    pub Setup:
        unsafe fn(*mut JSTypedLoweringTest_JSToObjectWithReceiver_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTest_JSToObjectWithReceiver_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTest_JSToObjectWithReceiver_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTest_JSToObjectWithReceiver_Test_vtable {
        destroy: JSTypedLoweringTest_JSToObjectWithReceiver_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTest_JSToObjectWithReceiver_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTest_JSToObjectWithReceiver_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTest_JSToObjectWithReceiver_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSTypedLoweringTest::ctor(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTest_JSToObjectWithReceiver_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let input = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Receiver(), 0);
        let context = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 1);
        let frame_state = GraphTest::EmptyFrameState(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSTypedLoweringTest::Reduce(
            this as *mut JSTypedLoweringTest,
            TFGraph::NewNode_Node_ptr_6ece(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::ToObject(JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest)),
                input,
                context,
                frame_state,
                effect,
                control,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        150,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"input".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const input,
                &r.replacement(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                        151,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static JSTypedLoweringTest_JSToObjectWithReceiver_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTest_JSToObjectWithReceiver_Test_test_info_() {
    *JSTypedLoweringTest_JSToObjectWithReceiver_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_55e6);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSToObjectWithReceiver".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    142,
                );
                t_2.live()
            },
            GetTypeId_JSTypedLoweringTest(),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                142,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                142,
            ),
            unique_ptr_55e6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTest_JSToObjectWithReceiver_Test>>(
                    TestFactoryImpl::<JSTypedLoweringTest_JSToObjectWithReceiver_Test>::internal_new_61d52(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTest_JSToObjectWithReceiver_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTypedLoweringTest::dtor(this as *mut JSTypedLoweringTest); }
}

// -----------------------------------------------------------------------------
// JSToString

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSToStringWithBoolean_Test {
    pub base: JSTypedLoweringTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSToStringWithBoolean_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTest_JSToStringWithBoolean_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTest_JSToStringWithBoolean_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTest_JSToStringWithBoolean_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTest_JSToStringWithBoolean_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTest_JSToStringWithBoolean_Test),
    pub Setup:
        unsafe fn(*mut JSTypedLoweringTest_JSToStringWithBoolean_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTest_JSToStringWithBoolean_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTest_JSToStringWithBoolean_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTest_JSToStringWithBoolean_Test_vtable {
        destroy: JSTypedLoweringTest_JSToStringWithBoolean_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTest_JSToStringWithBoolean_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTest_JSToStringWithBoolean_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTest_JSToStringWithBoolean_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSTypedLoweringTest::ctor(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTest_JSToStringWithBoolean_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // JSToString
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let input = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Boolean(), 0);
        let context = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 1);
        let frame_state = GraphTest::EmptyFrameState(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSTypedLoweringTest::Reduce(
            this as *mut JSTypedLoweringTest,
            TFGraph::NewNode_Node_ptr_6ece(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::ToString(JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest)),
                input,
                context,
                frame_state,
                effect,
                control,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        167,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_7, Matcher<MachineRepresentation, MachineRepresentation>);
                rt::temp!(t_8, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_9, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_10, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_6, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsSelect(
                        t_6.p(),
                        {
                            Matcher::<MachineRepresentation, MachineRepresentation>::ctor_MachineRepresentation(
                                t_7.p(),
                                machine_representation::kTagged,
                            );
                            t_7.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_8.p(), input);
                            t_8.live()
                        },
                        {
                            IsHeapConstant(
                                t_9.p(),
                                Handle::<HeapObject>::new_T_172::<InternalizedString>(
                                    FactoryBase::<Factory>::internal_true_string_f8266(
                                        TestWithNativeContext::factory::<WithDefaultPlatformMixin<Test>>(
                                            this as *const TestWithNativeContext,
                                        ) as *mut FactoryBase<Factory>,
                                    ),
                                ),
                            );
                            t_9.live()
                        },
                        {
                            IsHeapConstant(
                                t_10.p(),
                                Handle::<HeapObject>::new_T_172::<InternalizedString>(
                                    FactoryBase::<Factory>::internal_false_string_6386e(
                                        TestWithNativeContext::factory::<WithDefaultPlatformMixin<Test>>(
                                            this as *const TestWithNativeContext,
                                        ) as *mut FactoryBase<Factory>,
                                    ),
                                ),
                            );
                            t_10.live()
                        },
                    );
                    t_6.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                        171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static JSTypedLoweringTest_JSToStringWithBoolean_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTest_JSToStringWithBoolean_Test_test_info_() {
    *JSTypedLoweringTest_JSToStringWithBoolean_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a7b1);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSToStringWithBoolean".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    159,
                );
                t_2.live()
            },
            GetTypeId_JSTypedLoweringTest(),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                159,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                159,
            ),
            unique_ptr_a7b1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTest_JSToStringWithBoolean_Test>>(
                    TestFactoryImpl::<JSTypedLoweringTest_JSToStringWithBoolean_Test>::internal_new_f498e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTest_JSToStringWithBoolean_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTypedLoweringTest::dtor(this as *mut JSTypedLoweringTest); }
}

// -----------------------------------------------------------------------------
// JSStrictEqual

pub unsafe fn FeedbackSourceWithOneBinarySlot(R: *mut JSTypedLoweringTest) -> FeedbackSource {
    rt::local!(v_1, FeedbackSource);
    FeedbackSource::ctor_Handle_FeedbackVector(
        v_1,
        FeedbackVector::NewWithOneBinarySlotForTesting(
            WithZoneMixin::<TestWithNativeContext>::zone(R as *mut WithZoneMixin<TestWithNativeContext>),
            TestWithNativeContext::isolate::<WithDefaultPlatformMixin<Test>, 0>(R as *const TestWithNativeContext),
        ),
        FeedbackSlot::new_i32(0),
    );
    *v_1
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSStrictEqualWithTheHole_Test {
    pub base: JSTypedLoweringTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSStrictEqualWithTheHole_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTest_JSStrictEqualWithTheHole_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTest_JSStrictEqualWithTheHole_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTest_JSStrictEqualWithTheHole_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTest_JSStrictEqualWithTheHole_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTest_JSStrictEqualWithTheHole_Test),
    pub Setup:
        unsafe fn(*mut JSTypedLoweringTest_JSStrictEqualWithTheHole_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTest_JSStrictEqualWithTheHole_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTest_JSStrictEqualWithTheHole_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTest_JSStrictEqualWithTheHole_Test_vtable {
        destroy: JSTypedLoweringTest_JSStrictEqualWithTheHole_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTest_JSStrictEqualWithTheHole_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTest_JSStrictEqualWithTheHole_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTest_JSStrictEqualWithTheHole_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSTypedLoweringTest::ctor(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTest_JSStrictEqualWithTheHole_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let the_hole = GraphTest::HeapConstantHole(
            this as *mut GraphTest,
            &Handle::<HeapObject>::new_T_172::<TheHole>(FactoryBase::<Factory>::internal_the_hole_value_53af7(
                TestWithNativeContext::factory::<WithDefaultPlatformMixin<Test>>(this as *const TestWithNativeContext)
                    as *mut FactoryBase<Factory>,
            )),
        );
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        for type_ in rt::values_in(kJSTypes.p()) {
            let mut type_done = false;
            while !type_done {
                {
                    rt::local!(gtest_trace_193, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_193,
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            193,
                            Message::op_shl_Type(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<5>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"type".as_ptr() as *const [i8; 5],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                type_,
                            ),
                        );
                    }
                    let _gtest_trace_193 = rt::guard(gtest_trace_193);
                    while !type_done {
                        let lhs = GraphTest::Parameter_Type(this as *mut GraphTest, type_, 0);
                        let r = JSTypedLoweringTest::Reduce(
                            this as *mut JSTypedLoweringTest,
                            TFGraph::NewNode_Node_ptr_6ece(
                                GraphTest::graph(this as *mut GraphTest),
                                JSOperatorBuilder::StrictEqual(
                                    JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest),
                                    compare_operation_hint::kNone,
                                ),
                                lhs,
                                the_hole,
                                context,
                                effect,
                                control,
                            ),
                        );
                        {
                            let mut gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                                expected_result: false,
                            };
                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_2, Message);
                                    rt::temp!(t_5, string);
                                    rt::temp!(t_4, AssertHelper);
                                    Message::ctor(t_2.p());
                                    let a_3 = t_2.live() as *const Message;
                                    AssertHelper::ctor_string_view(
                                        t_4.p(),
                                        TestPartResult::kFatalFailure,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc"
                                                .as_ptr(),
                                            __size_: 59,
                                            _of: std::marker::PhantomData,
                                        },
                                        198,
                                        string::to_string_view({
                                            GetBoolAssertionFailureMessage(
                                                t_5.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"r.Changed()".as_ptr(),
                                                c"true".as_ptr(),
                                                c"false".as_ptr(),
                                            );
                                            t_5.live()
                                        }),
                                    );
                                    AssertHelper::op_assign(t_4.live(), a_3);
                                }
                                return;
                            }
                        }
                        type_done = true;
                    }
                }
            }
        }
    }
}

pub static JSTypedLoweringTest_JSStrictEqualWithTheHole_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTest_JSStrictEqualWithTheHole_Test_test_info_() {
    *JSTypedLoweringTest_JSStrictEqualWithTheHole_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9ffd_69ffd);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSStrictEqualWithTheHole".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    188,
                );
                t_2.live()
            },
            GetTypeId_JSTypedLoweringTest(),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                188,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                188,
            ),
            __Cr_unique_ptr_9ffd_69ffd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTest_JSStrictEqualWithTheHole_Test>>(
                    TestFactoryImpl::<JSTypedLoweringTest_JSStrictEqualWithTheHole_Test>::internal_new_6a25e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTest_JSStrictEqualWithTheHole_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTypedLoweringTest::dtor(this as *mut JSTypedLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSStrictEqualWithUnique_Test {
    pub base: JSTypedLoweringTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSStrictEqualWithUnique_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTest_JSStrictEqualWithUnique_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTest_JSStrictEqualWithUnique_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTest_JSStrictEqualWithUnique_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTest_JSStrictEqualWithUnique_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTest_JSStrictEqualWithUnique_Test),
    pub Setup:
        unsafe fn(*mut JSTypedLoweringTest_JSStrictEqualWithUnique_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTest_JSStrictEqualWithUnique_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTest_JSStrictEqualWithUnique_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTest_JSStrictEqualWithUnique_Test_vtable {
        destroy: JSTypedLoweringTest_JSStrictEqualWithUnique_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTest_JSStrictEqualWithUnique_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTest_JSStrictEqualWithUnique_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTest_JSStrictEqualWithUnique_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSTypedLoweringTest::ctor(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTest_JSStrictEqualWithUnique_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let lhs = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Unique(), 0);
        let rhs = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Unique(), 1);
        let context = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 2);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSTypedLoweringTest::Reduce(
            this as *mut JSTypedLoweringTest,
            TFGraph::NewNode_Node_ptr_6ece(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::StrictEqual(
                    JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest),
                    compare_operation_hint::kNone,
                ),
                lhs,
                rhs,
                context,
                effect,
                control,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        212,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_7, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_8, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_6, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsReferenceEqual(
                        t_6.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_7.p(), lhs);
                            t_7.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_8.p(), rhs);
                            t_8.live()
                        },
                    );
                    t_6.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                        213,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static JSTypedLoweringTest_JSStrictEqualWithUnique_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTest_JSStrictEqualWithUnique_Test_test_info_() {
    *JSTypedLoweringTest_JSStrictEqualWithUnique_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_17db);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSStrictEqualWithUnique".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    203,
                );
                t_2.live()
            },
            GetTypeId_JSTypedLoweringTest(),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                203,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                203,
            ),
            unique_ptr_17db::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTest_JSStrictEqualWithUnique_Test>>(
                    TestFactoryImpl::<JSTypedLoweringTest_JSStrictEqualWithUnique_Test>::internal_new_57a2c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTest_JSStrictEqualWithUnique_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTypedLoweringTest::dtor(this as *mut JSTypedLoweringTest); }
}

// -----------------------------------------------------------------------------
// JSShiftLeft

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSShiftLeftWithSigned32AndConstant_Test {
    pub base: JSTypedLoweringTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSShiftLeftWithSigned32AndConstant_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTest_JSShiftLeftWithSigned32AndConstant_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTest_JSShiftLeftWithSigned32AndConstant_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTest_JSShiftLeftWithSigned32AndConstant_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTest_JSShiftLeftWithSigned32AndConstant_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTest_JSShiftLeftWithSigned32AndConstant_Test),
    pub Setup: unsafe fn(
        *mut JSTypedLoweringTest_JSShiftLeftWithSigned32AndConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTest_JSShiftLeftWithSigned32AndConstant_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTest_JSShiftLeftWithSigned32AndConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTest_JSShiftLeftWithSigned32AndConstant_Test_vtable {
        destroy: JSTypedLoweringTest_JSShiftLeftWithSigned32AndConstant_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTest_JSShiftLeftWithSigned32AndConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTest_JSShiftLeftWithSigned32AndConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTest_JSShiftLeftWithSigned32AndConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSTypedLoweringTest::ctor(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTest_JSShiftLeftWithSigned32AndConstant_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // JSShiftLeft
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let lhs = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Signed32(), 0);
        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let mut rhs_i: f64 = 0.0;
        while rhs_i <= 31.0 {
            let mut rhs_done = false;
            while !rhs_done {
                let rhs = rhs_i;
                while !rhs_done {
                    {
                        rt::local!(gtest_trace_226, ScopedTrace);
                        {
                            rt::temp!(t_1, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_226,
                                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                                226,
                                Message::op_shl_f64(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<4>(
                                            {
                                                Message::ctor(t_1.p());
                                                t_1.live()
                                            },
                                            c"rhs".as_ptr() as *const [i8; 4],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    rhs,
                                ),
                            );
                        }
                        let _gtest_trace_226 = rt::guard(gtest_trace_226);
                        while !rhs_done {
                            let r = JSTypedLoweringTest::Reduce(
                                this as *mut JSTypedLoweringTest,
                                TFGraph::NewNode_Node_ptr_c434(
                                    GraphTest::graph(this as *mut GraphTest),
                                    JSOperatorBuilder::ShiftLeft(
                                        JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest),
                                        &FeedbackSourceWithOneBinarySlot(this as *mut JSTypedLoweringTest),
                                    ),
                                    lhs,
                                    GraphTest::NumberConstant(this as *mut GraphTest, rhs),
                                    feedback,
                                    context,
                                    GraphTest::EmptyFrameState(this as *mut GraphTest),
                                    effect,
                                    control,
                                ),
                            );
                            {
                                let mut gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::new_bool_0(r.Changed()),
                                    expected_result: true,
                                };
                                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t_2, Message);
                                        rt::temp!(t_5, string);
                                        rt::temp!(t_4, AssertHelper);
                                        Message::ctor(t_2.p());
                                        let a_3 = t_2.live() as *const Message;
                                        AssertHelper::ctor_string_view(
                                            t_4.p(),
                                            TestPartResult::kFatalFailure,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc"
                                                    .as_ptr(),
                                                __size_: 59,
                                                _of: std::marker::PhantomData,
                                            },
                                            231,
                                            string::to_string_view({
                                                GetBoolAssertionFailureMessage(
                                                    t_5.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"r.Changed()".as_ptr(),
                                                    c"false".as_ptr(),
                                                    c"true".as_ptr(),
                                                );
                                                t_5.live()
                                            }),
                                        );
                                        AssertHelper::op_assign(t_4.live(), a_3);
                                    }
                                    return;
                                }
                            }
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                {
                                    rt::temp!(t_8, Matcher<*mut Node, *mut Node>);
                                    let mut t_11 = rt::room!(BitEqMatcherP<f64>);
                                    rt::temp!(t_10, Matcher<f64, f64>);
                                    rt::temp!(t_9, Matcher<*mut Node, *mut Node>);
                                    rt::temp!(t_7, Matcher<*mut Node, *mut Node>);
                                    rt::temp!(t_6, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                                    MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_6.p(), {
                                        IsNumberShiftLeft(
                                            t_7.p(),
                                            {
                                                Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_8.p(), lhs);
                                                t_8.live()
                                            },
                                            {
                                                IsNumberConstant(t_9.p(), {
                                                    MatcherBaseImpl_BitEqMatcherP_f64::to_Matcher_f64_f64(t_10.p(), {
                                                        t_11 = BitEq::<f64>(rhs);
                                                        &raw const t_11.base
                                                    });
                                                    t_10.live()
                                                });
                                                t_9.live()
                                            },
                                        );
                                        t_7.live()
                                    });
                                    PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_6.live(), c"r.replacement()".as_ptr(), &r.replacement());
                                }
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_12, Message);
                                        rt::temp!(t_14, AssertHelper);
                                        Message::ctor(t_12.p());
                                        let a_13 = t_12.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_14.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                                            233,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_14.live(), a_13);
                                    }
                                }
                            }
                            rhs_done = true;
                        }
                    }
                }
            }
            rhs_i = rhs_i + 1.0;
        }
    }
}

pub static JSTypedLoweringTest_JSShiftLeftWithSigned32AndConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTest_JSShiftLeftWithSigned32AndConstant_Test_test_info_() {
    *JSTypedLoweringTest_JSShiftLeftWithSigned32AndConstant_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_239f);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSShiftLeftWithSigned32AndConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    220,
                );
                t_2.live()
            },
            GetTypeId_JSTypedLoweringTest(),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                220,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                220,
            ),
            unique_ptr_239f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<JSTypedLoweringTest_JSShiftLeftWithSigned32AndConstant_Test>,
                >(TestFactoryImpl::<
                    JSTypedLoweringTest_JSShiftLeftWithSigned32AndConstant_Test,
                >::internal_new_0f456());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTest_JSShiftLeftWithSigned32AndConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTypedLoweringTest::dtor(this as *mut JSTypedLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSShiftLeftWithSigned32AndUnsigned32_Test {
    pub base: JSTypedLoweringTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSShiftLeftWithSigned32AndUnsigned32_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTest_JSShiftLeftWithSigned32AndUnsigned32_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTest_JSShiftLeftWithSigned32AndUnsigned32_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTest_JSShiftLeftWithSigned32AndUnsigned32_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTest_JSShiftLeftWithSigned32AndUnsigned32_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTest_JSShiftLeftWithSigned32AndUnsigned32_Test),
    pub Setup: unsafe fn(
        *mut JSTypedLoweringTest_JSShiftLeftWithSigned32AndUnsigned32_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTest_JSShiftLeftWithSigned32AndUnsigned32_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTest_JSShiftLeftWithSigned32AndUnsigned32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTest_JSShiftLeftWithSigned32AndUnsigned32_Test_vtable {
        destroy: JSTypedLoweringTest_JSShiftLeftWithSigned32AndUnsigned32_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTest_JSShiftLeftWithSigned32AndUnsigned32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTest_JSShiftLeftWithSigned32AndUnsigned32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTest_JSShiftLeftWithSigned32AndUnsigned32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSTypedLoweringTest::ctor(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTest_JSShiftLeftWithSigned32AndUnsigned32_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let lhs = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Signed32(), 0);
        let rhs = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Unsigned32(), 0);
        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSTypedLoweringTest::Reduce(
            this as *mut JSTypedLoweringTest,
            TFGraph::NewNode_Node_ptr_c434(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::ShiftLeft(
                    JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest),
                    &FeedbackSourceWithOneBinarySlot(this as *mut JSTypedLoweringTest),
                ),
                lhs,
                rhs,
                feedback,
                context,
                GraphTest::EmptyFrameState(this as *mut GraphTest),
                effect,
                control,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        247,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_7, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_8, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_6, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsNumberShiftLeft(
                        t_6.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_7.p(), lhs);
                            t_7.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_8.p(), rhs);
                            t_8.live()
                        },
                    );
                    t_6.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                        248,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static JSTypedLoweringTest_JSShiftLeftWithSigned32AndUnsigned32_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTest_JSShiftLeftWithSigned32AndUnsigned32_Test_test_info_() {
    *JSTypedLoweringTest_JSShiftLeftWithSigned32AndUnsigned32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1f06_b1f06);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSShiftLeftWithSigned32AndUnsigned32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    237,
                );
                t_2.live()
            },
            GetTypeId_JSTypedLoweringTest(),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                237,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                237,
            ),
            __Cr_unique_ptr_1f06_b1f06::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<JSTypedLoweringTest_JSShiftLeftWithSigned32AndUnsigned32_Test>,
                >(TestFactoryImpl::<
                    JSTypedLoweringTest_JSShiftLeftWithSigned32AndUnsigned32_Test,
                >::internal_new_2fa67());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTest_JSShiftLeftWithSigned32AndUnsigned32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTypedLoweringTest::dtor(this as *mut JSTypedLoweringTest); }
}

// -----------------------------------------------------------------------------
// JSShiftRight

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSShiftRightWithSigned32AndConstant_Test {
    pub base: JSTypedLoweringTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSShiftRightWithSigned32AndConstant_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTest_JSShiftRightWithSigned32AndConstant_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTest_JSShiftRightWithSigned32AndConstant_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTest_JSShiftRightWithSigned32AndConstant_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTest_JSShiftRightWithSigned32AndConstant_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTest_JSShiftRightWithSigned32AndConstant_Test),
    pub Setup: unsafe fn(
        *mut JSTypedLoweringTest_JSShiftRightWithSigned32AndConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTest_JSShiftRightWithSigned32AndConstant_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTest_JSShiftRightWithSigned32AndConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTest_JSShiftRightWithSigned32AndConstant_Test_vtable {
        destroy: JSTypedLoweringTest_JSShiftRightWithSigned32AndConstant_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTest_JSShiftRightWithSigned32AndConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTest_JSShiftRightWithSigned32AndConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTest_JSShiftRightWithSigned32AndConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSTypedLoweringTest::ctor(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTest_JSShiftRightWithSigned32AndConstant_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // JSShiftRight
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let lhs = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Signed32(), 0);
        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let mut rhs_i: f64 = 0.0;
        while rhs_i <= 31.0 {
            let mut rhs_done = false;
            while !rhs_done {
                let rhs = rhs_i;
                while !rhs_done {
                    {
                        rt::local!(gtest_trace_262, ScopedTrace);
                        {
                            rt::temp!(t_1, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_262,
                                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                                262,
                                Message::op_shl_f64(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<4>(
                                            {
                                                Message::ctor(t_1.p());
                                                t_1.live()
                                            },
                                            c"rhs".as_ptr() as *const [i8; 4],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    rhs,
                                ),
                            );
                        }
                        let _gtest_trace_262 = rt::guard(gtest_trace_262);
                        while !rhs_done {
                            let r = JSTypedLoweringTest::Reduce(
                                this as *mut JSTypedLoweringTest,
                                TFGraph::NewNode_Node_ptr_c434(
                                    GraphTest::graph(this as *mut GraphTest),
                                    JSOperatorBuilder::ShiftRight(
                                        JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest),
                                        &FeedbackSourceWithOneBinarySlot(this as *mut JSTypedLoweringTest),
                                    ),
                                    lhs,
                                    GraphTest::NumberConstant(this as *mut GraphTest, rhs),
                                    feedback,
                                    context,
                                    GraphTest::EmptyFrameState(this as *mut GraphTest),
                                    effect,
                                    control,
                                ),
                            );
                            {
                                let mut gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::new_bool_0(r.Changed()),
                                    expected_result: true,
                                };
                                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t_2, Message);
                                        rt::temp!(t_5, string);
                                        rt::temp!(t_4, AssertHelper);
                                        Message::ctor(t_2.p());
                                        let a_3 = t_2.live() as *const Message;
                                        AssertHelper::ctor_string_view(
                                            t_4.p(),
                                            TestPartResult::kFatalFailure,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc"
                                                    .as_ptr(),
                                                __size_: 59,
                                                _of: std::marker::PhantomData,
                                            },
                                            267,
                                            string::to_string_view({
                                                GetBoolAssertionFailureMessage(
                                                    t_5.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"r.Changed()".as_ptr(),
                                                    c"false".as_ptr(),
                                                    c"true".as_ptr(),
                                                );
                                                t_5.live()
                                            }),
                                        );
                                        AssertHelper::op_assign(t_4.live(), a_3);
                                    }
                                    return;
                                }
                            }
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                {
                                    rt::temp!(t_8, Matcher<*mut Node, *mut Node>);
                                    let mut t_11 = rt::room!(BitEqMatcherP<f64>);
                                    rt::temp!(t_10, Matcher<f64, f64>);
                                    rt::temp!(t_9, Matcher<*mut Node, *mut Node>);
                                    rt::temp!(t_7, Matcher<*mut Node, *mut Node>);
                                    rt::temp!(t_6, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                                    MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_6.p(), {
                                        IsNumberShiftRight(
                                            t_7.p(),
                                            {
                                                Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_8.p(), lhs);
                                                t_8.live()
                                            },
                                            {
                                                IsNumberConstant(t_9.p(), {
                                                    MatcherBaseImpl_BitEqMatcherP_f64::to_Matcher_f64_f64(t_10.p(), {
                                                        t_11 = BitEq::<f64>(rhs);
                                                        &raw const t_11.base
                                                    });
                                                    t_10.live()
                                                });
                                                t_9.live()
                                            },
                                        );
                                        t_7.live()
                                    });
                                    PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_6.live(), c"r.replacement()".as_ptr(), &r.replacement());
                                }
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_12, Message);
                                        rt::temp!(t_14, AssertHelper);
                                        Message::ctor(t_12.p());
                                        let a_13 = t_12.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_14.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                                            269,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_14.live(), a_13);
                                    }
                                }
                            }
                            rhs_done = true;
                        }
                    }
                }
            }
            rhs_i = rhs_i + 1.0;
        }
    }
}

pub static JSTypedLoweringTest_JSShiftRightWithSigned32AndConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTest_JSShiftRightWithSigned32AndConstant_Test_test_info_() {
    *JSTypedLoweringTest_JSShiftRightWithSigned32AndConstant_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6086);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSShiftRightWithSigned32AndConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    256,
                );
                t_2.live()
            },
            GetTypeId_JSTypedLoweringTest(),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                256,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                256,
            ),
            unique_ptr_6086::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<JSTypedLoweringTest_JSShiftRightWithSigned32AndConstant_Test>,
                >(TestFactoryImpl::<
                    JSTypedLoweringTest_JSShiftRightWithSigned32AndConstant_Test,
                >::internal_new_2670f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTest_JSShiftRightWithSigned32AndConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTypedLoweringTest::dtor(this as *mut JSTypedLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSShiftRightWithSigned32AndUnsigned32_Test {
    pub base: JSTypedLoweringTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSShiftRightWithSigned32AndUnsigned32_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTest_JSShiftRightWithSigned32AndUnsigned32_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTest_JSShiftRightWithSigned32AndUnsigned32_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTest_JSShiftRightWithSigned32AndUnsigned32_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTest_JSShiftRightWithSigned32AndUnsigned32_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTest_JSShiftRightWithSigned32AndUnsigned32_Test),
    pub Setup: unsafe fn(
        *mut JSTypedLoweringTest_JSShiftRightWithSigned32AndUnsigned32_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTest_JSShiftRightWithSigned32AndUnsigned32_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTest_JSShiftRightWithSigned32AndUnsigned32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTest_JSShiftRightWithSigned32AndUnsigned32_Test_vtable {
        destroy: JSTypedLoweringTest_JSShiftRightWithSigned32AndUnsigned32_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTest_JSShiftRightWithSigned32AndUnsigned32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTest_JSShiftRightWithSigned32AndUnsigned32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTest_JSShiftRightWithSigned32AndUnsigned32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSTypedLoweringTest::ctor(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTest_JSShiftRightWithSigned32AndUnsigned32_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let lhs = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Signed32(), 0);
        let rhs = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Unsigned32(), 0);
        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSTypedLoweringTest::Reduce(
            this as *mut JSTypedLoweringTest,
            TFGraph::NewNode_Node_ptr_c434(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::ShiftRight(
                    JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest),
                    &FeedbackSourceWithOneBinarySlot(this as *mut JSTypedLoweringTest),
                ),
                lhs,
                rhs,
                feedback,
                context,
                GraphTest::EmptyFrameState(this as *mut GraphTest),
                effect,
                control,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        284,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_7, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_8, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_6, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsNumberShiftRight(
                        t_6.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_7.p(), lhs);
                            t_7.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_8.p(), rhs);
                            t_8.live()
                        },
                    );
                    t_6.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                        285,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static JSTypedLoweringTest_JSShiftRightWithSigned32AndUnsigned32_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTest_JSShiftRightWithSigned32AndUnsigned32_Test_test_info_() {
    *JSTypedLoweringTest_JSShiftRightWithSigned32AndUnsigned32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cd33);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSShiftRightWithSigned32AndUnsigned32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    274,
                );
                t_2.live()
            },
            GetTypeId_JSTypedLoweringTest(),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                274,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                274,
            ),
            unique_ptr_cd33::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<JSTypedLoweringTest_JSShiftRightWithSigned32AndUnsigned32_Test>,
                >(TestFactoryImpl::<
                    JSTypedLoweringTest_JSShiftRightWithSigned32AndUnsigned32_Test,
                >::internal_new_b8264());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTest_JSShiftRightWithSigned32AndUnsigned32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTypedLoweringTest::dtor(this as *mut JSTypedLoweringTest); }
}

// -----------------------------------------------------------------------------
// JSShiftRightLogical

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndConstant_Test {
    pub base: JSTypedLoweringTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndConstant_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndConstant_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndConstant_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndConstant_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndConstant_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndConstant_Test),
    pub Setup: unsafe fn(
        *mut JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndConstant_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndConstant_Test_vtable {
        destroy: JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndConstant_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSTypedLoweringTest::ctor(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndConstant_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // JSShiftRightLogical
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let lhs = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Unsigned32(), 0);
        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let mut rhs_i: f64 = 0.0;
        while rhs_i <= 31.0 {
            let mut rhs_done = false;
            while !rhs_done {
                let rhs = rhs_i;
                while !rhs_done {
                    {
                        rt::local!(gtest_trace_300, ScopedTrace);
                        {
                            rt::temp!(t_1, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_300,
                                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                                300,
                                Message::op_shl_f64(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<4>(
                                            {
                                                Message::ctor(t_1.p());
                                                t_1.live()
                                            },
                                            c"rhs".as_ptr() as *const [i8; 4],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    rhs,
                                ),
                            );
                        }
                        let _gtest_trace_300 = rt::guard(gtest_trace_300);
                        while !rhs_done {
                            let r = JSTypedLoweringTest::Reduce(
                                this as *mut JSTypedLoweringTest,
                                TFGraph::NewNode_Node_ptr_c434(
                                    GraphTest::graph(this as *mut GraphTest),
                                    JSOperatorBuilder::ShiftRightLogical(
                                        JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest),
                                        &FeedbackSourceWithOneBinarySlot(this as *mut JSTypedLoweringTest),
                                    ),
                                    lhs,
                                    GraphTest::NumberConstant(this as *mut GraphTest, rhs),
                                    feedback,
                                    context,
                                    GraphTest::EmptyFrameState(this as *mut GraphTest),
                                    effect,
                                    control,
                                ),
                            );
                            {
                                let mut gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::new_bool_0(r.Changed()),
                                    expected_result: true,
                                };
                                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t_2, Message);
                                        rt::temp!(t_5, string);
                                        rt::temp!(t_4, AssertHelper);
                                        Message::ctor(t_2.p());
                                        let a_3 = t_2.live() as *const Message;
                                        AssertHelper::ctor_string_view(
                                            t_4.p(),
                                            TestPartResult::kFatalFailure,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc"
                                                    .as_ptr(),
                                                __size_: 59,
                                                _of: std::marker::PhantomData,
                                            },
                                            305,
                                            string::to_string_view({
                                                GetBoolAssertionFailureMessage(
                                                    t_5.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"r.Changed()".as_ptr(),
                                                    c"false".as_ptr(),
                                                    c"true".as_ptr(),
                                                );
                                                t_5.live()
                                            }),
                                        );
                                        AssertHelper::op_assign(t_4.live(), a_3);
                                    }
                                    return;
                                }
                            }
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                {
                                    rt::temp!(t_8, Matcher<*mut Node, *mut Node>);
                                    let mut t_11 = rt::room!(BitEqMatcherP<f64>);
                                    rt::temp!(t_10, Matcher<f64, f64>);
                                    rt::temp!(t_9, Matcher<*mut Node, *mut Node>);
                                    rt::temp!(t_7, Matcher<*mut Node, *mut Node>);
                                    rt::temp!(t_6, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                                    MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_6.p(), {
                                        IsNumberShiftRightLogical(
                                            t_7.p(),
                                            {
                                                Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_8.p(), lhs);
                                                t_8.live()
                                            },
                                            {
                                                IsNumberConstant(t_9.p(), {
                                                    MatcherBaseImpl_BitEqMatcherP_f64::to_Matcher_f64_f64(t_10.p(), {
                                                        t_11 = BitEq::<f64>(rhs);
                                                        &raw const t_11.base
                                                    });
                                                    t_10.live()
                                                });
                                                t_9.live()
                                            },
                                        );
                                        t_7.live()
                                    });
                                    PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_6.live(), c"r.replacement()".as_ptr(), &r.replacement());
                                }
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_12, Message);
                                        rt::temp!(t_14, AssertHelper);
                                        Message::ctor(t_12.p());
                                        let a_13 = t_12.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_14.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                                            307,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_14.live(), a_13);
                                    }
                                }
                            }
                            rhs_done = true;
                        }
                    }
                }
            }
            rhs_i = rhs_i + 1.0;
        }
    }
}

pub static JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndConstant_Test_test_info_() {
    *JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndConstant_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0738);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSShiftRightLogicalWithUnsigned32AndConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    294,
                );
                t_2.live()
            },
            GetTypeId_JSTypedLoweringTest(),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                294,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                294,
            ),
            unique_ptr_0738::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndConstant_Test>,
                >(TestFactoryImpl::<
                    JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndConstant_Test,
                >::internal_new_61858());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTypedLoweringTest::dtor(this as *mut JSTypedLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndUnsigned32_Test {
    pub base: JSTypedLoweringTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndUnsigned32_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndUnsigned32_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndUnsigned32_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndUnsigned32_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndUnsigned32_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndUnsigned32_Test),
    pub Setup: unsafe fn(
        *mut JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndUnsigned32_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndUnsigned32_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndUnsigned32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndUnsigned32_Test_vtable {
        destroy: JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndUnsigned32_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndUnsigned32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndUnsigned32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndUnsigned32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSTypedLoweringTest::ctor(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndUnsigned32_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let lhs = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Unsigned32(), 0);
        let rhs = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Unsigned32(), 0);
        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSTypedLoweringTest::Reduce(
            this as *mut JSTypedLoweringTest,
            TFGraph::NewNode_Node_ptr_c434(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::ShiftRightLogical(
                    JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest),
                    &FeedbackSourceWithOneBinarySlot(this as *mut JSTypedLoweringTest),
                ),
                lhs,
                rhs,
                feedback,
                context,
                GraphTest::EmptyFrameState(this as *mut GraphTest),
                effect,
                control,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        322,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_7, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_8, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_6, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsNumberShiftRightLogical(
                        t_6.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_7.p(), lhs);
                            t_7.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_8.p(), rhs);
                            t_8.live()
                        },
                    );
                    t_6.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                        323,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndUnsigned32_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndUnsigned32_Test_test_info_() {
    *JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndUnsigned32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d991);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSShiftRightLogicalWithUnsigned32AndUnsigned32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    312,
                );
                t_2.live()
            },
            GetTypeId_JSTypedLoweringTest(),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                312,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                312,
            ),
            unique_ptr_d991::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndUnsigned32_Test>,
                >(TestFactoryImpl::<
                    JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndUnsigned32_Test,
                >::internal_new_986aa());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTest_JSShiftRightLogicalWithUnsigned32AndUnsigned32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTypedLoweringTest::dtor(this as *mut JSTypedLoweringTest); }
}

// -----------------------------------------------------------------------------
// JSHasContextExtension

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSHasContextExtension_Test {
    pub base: JSTypedLoweringTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSHasContextExtension_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTest_JSHasContextExtension_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTest_JSHasContextExtension_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTest_JSHasContextExtension_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTest_JSHasContextExtension_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTest_JSHasContextExtension_Test),
    pub Setup:
        unsafe fn(*mut JSTypedLoweringTest_JSHasContextExtension_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTest_JSHasContextExtension_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTest_JSHasContextExtension_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTest_JSHasContextExtension_Test_vtable {
        destroy: JSTypedLoweringTest_JSHasContextExtension_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTest_JSHasContextExtension_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTest_JSHasContextExtension_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTest_JSHasContextExtension_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSTypedLoweringTest::ctor(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTest_JSHasContextExtension_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // JSHasContextExtension
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let context = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Branch(
                GraphTest::common(this as *mut GraphTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            GraphTest::Parameter_Type(this as *mut GraphTest, Type::Boolean(), 1),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let has_ext0 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            JSOperatorBuilder::HasContextExtension(
                JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest),
                0,
            ),
            context,
            effect,
            control,
        );
        let sentinel0 = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::EffectPhi(GraphTest::common(this as *mut GraphTest), 1),
            has_ext0,
            control,
        );
        let r0 = JSTypedLoweringTest::Reduce(this as *mut JSTypedLoweringTest, has_ext0);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r0.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        341,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r0.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_7, Matcher<FieldAccess, FieldAccess>);
                rt::temp!(t_9, Matcher<FieldAccess, FieldAccess>);
                rt::temp!(t_10, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_11, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_12, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_8, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_13, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_14, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_6, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsLoadField(
                        t_6.p(),
                        {
                            Matcher::<FieldAccess, FieldAccess>::ctor_FieldAccess(
                                t_7.p(),
                                AccessBuilder::ForScopeInfoFlags(),
                            );
                            t_7.live()
                        },
                        {
                            IsLoadField(
                                t_8.p(),
                                {
                                    Matcher::<FieldAccess, FieldAccess>::ctor_FieldAccess(
                                        t_9.p(),
                                        AccessBuilder::ForContextSlot(Context::SCOPE_INFO_INDEX as usize),
                                    );
                                    t_9.live()
                                },
                                {
                                    Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_10.p(), context);
                                    t_10.live()
                                },
                                {
                                    Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_11.p(), effect);
                                    t_11.live()
                                },
                                {
                                    Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_12.p(), control);
                                    t_12.live()
                                },
                            );
                            t_8.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_13.p(), unused__.p());
                            t_13.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_14.p(), control);
                            t_14.live()
                        },
                    );
                    t_6.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"NodeProperties::GetEffectInput(sentinel0)".as_ptr(), &NodeProperties::GetEffectInput(sentinel0, 0));
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                        348,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        let has_ext1 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            JSOperatorBuilder::HasContextExtension(
                JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest),
                1,
            ),
            context,
            effect,
            control,
        );
        let sentinel1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::EffectPhi(GraphTest::common(this as *mut GraphTest), 1),
            has_ext1,
            control,
        );
        let r1 = JSTypedLoweringTest::Reduce(this as *mut JSTypedLoweringTest, has_ext1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_21, string);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_20.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        355,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_21.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r1.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_21.live()
                        }),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_24, Matcher<FieldAccess, FieldAccess>);
                rt::temp!(t_26, Matcher<FieldAccess, FieldAccess>);
                rt::temp!(t_28, Matcher<FieldAccess, FieldAccess>);
                rt::temp!(t_29, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_30, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_31, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_27, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_32, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_33, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_25, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_34, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_35, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_23, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_22, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_22.p(), {
                    IsLoadField(
                        t_23.p(),
                        {
                            Matcher::<FieldAccess, FieldAccess>::ctor_FieldAccess(
                                t_24.p(),
                                AccessBuilder::ForScopeInfoFlags(),
                            );
                            t_24.live()
                        },
                        {
                            IsLoadField(
                                t_25.p(),
                                {
                                    Matcher::<FieldAccess, FieldAccess>::ctor_FieldAccess(
                                        t_26.p(),
                                        AccessBuilder::ForContextSlot(Context::SCOPE_INFO_INDEX as usize),
                                    );
                                    t_26.live()
                                },
                                {
                                    IsLoadField(
                                        t_27.p(),
                                        {
                                            Matcher::<FieldAccess, FieldAccess>::ctor_FieldAccess(
                                                t_28.p(),
                                                AccessBuilder::ForContextSlotKnownPointer(
                                                    Context::PREVIOUS_INDEX as usize,
                                                ),
                                            );
                                            t_28.live()
                                        },
                                        {
                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_29.p(), context);
                                            t_29.live()
                                        },
                                        {
                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_30.p(), effect);
                                            t_30.live()
                                        },
                                        {
                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_31.p(), control);
                                            t_31.live()
                                        },
                                    );
                                    t_27.live()
                                },
                                {
                                    Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_32.p(), unused__.p());
                                    t_32.live()
                                },
                                {
                                    Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_33.p(), control);
                                    t_33.live()
                                },
                            );
                            t_25.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_34.p(), unused__.p());
                            t_34.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_35.p(), control);
                            t_35.live()
                        },
                    );
                    t_23.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_22.live(), c"NodeProperties::GetEffectInput(sentinel1)".as_ptr(), &NodeProperties::GetEffectInput(sentinel1, 0));
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_36, Message);
                    rt::temp!(t_38, AssertHelper);
                    Message::ctor(t_36.p());
                    let a_37 = t_36.live() as *const Message;
                    AssertHelper::ctor(
                        t_38.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                        365,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_38.live(), a_37);
                }
            }
        }
    }
}

pub static JSTypedLoweringTest_JSHasContextExtension_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTest_JSHasContextExtension_Test_test_info_() {
    *JSTypedLoweringTest_JSHasContextExtension_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_c394_9c394);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSHasContextExtension".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    329,
                );
                t_2.live()
            },
            GetTypeId_JSTypedLoweringTest(),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                329,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                329,
            ),
            __Cr_unique_ptr_c394_9c394::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTest_JSHasContextExtension_Test>>(
                    TestFactoryImpl::<JSTypedLoweringTest_JSHasContextExtension_Test>::internal_new_43063(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTest_JSHasContextExtension_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTypedLoweringTest::dtor(this as *mut JSTypedLoweringTest); }
}

// -----------------------------------------------------------------------------
// JSLoadContextNoCell

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSLoadContextNoCell_Test {
    pub base: JSTypedLoweringTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSLoadContextNoCell_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTest_JSLoadContextNoCell_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTest_JSLoadContextNoCell_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTest_JSLoadContextNoCell_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTest_JSLoadContextNoCell_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTest_JSLoadContextNoCell_Test),
    pub Setup: unsafe fn(*mut JSTypedLoweringTest_JSLoadContextNoCell_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTest_JSLoadContextNoCell_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTest_JSLoadContextNoCell_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTest_JSLoadContextNoCell_Test_vtable {
        destroy: JSTypedLoweringTest_JSLoadContextNoCell_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTest_JSLoadContextNoCell_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTest_JSLoadContextNoCell_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTest_JSLoadContextNoCell_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSTypedLoweringTest::ctor(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTest_JSLoadContextNoCell_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // JSLoadContextNoCell
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let context = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Branch(
                GraphTest::common(this as *mut GraphTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            GraphTest::Parameter_Type(this as *mut GraphTest, Type::Boolean(), 1),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        for index in rt::values_in(kIndices.p()) {
            let mut index_done = false;
            while !index_done {
                {
                    rt::local!(gtest_trace_378, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_378,
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            378,
                            Message::op_shl_usize(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<6>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"index".as_ptr() as *const [i8; 6],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                index,
                            ),
                        );
                    }
                    let _gtest_trace_378 = rt::guard(gtest_trace_378);
                    while !index_done {
                        for immutable in
                            rt::values_in(JSTypedLoweringTest_JSLoadContextNoCell_Test_TestBody_kBooleans.p())
                        {
                            let mut immutable_done = false;
                            while !immutable_done {
                                {
                                    rt::local!(gtest_trace_379, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_379,
                                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                                            379,
                                            Message::op_shl_bool(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"immutable".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                immutable,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_379 = rt::guard(gtest_trace_379);
                                    while !immutable_done {
                                        let r1 = JSTypedLoweringTest::Reduce(
                                            this as *mut JSTypedLoweringTest,
                                            TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                                GraphTest::graph(this as *mut GraphTest),
                                                JSOperatorBuilder::LoadContextNoCell(
                                                    JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest),
                                                    0,
                                                    index,
                                                    immutable,
                                                ),
                                                context,
                                                effect,
                                                control,
                                            ),
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(), __size_: 59, _of: std::marker::PhantomData }, 383, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            {
                                                rt::temp!(t_9, Matcher<FieldAccess, FieldAccess>);
                                                rt::temp!(t_10, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_11, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_12, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_8, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_7, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_7.p(), {
                                                    IsLoadField(
                                                        t_8.p(),
                                                        {
                                                            Matcher::<FieldAccess, FieldAccess>::ctor_FieldAccess(
                                                                t_9.p(),
                                                                AccessBuilder::ForContextSlot(index),
                                                            );
                                                            t_9.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_10.p(),
                                                                context,
                                                            );
                                                            t_10.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_11.p(),
                                                                effect,
                                                            );
                                                            t_11.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_12.p(),
                                                                control,
                                                            );
                                                            t_12.live()
                                                        },
                                                    );
                                                    t_8.live()
                                                });
                                                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_7.live(), c"r1.replacement()".as_ptr(), &r1.replacement());
                                            }
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_13, Message);
                                                    rt::temp!(t_15, AssertHelper);
                                                    Message::ctor(t_13.p());
                                                    let a_14 = t_13.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_15.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc"
                                                            .as_ptr(),
                                                        386,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_15.live(), a_14);
                                                }
                                            }
                                        }
                                        let r2 = JSTypedLoweringTest::Reduce(
                                            this as *mut JSTypedLoweringTest,
                                            TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                                GraphTest::graph(this as *mut GraphTest),
                                                JSOperatorBuilder::LoadContextNoCell(
                                                    JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest),
                                                    1,
                                                    index,
                                                    immutable,
                                                ),
                                                context,
                                                effect,
                                                control,
                                            ),
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_16, Message);
                                                    rt::temp!(t_19, string);
                                                    rt::temp!(t_18, AssertHelper);
                                                    Message::ctor(t_16.p());
                                                    let a_17 = t_16.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_18.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(), __size_: 59, _of: std::marker::PhantomData }, 391, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_19.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_19.live()
                                                    }));
                                                    AssertHelper::op_assign(t_18.live(), a_17);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            {
                                                rt::temp!(t_22, Matcher<FieldAccess, FieldAccess>);
                                                rt::temp!(t_24, Matcher<FieldAccess, FieldAccess>);
                                                rt::temp!(t_25, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_26, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_27, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_23, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_28, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_29, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_21, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_20, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_20.p(), {
                                                    IsLoadField(
                                                        t_21.p(),
                                                        {
                                                            Matcher::<FieldAccess, FieldAccess>::ctor_FieldAccess(
                                                                t_22.p(),
                                                                AccessBuilder::ForContextSlot(index),
                                                            );
                                                            t_22.live()
                                                        },
                                                        {
                                                            IsLoadField(
                                                                t_23.p(),
                                                                {
                                                                    Matcher::<FieldAccess, FieldAccess>::ctor_FieldAccess(t_24.p(), AccessBuilder::ForContextSlotKnownPointer(Context::PREVIOUS_INDEX as usize));
                                                                    t_24.live()
                                                                },
                                                                {
                                                                    Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                        t_25.p(),
                                                                        context,
                                                                    );
                                                                    t_25.live()
                                                                },
                                                                {
                                                                    Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                        t_26.p(),
                                                                        effect,
                                                                    );
                                                                    t_26.live()
                                                                },
                                                                {
                                                                    Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                        t_27.p(),
                                                                        control,
                                                                    );
                                                                    t_27.live()
                                                                },
                                                            );
                                                            t_23.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_28.p(), unused__.p());
                                                            t_28.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_29.p(),
                                                                control,
                                                            );
                                                            t_29.live()
                                                        },
                                                    );
                                                    t_21.live()
                                                });
                                                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_20.live(), c"r2.replacement()".as_ptr(), &r2.replacement());
                                            }
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_30, Message);
                                                    rt::temp!(t_32, AssertHelper);
                                                    Message::ctor(t_30.p());
                                                    let a_31 = t_30.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_32.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc"
                                                            .as_ptr(),
                                                        398,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_32.live(), a_31);
                                                }
                                            }
                                        }
                                        immutable_done = true;
                                    }
                                }
                            }
                        }
                        index_done = true;
                    }
                }
            }
        }
    }
}

pub static JSTypedLoweringTest_JSLoadContextNoCell_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTest_JSLoadContextNoCell_Test_test_info_() {
    *JSTypedLoweringTest_JSLoadContextNoCell_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_58ce);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSLoadContextNoCell".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    371,
                );
                t_2.live()
            },
            GetTypeId_JSTypedLoweringTest(),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                371,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                371,
            ),
            unique_ptr_58ce::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTest_JSLoadContextNoCell_Test>>(
                    TestFactoryImpl::<JSTypedLoweringTest_JSLoadContextNoCell_Test>::internal_new_31c0d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTest_JSLoadContextNoCell_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTypedLoweringTest::dtor(this as *mut JSTypedLoweringTest); }
}

pub static JSTypedLoweringTest_JSLoadContextNoCell_Test_TestBody_kBooleans: rt::Global<[bool; 2]> =
    rt::Global::new([false, true]);

// -----------------------------------------------------------------------------
// JSStoreContextNoCell

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSStoreContextNoCell_Test {
    pub base: JSTypedLoweringTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSStoreContextNoCell_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTest_JSStoreContextNoCell_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTest_JSStoreContextNoCell_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTest_JSStoreContextNoCell_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTest_JSStoreContextNoCell_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTest_JSStoreContextNoCell_Test),
    pub Setup: unsafe fn(*mut JSTypedLoweringTest_JSStoreContextNoCell_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTest_JSStoreContextNoCell_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTest_JSStoreContextNoCell_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTest_JSStoreContextNoCell_Test_vtable {
        destroy: JSTypedLoweringTest_JSStoreContextNoCell_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTest_JSStoreContextNoCell_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTest_JSStoreContextNoCell_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTest_JSStoreContextNoCell_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSTypedLoweringTest::ctor(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTest_JSStoreContextNoCell_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // JSStoreContextNoCell
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let context = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Branch(
                GraphTest::common(this as *mut GraphTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            GraphTest::Parameter_Type(this as *mut GraphTest, Type::Boolean(), 1),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        for index in rt::values_in(kIndices.p()) {
            let mut index_done = false;
            while !index_done {
                {
                    rt::local!(gtest_trace_412, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_412,
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            412,
                            Message::op_shl_usize(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<6>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"index".as_ptr() as *const [i8; 6],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                index,
                            ),
                        );
                    }
                    let _gtest_trace_412 = rt::guard(gtest_trace_412);
                    while !index_done {
                        for type_ in rt::values_in(kJSTypes.p()) {
                            let mut type_done = false;
                            while !type_done {
                                {
                                    rt::local!(gtest_trace_413, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_413,
                                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                                            413,
                                            Message::op_shl_Type(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<5>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"type".as_ptr() as *const [i8; 5],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                type_,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_413 = rt::guard(gtest_trace_413);
                                    while !type_done {
                                        let value = GraphTest::Parameter_Type(this as *mut GraphTest, type_, 0);
                                        let r1 = JSTypedLoweringTest::Reduce(
                                            this as *mut JSTypedLoweringTest,
                                            TFGraph::NewNode_Node_ptr_7d0a(
                                                GraphTest::graph(this as *mut GraphTest),
                                                JSOperatorBuilder::StoreContextNoCell(
                                                    JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest),
                                                    0,
                                                    index,
                                                ),
                                                value,
                                                context,
                                                effect,
                                                control,
                                            ),
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(), __size_: 59, _of: std::marker::PhantomData }, 419, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            {
                                                rt::temp!(t_9, Matcher<FieldAccess, FieldAccess>);
                                                rt::temp!(t_10, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_11, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_12, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_13, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_8, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_7, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_7.p(), {
                                                    IsStoreField(
                                                        t_8.p(),
                                                        {
                                                            Matcher::<FieldAccess, FieldAccess>::ctor_FieldAccess(
                                                                t_9.p(),
                                                                AccessBuilder::ForContextSlot(index),
                                                            );
                                                            t_9.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_10.p(),
                                                                context,
                                                            );
                                                            t_10.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_11.p(),
                                                                value,
                                                            );
                                                            t_11.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_12.p(),
                                                                effect,
                                                            );
                                                            t_12.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_13.p(),
                                                                control,
                                                            );
                                                            t_13.live()
                                                        },
                                                    );
                                                    t_8.live()
                                                });
                                                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_7.live(), c"r1.replacement()".as_ptr(), &r1.replacement());
                                            }
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_14, Message);
                                                    rt::temp!(t_16, AssertHelper);
                                                    Message::ctor(t_14.p());
                                                    let a_15 = t_14.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_16.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc"
                                                            .as_ptr(),
                                                        422,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_16.live(), a_15);
                                                }
                                            }
                                        }
                                        let r2 = JSTypedLoweringTest::Reduce(
                                            this as *mut JSTypedLoweringTest,
                                            TFGraph::NewNode_Node_ptr_7d0a(
                                                GraphTest::graph(this as *mut GraphTest),
                                                JSOperatorBuilder::StoreContextNoCell(
                                                    JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest),
                                                    1,
                                                    index,
                                                ),
                                                value,
                                                context,
                                                effect,
                                                control,
                                            ),
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_17, Message);
                                                    rt::temp!(t_20, string);
                                                    rt::temp!(t_19, AssertHelper);
                                                    Message::ctor(t_17.p());
                                                    let a_18 = t_17.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_19.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(), __size_: 59, _of: std::marker::PhantomData }, 427, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_20.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_20.live()
                                                    }));
                                                    AssertHelper::op_assign(t_19.live(), a_18);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            {
                                                rt::temp!(t_23, Matcher<FieldAccess, FieldAccess>);
                                                rt::temp!(t_25, Matcher<FieldAccess, FieldAccess>);
                                                rt::temp!(t_26, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_27, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_28, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_24, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_29, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_30, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_31, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_22, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_21, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_21.p(), {
                                                    IsStoreField(
                                                        t_22.p(),
                                                        {
                                                            Matcher::<FieldAccess, FieldAccess>::ctor_FieldAccess(
                                                                t_23.p(),
                                                                AccessBuilder::ForContextSlot(index),
                                                            );
                                                            t_23.live()
                                                        },
                                                        {
                                                            IsLoadField(
                                                                t_24.p(),
                                                                {
                                                                    Matcher::<FieldAccess, FieldAccess>::ctor_FieldAccess(t_25.p(), AccessBuilder::ForContextSlotKnownPointer(Context::PREVIOUS_INDEX as usize));
                                                                    t_25.live()
                                                                },
                                                                {
                                                                    Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                        t_26.p(),
                                                                        context,
                                                                    );
                                                                    t_26.live()
                                                                },
                                                                {
                                                                    Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                        t_27.p(),
                                                                        effect,
                                                                    );
                                                                    t_27.live()
                                                                },
                                                                {
                                                                    Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                        t_28.p(),
                                                                        control,
                                                                    );
                                                                    t_28.live()
                                                                },
                                                            );
                                                            t_24.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_29.p(),
                                                                value,
                                                            );
                                                            t_29.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_30.p(), unused__.p());
                                                            t_30.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_31.p(),
                                                                control,
                                                            );
                                                            t_31.live()
                                                        },
                                                    );
                                                    t_22.live()
                                                });
                                                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_21.live(), c"r2.replacement()".as_ptr(), &r2.replacement());
                                            }
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_32, Message);
                                                    rt::temp!(t_34, AssertHelper);
                                                    Message::ctor(t_32.p());
                                                    let a_33 = t_32.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_34.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc"
                                                            .as_ptr(),
                                                        434,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_34.live(), a_33);
                                                }
                                            }
                                        }
                                        type_done = true;
                                    }
                                }
                            }
                        }
                        index_done = true;
                    }
                }
            }
        }
    }
}

pub static JSTypedLoweringTest_JSStoreContextNoCell_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTest_JSStoreContextNoCell_Test_test_info_() {
    *JSTypedLoweringTest_JSStoreContextNoCell_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9519);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSStoreContextNoCell".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    406,
                );
                t_2.live()
            },
            GetTypeId_JSTypedLoweringTest(),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                406,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                406,
            ),
            unique_ptr_9519::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTest_JSStoreContextNoCell_Test>>(
                    TestFactoryImpl::<JSTypedLoweringTest_JSStoreContextNoCell_Test>::internal_new_55b1d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTest_JSStoreContextNoCell_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTypedLoweringTest::dtor(this as *mut JSTypedLoweringTest); }
}

// -----------------------------------------------------------------------------
// JSLoadNamed

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSLoadNamedStringLength_Test {
    pub base: JSTypedLoweringTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSLoadNamedStringLength_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTest_JSLoadNamedStringLength_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTest_JSLoadNamedStringLength_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTest_JSLoadNamedStringLength_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTest_JSLoadNamedStringLength_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTest_JSLoadNamedStringLength_Test),
    pub Setup:
        unsafe fn(*mut JSTypedLoweringTest_JSLoadNamedStringLength_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTest_JSLoadNamedStringLength_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTest_JSLoadNamedStringLength_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTest_JSLoadNamedStringLength_Test_vtable {
        destroy: JSTypedLoweringTest_JSLoadNamedStringLength_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTest_JSLoadNamedStringLength_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTest_JSLoadNamedStringLength_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTest_JSLoadNamedStringLength_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSTypedLoweringTest::ctor(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTest_JSLoadNamedStringLength_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // JSLoadNamed
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let name = JSHeapBroker::length_string(GraphTest::broker(this as *mut GraphTest)).base.base;
        let receiver = GraphTest::Parameter_Type(this as *mut GraphTest, Type::String_(), 0);
        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSTypedLoweringTest::Reduce(
            this as *mut JSTypedLoweringTest,
            TFGraph::NewNode_Node_ptr_8d33(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::LoadNamed(
                    JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest),
                    name,
                    &FeedbackSource::new(),
                ),
                receiver,
                feedback,
                context,
                GraphTest::EmptyFrameState(this as *mut GraphTest),
                effect,
                control,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        453,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_7, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_6, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsStringLength(t_6.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_7.p(), receiver);
                        t_7.live()
                    });
                    t_6.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                        454,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

pub static JSTypedLoweringTest_JSLoadNamedStringLength_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTest_JSLoadNamedStringLength_Test_test_info_() {
    *JSTypedLoweringTest_JSLoadNamedStringLength_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9c77);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSLoadNamedStringLength".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    443,
                );
                t_2.live()
            },
            GetTypeId_JSTypedLoweringTest(),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                443,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                443,
            ),
            unique_ptr_9c77::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTest_JSLoadNamedStringLength_Test>>(
                    TestFactoryImpl::<JSTypedLoweringTest_JSLoadNamedStringLength_Test>::internal_new_b0d9e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTest_JSLoadNamedStringLength_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTypedLoweringTest::dtor(this as *mut JSTypedLoweringTest); }
}

// -----------------------------------------------------------------------------
// JSAdd

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSAddWithString_Test {
    pub base: JSTypedLoweringTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest_JSAddWithString_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTest_JSAddWithString_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTest_JSAddWithString_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTest_JSAddWithString_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTest_JSAddWithString_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTest_JSAddWithString_Test),
    pub Setup: unsafe fn(*mut JSTypedLoweringTest_JSAddWithString_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTest_JSAddWithString_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTest_JSAddWithString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTest_JSAddWithString_Test_vtable {
        destroy: JSTypedLoweringTest_JSAddWithString_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTest_JSAddWithString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTest_JSAddWithString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTest_JSAddWithString_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSTypedLoweringTest::ctor(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTest_JSAddWithString_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // JSAdd
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let lhs = GraphTest::Parameter_Type(this as *mut GraphTest, Type::String_(), 0);
        let rhs = GraphTest::Parameter_Type(this as *mut GraphTest, Type::String_(), 1);
        let feedback = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let context = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 2);
        let frame_state = GraphTest::EmptyFrameState(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSTypedLoweringTest::Reduce(
            this as *mut JSTypedLoweringTest,
            TFGraph::NewNode_Node_ptr_c434(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::Add(
                    JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest),
                    &FeedbackSourceWithOneBinarySlot(this as *mut JSTypedLoweringTest),
                ),
                lhs,
                rhs,
                feedback,
                context,
                frame_state,
                effect,
                control,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        473,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_7, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_8, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_9, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_6, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsStringConcat(
                        t_6.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_7.p(), unused__.p());
                            t_7.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_8.p(), lhs);
                            t_8.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_9.p(), rhs);
                            t_9.live()
                        },
                    );
                    t_6.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                        474,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static JSTypedLoweringTest_JSAddWithString_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTest_JSAddWithString_Test_test_info_() {
    *JSTypedLoweringTest_JSAddWithString_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_f56f);
            string::ctor_0(t_1.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"JSAddWithString".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        462,
                    );
                    t_2.live()
                },
                GetTypeId_JSTypedLoweringTest(),
                SuiteApiResolver::<JSTypedLoweringTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                    462,
                ),
                SuiteApiResolver::<JSTypedLoweringTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                    462,
                ),
                unique_ptr_f56f::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTest_JSAddWithString_Test>>(
                        TestFactoryImpl::<JSTypedLoweringTest_JSAddWithString_Test>::internal_new_5f7f9(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl JSTypedLoweringTest_JSAddWithString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTypedLoweringTest::dtor(this as *mut JSTypedLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTester {
    pub base: JSHeapBrokerTestBase,
    pub isolate: *mut Isolate,
    pub zone_: *mut Zone,
    pub tick_counter: TickCounter,
    pub binop: *const Operator,
    pub unop: *const Operator,
    pub javascript: JSOperatorBuilder,
    pub machine: MachineOperatorBuilder,
    pub simplified: SimplifiedOperatorBuilder,
    pub common: CommonOperatorBuilder,
    pub graph: TFGraph,
    pub typer: Typer,
    pub context_node: *mut Node,
    pub deps: CompilationDependencies,
}

impl rt::Destroy for JSTypedLoweringTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSTypedLoweringTester) { JSTypedLoweringTester::dtor(this) }
}

impl JSTypedLoweringTester {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CompilationDependencies::dtor(&raw mut (*this).deps);
        Typer::dtor(&raw mut (*this).typer);
        JSHeapBrokerTestBase::dtor(this as *mut JSHeapBrokerTestBase);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, num_parameters: i32) {
        JSHeapBrokerTestBase::ctor(this as *mut JSHeapBrokerTestBase, isolate, zone);
        (*this).isolate = isolate;
        (*this).zone_ = zone;
        (*this).tick_counter = TickCounter::new();
        (*this).binop = std::ptr::null::<Operator>();
        (*this).unop = std::ptr::null::<Operator>();
        JSOperatorBuilder::ctor(&raw mut (*this).javascript, zone);
        MachineOperatorBuilder::ctor(
            &raw mut (*this).machine,
            zone,
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
        SimplifiedOperatorBuilder::ctor(&raw mut (*this).simplified, zone);
        CommonOperatorBuilder::ctor(&raw mut (*this).common, zone);
        TFGraph::ctor(&raw mut (*this).graph, zone);
        Typer::ctor(
            &raw mut (*this).typer,
            JSHeapBrokerTestBase::broker(this as *mut JSHeapBrokerTestBase),
            Flags::<u8, u8>::base_new_T_a7beb(Typer::kNoFlags),
            &raw mut (*this).graph,
            &raw mut (*this).tick_counter,
        );
        (*this).context_node = std::ptr::null_mut::<Node>();
        CompilationDependencies::ctor(
            &raw mut (*this).deps,
            JSHeapBrokerTestBase::broker(this as *mut JSHeapBrokerTestBase),
            zone,
        );
        TFGraph::SetStart(
            &raw mut (*this).graph,
            TFGraph::NewNode(
                &raw mut (*this).graph,
                CommonOperatorBuilder::Start(&raw mut (*this).common, num_parameters),
            ),
        );
        TFGraph::SetEnd(
            &raw mut (*this).graph,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                &raw mut (*this).graph,
                CommonOperatorBuilder::End(&raw mut (*this).common, 1),
                TFGraph::start(&raw const (*this).graph),
            ),
        );
        Typer::Run(&raw mut (*this).typer);
    }

    #[inline]
    pub unsafe fn main_isolate(this: *mut Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn main_zone(this: *mut Self) -> *mut Zone { (*this).zone_ }

    #[inline]
    pub unsafe fn Parameter(this: *mut Self, t: Type, index: i32) -> *mut Node {
        let n = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            &raw mut (*this).graph,
            CommonOperatorBuilder::Parameter(&raw mut (*this).common, index, std::ptr::null::<i8>()),
            TFGraph::start(&raw const (*this).graph),
        );
        NodeProperties::SetType(n, t);
        n
    }

    #[inline]
    pub unsafe fn UndefinedConstant(this: *mut Self) -> *mut Node {
        let value =
            Handle::<HeapObject>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            ));
        TFGraph::NewNode(
            &raw mut (*this).graph,
            CommonOperatorBuilder::HeapConstant(&raw mut (*this).common, &raw const value),
        )
    }

    #[inline]
    pub unsafe fn EmptyFrameState(this: *mut Self, context: *mut Node) -> *mut Node {
        let parameters = TFGraph::NewNode(
            &raw mut (*this).graph,
            CommonOperatorBuilder::StateValues(&raw mut (*this).common, 0, SparseInputMask::Dense()),
        );
        let locals = TFGraph::NewNode(
            &raw mut (*this).graph,
            CommonOperatorBuilder::StateValues(&raw mut (*this).common, 0, SparseInputMask::Dense()),
        );
        let stack = TFGraph::NewNode(
            &raw mut (*this).graph,
            CommonOperatorBuilder::StateValues(&raw mut (*this).common, 0, SparseInputMask::Dense()),
        );
        let function_info = CommonOperatorBuilder::CreateFrameStateFunctionInfo(
            &raw mut (*this).common,
            frame_state_type::kUnoptimizedFunction,
            0,
            0,
            0,
            Handle::<SharedFunctionInfo>::new(),
            Handle::<BytecodeArray>::new(),
        );
        let state_node = TFGraph::NewNode_Node_ptr_8d33(
            &raw mut (*this).graph,
            CommonOperatorBuilder::FrameState(
                &raw mut (*this).common,
                BytecodeOffset::None_(),
                OutputFrameStateCombine::Ignore(),
                function_info,
            ),
            parameters,
            locals,
            stack,
            context,
            Self::UndefinedConstant(this),
            TFGraph::start(&raw const (*this).graph),
        );
        state_node
    }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> *mut Node {
        rt::local!(jsgraph, JSGraph);
        JSGraph::ctor(
            jsgraph,
            Self::main_isolate(this),
            &raw mut (*this).graph,
            &raw mut (*this).common,
            &raw mut (*this).javascript,
            &raw mut (*this).simplified,
            &raw mut (*this).machine,
        );
        let _jsgraph = rt::guard(jsgraph);
        rt::local!(graph_reducer, GraphReducer);
        GraphReducer::ctor(
            graph_reducer,
            Self::main_zone(this),
            &raw mut (*this).graph,
            &raw mut (*this).tick_counter,
            JSHeapBrokerTestBase::broker(this as *mut JSHeapBrokerTestBase),
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<ObserveNodeManager>(),
        );
        let _graph_reducer = rt::guard(graph_reducer);
        rt::local!(reducer, JSTypedLowering);
        JSTypedLowering::ctor(
            reducer,
            graph_reducer as *mut AdvancedReducer_Editor,
            jsgraph,
            JSHeapBrokerTestBase::broker(this as *mut JSHeapBrokerTestBase),
            Self::main_zone(this),
        );
        let reduction = JSTypedLowering::Reduce(reducer, node);
        if reduction.Changed() {
            return reduction.replacement();
        }
        node
    }

    #[inline]
    pub unsafe fn start(this: *mut Self) -> *mut Node { TFGraph::start(&raw const (*this).graph) }

    #[inline]
    pub unsafe fn context(this: *mut Self) -> *mut Node {
        if (*this).context_node.is_null() {
            (*this).context_node = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                &raw mut (*this).graph,
                CommonOperatorBuilder::Parameter(&raw mut (*this).common, -1, std::ptr::null::<i8>()),
                TFGraph::start(&raw const (*this).graph),
            );
        }
        (*this).context_node
    }

    #[inline]
    pub unsafe fn control(this: *mut Self) -> *mut Node { Self::start(this) }

    #[inline]
    pub unsafe fn CheckBinop(this: *mut Self, expected: IrOpcode_Value, node: *mut Node) {
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected, Node::opcode(node));
        rt::check!(_cmp, V8_Fatal, c"expected == node->opcode()");
    }

    #[inline]
    pub unsafe fn CheckBinop_Operator_ptr(this: *mut Self, expected: *const Operator, node: *mut Node) {
        let _cmp = base_CmpEQImpl_T_T_424_eb435(Operator::opcode(expected), Operator::opcode(Node::op(node)));
        rt::check!(_cmp, V8_Fatal, c"expected->opcode() == node->op()->opcode()");
    }

    #[inline]
    pub unsafe fn ReduceUnop(this: *mut Self, op: *const Operator, input_type: Type) -> *mut Node {
        Self::reduce(this, Self::Unop(this, op, Self::Parameter(this, input_type, 0)))
    }

    #[inline]
    pub unsafe fn Binop(this: *mut Self, op: *const Operator, left: *mut Node, right: *mut Node) -> *mut Node {
        // JS binops also require context, effect, and control
        let mut inputs = __Cr_vector_Node_ptr_6063a::new();
        let _inputs = rt::guard(&raw mut inputs);
        __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(&raw mut inputs, left);
        __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(&raw mut inputs, right);
        if JSOperator::IsBinaryWithFeedback(Operator::opcode(op)) {
            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_780bf(&raw mut inputs, Self::UndefinedConstant(this)); // Feedback vector.
        }
        if OperatorProperties::HasContextInput(op) {
            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_780bf(&raw mut inputs, Self::context(this));
        }
        let mut i: i32 = 0;
        while i < OperatorProperties::GetFrameStateInputCount(op) {
            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_780bf(
                &raw mut inputs,
                Self::EmptyFrameState(this, Self::context(this)),
            );
            i = i.wrapping_add(1);
        }
        if Operator::EffectInputCount(op) > 0 {
            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_780bf(&raw mut inputs, Self::start(this));
        }
        if Operator::ControlInputCount(op) > 0 {
            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_780bf(&raw mut inputs, Self::control(this));
        }
        TFGraph::NewNode_i32(
            &raw mut (*this).graph,
            op,
            __Cr_vector_Node_ptr_6063a::size(&raw const inputs) as i32,
            __Cr_vector_Node_ptr_6063a::front(&raw mut inputs),
            false,
        )
    }

    #[inline]
    pub unsafe fn Unop(this: *mut Self, op: *const Operator, input: *mut Node) -> *mut Node {
        // JS unops also require context, effect, and control
        if OperatorProperties::GetFrameStateInputCount(op) > 0 {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(1, OperatorProperties::GetFrameStateInputCount(op));
            rt::check!(_cmp, V8_Fatal, c"1 == OperatorProperties::GetFrameStateInputCount(op)");
            TFGraph::NewNode_Node_ptr_6ece(
                &raw mut (*this).graph,
                op,
                input,
                Self::context(this),
                Self::EmptyFrameState(this, Self::context(this)),
                Self::start(this),
                Self::control(this),
            )
        } else {
            TFGraph::NewNode_Node_ptr_7d0a(
                &raw mut (*this).graph,
                op,
                input,
                Self::context(this),
                Self::start(this),
                Self::control(this),
            )
        }
    }

    #[inline]
    pub unsafe fn UseForEffect(this: *mut Self, node: *mut Node) -> *mut Node {
        let merge = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            &raw mut (*this).graph,
            CommonOperatorBuilder::Merge(&raw mut (*this).common, 1),
            Self::start(this),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            &raw mut (*this).graph,
            CommonOperatorBuilder::EffectPhi(&raw mut (*this).common, 1),
            node,
            merge,
        )
    }

    #[inline]
    pub unsafe fn CheckEffectInput(this: *mut Self, effect: *mut Node, use_: *mut Node) {
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(effect, NodeProperties::GetEffectInput(use_, 0));
        rt::check!(_cmp, V8_Fatal, c"effect == NodeProperties::GetEffectInput(use)");
    }

    #[inline]
    pub unsafe fn CheckNumberConstant(this: *mut Self, expected: f64, result: *mut Node) {
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(IrOpcode::kNumberConstant, Node::opcode(result));
        rt::check!(_cmp, V8_Fatal, c"IrOpcode::kNumberConstant == result->opcode()");
        let _cmp = CmpEQImpl_f64_f64(expected, *OpParameter::<f64, OpEqualTo_f64, OpHash_f64>(Node::op(result)));
        rt::check!(_cmp, V8_Fatal, c"expected == OpParameter<double>(result->op())");
    }

    #[inline]
    pub unsafe fn CheckNaN(this: *mut Self, result: *mut Node) {
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(IrOpcode::kNumberConstant, Node::opcode(result));
        rt::check!(_cmp, V8_Fatal, c"IrOpcode::kNumberConstant == result->opcode()");
        let value = *OpParameter::<f64, OpEqualTo_f64, OpHash_f64>(Node::op(result));
        rt::check!(isnan_f64(value), V8_Fatal, c"std::isnan(value)");
    }

    #[inline]
    pub unsafe fn CheckHandle(this: *mut Self, expected: DirectHandle<HeapObject>, result: *mut Node) {
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(IrOpcode::kHeapConstant, Node::opcode(result));
        rt::check!(_cmp, V8_Fatal, c"IrOpcode::kHeapConstant == result->opcode()");
        let value = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(HeapConstantOf(Node::op(result)));
        let _cmp = CmpEQImpl_b471(expected.internal_op_deref_const_e170f(), value.internal_op_deref_const_e170f());
        rt::check!(_cmp, V8_Fatal, c"*expected == *value");
    }
}

pub static kStringTypes: rt::Global<[Type; 2]> = rt::Global::zeroed();

pub unsafe fn start_kStringTypes() { *kStringTypes.p() = [Type::InternalizedString(), Type::String_()]; }

pub static kInt32Types: rt::Global<[Type; 7]> = rt::Global::zeroed();

pub unsafe fn start_kInt32Types() {
    *kInt32Types.p() = [
        Type::UnsignedSmall(),
        Type::Negative32(),
        Type::Unsigned31(),
        Type::SignedSmall(),
        Type::Signed32(),
        Type::Unsigned32(),
        Type::Integral32(),
    ];
}

pub static kNumberTypes: rt::Global<[Type; 12]> = rt::Global::zeroed();

pub unsafe fn start_kNumberTypes() {
    *kNumberTypes.p() = [
        Type::UnsignedSmall(),
        Type::Negative32(),
        Type::Unsigned31(),
        Type::SignedSmall(),
        Type::Signed32(),
        Type::Unsigned32(),
        Type::Integral32(),
        Type::MinusZero(),
        Type::NaN(),
        Type::OrderedNumber(),
        Type::PlainNumber(),
        Type::Number(),
    ];
}

pub unsafe fn I32Type(is_signed: bool) -> Type { if is_signed { Type::Signed32() } else { Type::Unsigned32() } }

pub unsafe fn NumberToI32(is_signed: bool) -> IrOpcode_Value {
    if is_signed { IrOpcode::kNumberToInt32 } else { IrOpcode::kNumberToUint32 }
}

pub unsafe fn FeedbackSourceWithOneBinarySlot_JSTypedLoweringTester_ptr(
    R: *mut JSTypedLoweringTester,
) -> FeedbackSource {
    rt::local!(v_1, FeedbackSource);
    FeedbackSource::ctor_Handle_FeedbackVector(
        v_1,
        FeedbackVector::NewWithOneBinarySlotForTesting(
            JSTypedLoweringTester::main_zone(R),
            JSTypedLoweringTester::main_isolate(R),
        ),
        FeedbackSlot::new_i32(0),
    );
    *v_1
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_StringBinops_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_StringBinops_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTest_StringBinops_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTest_StringBinops_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTesterTest_StringBinops_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTesterTest_StringBinops_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTesterTest_StringBinops_Test),
    pub Setup: unsafe fn(*mut JSTypedLoweringTesterTest_StringBinops_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTesterTest_StringBinops_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTest_StringBinops_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTest_StringBinops_Test_vtable {
        destroy: JSTypedLoweringTesterTest_StringBinops_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTest_StringBinops_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTesterTest_StringBinops_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTesterTest_StringBinops_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTesterTest_StringBinops_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(R, JSTypedLoweringTester);
        JSTypedLoweringTester::ctor(
            R,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            0,
        );
        let _R = rt::guard(R);
        let mut i: usize = 0;
        while i < rt::len(kStringTypes.p()) {
            let p0 = JSTypedLoweringTester::Parameter(R, *(kStringTypes.p() as *mut Type).add(i), 0);
            let mut j: usize = 0;
            while j < rt::len(kStringTypes.p()) {
                let p1 = JSTypedLoweringTester::Parameter(R, *(kStringTypes.p() as *mut Type).add(j), 1);
                let add = JSTypedLoweringTester::Binop(
                    R,
                    JSOperatorBuilder::Add(
                        &raw mut (*R).javascript,
                        &FeedbackSourceWithOneBinarySlot_JSTypedLoweringTester_ptr(R),
                    ),
                    p0,
                    p1,
                );
                let r = JSTypedLoweringTester::reduce(R, add);
                JSTypedLoweringTester::CheckBinop(R, IrOpcode::kStringConcat, r);
                let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(p0, Node::InputAt(r, 1));
                rt::check!(_cmp, V8_Fatal, c"p0 == r->InputAt(1)");
                let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(p1, Node::InputAt(r, 2));
                rt::check!(_cmp, V8_Fatal, c"p1 == r->InputAt(2)");
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static JSTypedLoweringTesterTest_StringBinops_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTesterTest_StringBinops_Test_test_info_() {
    *JSTypedLoweringTesterTest_StringBinops_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_48bb_148bb);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StringBinops".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    688,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                688,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                688,
            ),
            __Cr_unique_ptr_48bb_148bb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTesterTest_StringBinops_Test>>(
                    TestFactoryImpl::<JSTypedLoweringTesterTest_StringBinops_Test>::internal_new_7c96f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTest_StringBinops_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_AddNumber1_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_AddNumber1_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTest_AddNumber1_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTest_AddNumber1_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTesterTest_AddNumber1_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTesterTest_AddNumber1_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTesterTest_AddNumber1_Test),
    pub Setup: unsafe fn(*mut JSTypedLoweringTesterTest_AddNumber1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTesterTest_AddNumber1_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTest_AddNumber1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTest_AddNumber1_Test_vtable {
        destroy: JSTypedLoweringTesterTest_AddNumber1_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTest_AddNumber1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTesterTest_AddNumber1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTesterTest_AddNumber1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTesterTest_AddNumber1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(R, JSTypedLoweringTester);
        JSTypedLoweringTester::ctor(
            R,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            0,
        );
        let _R = rt::guard(R);
        let mut i: usize = 0;
        while i < rt::len(kNumberTypes.p()) {
            let p0 = JSTypedLoweringTester::Parameter(R, *(kNumberTypes.p() as *mut Type).add(i), 0);
            let p1 = JSTypedLoweringTester::Parameter(R, *(kNumberTypes.p() as *mut Type).add(i), 1);
            let add = JSTypedLoweringTester::Binop(
                R,
                JSOperatorBuilder::Add(
                    &raw mut (*R).javascript,
                    &FeedbackSourceWithOneBinarySlot_JSTypedLoweringTester_ptr(R),
                ),
                p0,
                p1,
            );
            let r = JSTypedLoweringTester::reduce(R, add);
            JSTypedLoweringTester::CheckBinop(R, IrOpcode::kNumberAdd, r);
            let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(p0, Node::InputAt(r, 0));
            rt::check!(_cmp, V8_Fatal, c"p0 == r->InputAt(0)");
            let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(p1, Node::InputAt(r, 1));
            rt::check!(_cmp, V8_Fatal, c"p1 == r->InputAt(1)");
            i = i.wrapping_add(1);
        }
    }
}

pub static JSTypedLoweringTesterTest_AddNumber1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTesterTest_AddNumber1_Test_test_info_() {
    *JSTypedLoweringTesterTest_AddNumber1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fd94);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AddNumber1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    708,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                708,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                708,
            ),
            unique_ptr_fd94::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTesterTest_AddNumber1_Test>>(TestFactoryImpl::<
                        JSTypedLoweringTesterTest_AddNumber1_Test,
                    >::internal_new_8f0fb(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTest_AddNumber1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_NumberBinops_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_NumberBinops_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTest_NumberBinops_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTest_NumberBinops_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTesterTest_NumberBinops_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTesterTest_NumberBinops_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTesterTest_NumberBinops_Test),
    pub Setup: unsafe fn(*mut JSTypedLoweringTesterTest_NumberBinops_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTesterTest_NumberBinops_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTest_NumberBinops_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTest_NumberBinops_Test_vtable {
        destroy: JSTypedLoweringTesterTest_NumberBinops_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTest_NumberBinops_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTesterTest_NumberBinops_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTesterTest_NumberBinops_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTesterTest_NumberBinops_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(R, JSTypedLoweringTester);
        JSTypedLoweringTester::ctor(
            R,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            0,
        );
        let _R = rt::guard(R);
        let feedback_source = FeedbackSourceWithOneBinarySlot_JSTypedLoweringTester_ptr(R);
        let mut ops: [*const Operator; 10] = [
            JSOperatorBuilder::Add(&raw mut (*R).javascript, &raw const feedback_source),
            SimplifiedOperatorBuilder::NumberAdd(&raw mut (*R).simplified),
            JSOperatorBuilder::Subtract(&raw mut (*R).javascript, &raw const feedback_source),
            SimplifiedOperatorBuilder::NumberSubtract(&raw mut (*R).simplified),
            JSOperatorBuilder::Multiply(&raw mut (*R).javascript, &raw const feedback_source),
            SimplifiedOperatorBuilder::NumberMultiply(&raw mut (*R).simplified),
            JSOperatorBuilder::Divide(&raw mut (*R).javascript, &raw const feedback_source),
            SimplifiedOperatorBuilder::NumberDivide(&raw mut (*R).simplified),
            JSOperatorBuilder::Modulus(&raw mut (*R).javascript, &raw const feedback_source),
            SimplifiedOperatorBuilder::NumberModulus(&raw mut (*R).simplified),
        ];
        let mut i: usize = 0;
        while i < rt::len(kNumberTypes.p()) {
            let p0 = JSTypedLoweringTester::Parameter(R, *(kNumberTypes.p() as *mut Type).add(i), 0);
            let mut j: usize = 0;
            while j < rt::len(kNumberTypes.p()) {
                let p1 = JSTypedLoweringTester::Parameter(R, *(kNumberTypes.p() as *mut Type).add(j), 1);
                let mut k: usize = 0;
                while k < rt::len(&raw const ops) {
                    let add = JSTypedLoweringTester::Binop(R, *(&raw mut ops as *mut *const Operator).add(k), p0, p1);
                    let r = JSTypedLoweringTester::reduce(R, add);
                    JSTypedLoweringTester::CheckBinop_Operator_ptr(
                        R,
                        *(&raw mut ops as *mut *const Operator).add(k.wrapping_add(1)),
                        r,
                    );
                    let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(p0, Node::InputAt(r, 0));
                    rt::check!(_cmp, V8_Fatal, c"p0 == r->InputAt(0)");
                    let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(p1, Node::InputAt(r, 1));
                    rt::check!(_cmp, V8_Fatal, c"p1 == r->InputAt(1)");
                    k = k.wrapping_add(2);
                }
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static JSTypedLoweringTesterTest_NumberBinops_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTesterTest_NumberBinops_Test_test_info_() {
    *JSTypedLoweringTesterTest_NumberBinops_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dad0);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NumberBinops".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    723,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                723,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                723,
            ),
            unique_ptr_dad0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTesterTest_NumberBinops_Test>>(
                    TestFactoryImpl::<JSTypedLoweringTesterTest_NumberBinops_Test>::internal_new_3a8f9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTest_NumberBinops_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

pub unsafe fn CheckToI32(old_input: *mut Node, new_input: *mut Node, is_signed: bool) {
    let old_type = NodeProperties::GetType(old_input);
    let new_type = NodeProperties::GetType(new_input);
    let expected_type = I32Type(is_signed);
    rt::check!(Type::Is(&raw const new_type, expected_type), V8_Fatal, c"new_type.Is(expected_type)");
    if Type::Is(&raw const old_type, expected_type) {
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(old_input, new_input);
        rt::check!(_cmp, V8_Fatal, c"old_input == new_input");
    } else if Node::opcode(new_input) == IrOpcode::kNumberConstant {
        let v = *OpParameter::<f64, OpEqualTo_f64, OpHash_f64>(Node::op(new_input));
        let e = if is_signed { FastD2I(v) as u32 } else { FastD2UI(v) } as f64;
        let _cmp = CmpEQImpl_f64_f64(e, v);
        rt::check!(_cmp, V8_Fatal, c"e == v");
    }
}

/// A helper class for testing lowering of bitwise shift operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSBitwiseShiftTypedLoweringTester {
    pub base: JSTypedLoweringTester,
    pub ops: [*const Operator; JSBitwiseShiftTypedLoweringTester::kNumberOps as usize],
    pub signedness: [bool; JSBitwiseShiftTypedLoweringTester::kNumberOps as usize],
}

impl rt::Destroy for JSBitwiseShiftTypedLoweringTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSBitwiseShiftTypedLoweringTester) { JSBitwiseShiftTypedLoweringTester::dtor(this) }
}

impl JSBitwiseShiftTypedLoweringTester {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTypedLoweringTester::dtor(this as *mut JSTypedLoweringTester); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        JSTypedLoweringTester::ctor(this as *mut JSTypedLoweringTester, isolate, zone, 0);
        let mut i: i32 = 0;
        let feedback_source =
            FeedbackSourceWithOneBinarySlot_JSTypedLoweringTester_ptr(this as *mut JSTypedLoweringTester);
        Self::set(
            this,
            i,
            JSOperatorBuilder::ShiftLeft(&raw mut (*this).base.javascript, &raw const feedback_source),
            true,
        );
        i = i.wrapping_add(1);
        Self::set(this, i, SimplifiedOperatorBuilder::NumberShiftLeft(&raw mut (*this).base.simplified), false);
        i = i.wrapping_add(1);
        Self::set(
            this,
            i,
            JSOperatorBuilder::ShiftRight(&raw mut (*this).base.javascript, &raw const feedback_source),
            true,
        );
        i = i.wrapping_add(1);
        Self::set(this, i, SimplifiedOperatorBuilder::NumberShiftRight(&raw mut (*this).base.simplified), false);
        i = i.wrapping_add(1);
        Self::set(
            this,
            i,
            JSOperatorBuilder::ShiftRightLogical(&raw mut (*this).base.javascript, &raw const feedback_source),
            false,
        );
        i = i.wrapping_add(1);
        Self::set(this, i, SimplifiedOperatorBuilder::NumberShiftRightLogical(&raw mut (*this).base.simplified), false);
        i = i.wrapping_add(1);
    }

    pub const kNumberOps: i32 = 6;

    #[inline]
    pub unsafe fn set(this: *mut Self, idx: i32, op: *const Operator, s: bool) {
        *(&raw mut (*this).ops as *mut *const Operator).offset(idx as isize) = op;
        *(&raw mut (*this).signedness as *mut bool).offset(idx as isize) = s;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_Int32BitwiseShifts_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_Int32BitwiseShifts_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTest_Int32BitwiseShifts_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTest_Int32BitwiseShifts_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTesterTest_Int32BitwiseShifts_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTesterTest_Int32BitwiseShifts_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTesterTest_Int32BitwiseShifts_Test),
    pub Setup:
        unsafe fn(*mut JSTypedLoweringTesterTest_Int32BitwiseShifts_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTesterTest_Int32BitwiseShifts_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTest_Int32BitwiseShifts_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTest_Int32BitwiseShifts_Test_vtable {
        destroy: JSTypedLoweringTesterTest_Int32BitwiseShifts_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTest_Int32BitwiseShifts_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTesterTest_Int32BitwiseShifts_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTesterTest_Int32BitwiseShifts_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTesterTest_Int32BitwiseShifts_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(R, JSBitwiseShiftTypedLoweringTester);
        JSBitwiseShiftTypedLoweringTester::ctor(
            R,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
        );
        let _R = rt::guard(R);
        let mut types: [Type; 14] = [
            Type::SignedSmall(),
            Type::UnsignedSmall(),
            Type::Negative32(),
            Type::Unsigned31(),
            Type::Unsigned32(),
            Type::Signed32(),
            Type::MinusZero(),
            Type::NaN(),
            Type::Undefined(),
            Type::Null(),
            Type::Boolean(),
            Type::Number(),
            Type::PlainNumber(),
            Type::String_(),
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const types) {
            let p0 = JSTypedLoweringTester::Parameter(
                R as *mut JSTypedLoweringTester,
                *(&raw mut types as *mut Type).add(i),
                0,
            );
            let mut j: usize = 0;
            while j < rt::len(&raw const types) {
                let p1 = JSTypedLoweringTester::Parameter(
                    R as *mut JSTypedLoweringTester,
                    *(&raw mut types as *mut Type).add(j),
                    1,
                );
                let mut k: i32 = 0;
                while k < JSBitwiseShiftTypedLoweringTester::kNumberOps {
                    let add = JSTypedLoweringTester::Binop(
                        R as *mut JSTypedLoweringTester,
                        *(&raw mut (*R).ops as *mut *const Operator).offset(k as isize),
                        p0,
                        p1,
                    );
                    let r = JSTypedLoweringTester::reduce(R as *mut JSTypedLoweringTester, add);
                    JSTypedLoweringTester::CheckBinop_Operator_ptr(
                        R as *mut JSTypedLoweringTester,
                        *(&raw mut (*R).ops as *mut *const Operator).offset(k.wrapping_add(1) as isize),
                        r,
                    );
                    let r0 = Node::InputAt(r, 0);
                    let r1 = Node::InputAt(r, 1);
                    CheckToI32(p0, r0, *(&raw mut (*R).signedness as *mut bool).offset(k as isize));
                    CheckToI32(p1, r1, false);
                    k = k.wrapping_add(2);
                }
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static JSTypedLoweringTesterTest_Int32BitwiseShifts_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTesterTest_Int32BitwiseShifts_Test_test_info_() {
    *JSTypedLoweringTesterTest_Int32BitwiseShifts_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6ed7);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Int32BitwiseShifts".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    791,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                791,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                791,
            ),
            unique_ptr_6ed7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTesterTest_Int32BitwiseShifts_Test>>(
                    TestFactoryImpl::<JSTypedLoweringTesterTest_Int32BitwiseShifts_Test>::internal_new_89cdb(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTest_Int32BitwiseShifts_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

/// A helper class for testing lowering of bitwise operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSBitwiseTypedLoweringTester {
    pub base: JSTypedLoweringTester,
    pub ops: [*const Operator; JSBitwiseTypedLoweringTester::kNumberOps as usize],
    pub signedness: [bool; JSBitwiseTypedLoweringTester::kNumberOps as usize],
}

impl rt::Destroy for JSBitwiseTypedLoweringTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSBitwiseTypedLoweringTester) { JSBitwiseTypedLoweringTester::dtor(this) }
}

impl JSBitwiseTypedLoweringTester {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTypedLoweringTester::dtor(this as *mut JSTypedLoweringTester); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        JSTypedLoweringTester::ctor(this as *mut JSTypedLoweringTester, isolate, zone, 0);
        let mut i: i32 = 0;
        let feedback_source =
            FeedbackSourceWithOneBinarySlot_JSTypedLoweringTester_ptr(this as *mut JSTypedLoweringTester);
        Self::set(
            this,
            i,
            JSOperatorBuilder::BitwiseOr(&raw mut (*this).base.javascript, &raw const feedback_source),
            true,
        );
        i = i.wrapping_add(1);
        Self::set(this, i, SimplifiedOperatorBuilder::NumberBitwiseOr(&raw mut (*this).base.simplified), true);
        i = i.wrapping_add(1);
        Self::set(
            this,
            i,
            JSOperatorBuilder::BitwiseXor(&raw mut (*this).base.javascript, &raw const feedback_source),
            true,
        );
        i = i.wrapping_add(1);
        Self::set(this, i, SimplifiedOperatorBuilder::NumberBitwiseXor(&raw mut (*this).base.simplified), true);
        i = i.wrapping_add(1);
        Self::set(
            this,
            i,
            JSOperatorBuilder::BitwiseAnd(&raw mut (*this).base.javascript, &raw const feedback_source),
            true,
        );
        i = i.wrapping_add(1);
        Self::set(this, i, SimplifiedOperatorBuilder::NumberBitwiseAnd(&raw mut (*this).base.simplified), true);
        i = i.wrapping_add(1);
    }

    pub const kNumberOps: i32 = 6;

    #[inline]
    pub unsafe fn set(this: *mut Self, idx: i32, op: *const Operator, s: bool) {
        *(&raw mut (*this).ops as *mut *const Operator).offset(idx as isize) = op;
        *(&raw mut (*this).signedness as *mut bool).offset(idx as isize) = s;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_Int32BitwiseBinops_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_Int32BitwiseBinops_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTest_Int32BitwiseBinops_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTest_Int32BitwiseBinops_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTesterTest_Int32BitwiseBinops_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTesterTest_Int32BitwiseBinops_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTesterTest_Int32BitwiseBinops_Test),
    pub Setup:
        unsafe fn(*mut JSTypedLoweringTesterTest_Int32BitwiseBinops_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTesterTest_Int32BitwiseBinops_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTest_Int32BitwiseBinops_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTest_Int32BitwiseBinops_Test_vtable {
        destroy: JSTypedLoweringTesterTest_Int32BitwiseBinops_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTest_Int32BitwiseBinops_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTesterTest_Int32BitwiseBinops_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTesterTest_Int32BitwiseBinops_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTesterTest_Int32BitwiseBinops_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(R, JSBitwiseTypedLoweringTester);
        JSBitwiseTypedLoweringTester::ctor(
            R,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
        );
        let _R = rt::guard(R);
        let mut types: [Type; 13] = [
            Type::SignedSmall(),
            Type::UnsignedSmall(),
            Type::Unsigned32(),
            Type::Signed32(),
            Type::MinusZero(),
            Type::NaN(),
            Type::OrderedNumber(),
            Type::PlainNumber(),
            Type::Undefined(),
            Type::Null(),
            Type::Boolean(),
            Type::Number(),
            Type::String_(),
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const types) {
            let p0 = JSTypedLoweringTester::Parameter(
                R as *mut JSTypedLoweringTester,
                *(&raw mut types as *mut Type).add(i),
                0,
            );
            let mut j: usize = 0;
            while j < rt::len(&raw const types) {
                let p1 = JSTypedLoweringTester::Parameter(
                    R as *mut JSTypedLoweringTester,
                    *(&raw mut types as *mut Type).add(j),
                    1,
                );
                let mut k: i32 = 0;
                while k < JSBitwiseTypedLoweringTester::kNumberOps {
                    let add = JSTypedLoweringTester::Binop(
                        R as *mut JSTypedLoweringTester,
                        *(&raw mut (*R).ops as *mut *const Operator).offset(k as isize),
                        p0,
                        p1,
                    );
                    let r = JSTypedLoweringTester::reduce(R as *mut JSTypedLoweringTester, add);
                    JSTypedLoweringTester::CheckBinop_Operator_ptr(
                        R as *mut JSTypedLoweringTester,
                        *(&raw mut (*R).ops as *mut *const Operator).offset(k.wrapping_add(1) as isize),
                        r,
                    );
                    CheckToI32(p0, Node::InputAt(r, 0), *(&raw mut (*R).signedness as *mut bool).offset(k as isize));
                    CheckToI32(
                        p1,
                        Node::InputAt(r, 1),
                        *(&raw mut (*R).signedness as *mut bool).offset(k.wrapping_add(1) as isize),
                    );
                    k = k.wrapping_add(2);
                }
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static JSTypedLoweringTesterTest_Int32BitwiseBinops_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTesterTest_Int32BitwiseBinops_Test_test_info_() {
    *JSTypedLoweringTesterTest_Int32BitwiseBinops_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d9be);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Int32BitwiseBinops".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    847,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                847,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                847,
            ),
            unique_ptr_d9be::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTesterTest_Int32BitwiseBinops_Test>>(
                    TestFactoryImpl::<JSTypedLoweringTesterTest_Int32BitwiseBinops_Test>::internal_new_7a64b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTest_Int32BitwiseBinops_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_JSToNumber1_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_JSToNumber1_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTest_JSToNumber1_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTest_JSToNumber1_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTesterTest_JSToNumber1_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTesterTest_JSToNumber1_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTesterTest_JSToNumber1_Test),
    pub Setup: unsafe fn(*mut JSTypedLoweringTesterTest_JSToNumber1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTesterTest_JSToNumber1_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTest_JSToNumber1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTest_JSToNumber1_Test_vtable {
        destroy: JSTypedLoweringTesterTest_JSToNumber1_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTest_JSToNumber1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTesterTest_JSToNumber1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTesterTest_JSToNumber1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTesterTest_JSToNumber1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(R, JSTypedLoweringTester);
        JSTypedLoweringTester::ctor(
            R,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            0,
        );
        let _R = rt::guard(R);
        let ton = JSOperatorBuilder::ToNumber(&raw mut (*R).javascript);
        let mut i: usize = 0;
        while i < rt::len(kNumberTypes.p()) {
            // ToNumber(number)
            let r = JSTypedLoweringTester::ReduceUnop(R, ton, *(kNumberTypes.p() as *mut Type).add(i));
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(IrOpcode::kParameter, Node::opcode(r));
            rt::check!(_cmp, V8_Fatal, c"IrOpcode::kParameter == r->opcode()");
            i = i.wrapping_add(1);
        }
        // ToNumber(undefined)
        let r = JSTypedLoweringTester::ReduceUnop(R, ton, Type::Undefined());
        JSTypedLoweringTester::CheckNaN(R, r);
        // ToNumber(null)
        let r = JSTypedLoweringTester::ReduceUnop(R, ton, Type::Null());
        JSTypedLoweringTester::CheckNumberConstant(R, 0.0, r);
    }
}

pub static JSTypedLoweringTesterTest_JSToNumber1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTesterTest_JSToNumber1_Test_test_info_() {
    *JSTypedLoweringTesterTest_JSToNumber1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c6a1);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSToNumber1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    876,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                876,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                876,
            ),
            unique_ptr_c6a1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTesterTest_JSToNumber1_Test>>(
                    TestFactoryImpl::<JSTypedLoweringTesterTest_JSToNumber1_Test>::internal_new_ad803(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTest_JSToNumber1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_JSToNumber_replacement_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_JSToNumber_replacement_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTest_JSToNumber_replacement_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTest_JSToNumber_replacement_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTesterTest_JSToNumber_replacement_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTesterTest_JSToNumber_replacement_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTesterTest_JSToNumber_replacement_Test),
    pub Setup: unsafe fn(
        *mut JSTypedLoweringTesterTest_JSToNumber_replacement_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTesterTest_JSToNumber_replacement_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTest_JSToNumber_replacement_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTest_JSToNumber_replacement_Test_vtable {
        destroy: JSTypedLoweringTesterTest_JSToNumber_replacement_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTest_JSToNumber_replacement_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTesterTest_JSToNumber_replacement_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTesterTest_JSToNumber_replacement_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTesterTest_JSToNumber_replacement_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(R, JSTypedLoweringTester);
        JSTypedLoweringTester::ctor(
            R,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            0,
        );
        let _R = rt::guard(R);
        let mut types: [Type; 3] = [Type::Null(), Type::Undefined(), Type::Number()];
        let mut i: usize = 0;
        while i < rt::len(&raw const types) {
            let n = JSTypedLoweringTester::Parameter(R, *(&raw mut types as *mut Type).add(i), 0);
            let c = TFGraph::NewNode_Node_ptr_6ece(
                &raw mut (*R).graph,
                JSOperatorBuilder::ToNumber(&raw mut (*R).javascript),
                n,
                JSTypedLoweringTester::context(R),
                JSTypedLoweringTester::EmptyFrameState(R, JSTypedLoweringTester::context(R)),
                JSTypedLoweringTester::start(R),
                JSTypedLoweringTester::start(R),
            );
            let effect_use = JSTypedLoweringTester::UseForEffect(R, c);
            let add = TFGraph::NewNode_Node_ptr_Node_ptr(
                &raw mut (*R).graph,
                SimplifiedOperatorBuilder::ReferenceEqual(&raw mut (*R).simplified),
                n,
                c,
            );
            JSTypedLoweringTester::CheckEffectInput(R, c, effect_use);
            let r = JSTypedLoweringTester::reduce(R, c);
            if Type::Is((&raw mut types as *mut Type).add(i), Type::Number()) {
                let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(n, r);
                rt::check!(_cmp, V8_Fatal, c"n == r");
            } else {
                let _cmp = base_CmpEQImpl_T_T_424_88ed3(IrOpcode::kNumberConstant, Node::opcode(r));
                rt::check!(_cmp, V8_Fatal, c"IrOpcode::kNumberConstant == r->opcode()");
            }
            let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(n, Node::InputAt(add, 0));
            rt::check!(_cmp, V8_Fatal, c"n == add->InputAt(0)");
            let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(r, Node::InputAt(add, 1));
            rt::check!(_cmp, V8_Fatal, c"r == add->InputAt(1)");
            JSTypedLoweringTester::CheckEffectInput(R, JSTypedLoweringTester::start(R), effect_use);
            i = i.wrapping_add(1);
        }
    }
}

pub static JSTypedLoweringTesterTest_JSToNumber_replacement_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTesterTest_JSToNumber_replacement_Test_test_info_() {
    *JSTypedLoweringTesterTest_JSToNumber_replacement_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2550);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSToNumber_replacement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    896,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                896,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                896,
            ),
            unique_ptr_2550::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTesterTest_JSToNumber_replacement_Test>>(
                    TestFactoryImpl::<JSTypedLoweringTesterTest_JSToNumber_replacement_Test>::internal_new_235b4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTest_JSToNumber_replacement_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_JSToNumberOfConstant_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_JSToNumberOfConstant_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTest_JSToNumberOfConstant_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTest_JSToNumberOfConstant_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTesterTest_JSToNumberOfConstant_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTesterTest_JSToNumberOfConstant_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTesterTest_JSToNumberOfConstant_Test),
    pub Setup:
        unsafe fn(*mut JSTypedLoweringTesterTest_JSToNumberOfConstant_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTesterTest_JSToNumberOfConstant_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTest_JSToNumberOfConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTest_JSToNumberOfConstant_Test_vtable {
        destroy: JSTypedLoweringTesterTest_JSToNumberOfConstant_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTest_JSToNumberOfConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTesterTest_JSToNumberOfConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTesterTest_JSToNumberOfConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTesterTest_JSToNumberOfConstant_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(R, JSTypedLoweringTester);
        JSTypedLoweringTester::ctor(
            R,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            0,
        );
        let _R = rt::guard(R);
        let mut ops: [*const Operator; 3] = [
            CommonOperatorBuilder::NumberConstant(&raw mut (*R).common, 0.0),
            CommonOperatorBuilder::NumberConstant(&raw mut (*R).common, -1.0),
            CommonOperatorBuilder::NumberConstant(&raw mut (*R).common, 0.1),
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const ops) {
            let n = TFGraph::NewNode(&raw mut (*R).graph, *(&raw mut ops as *mut *const Operator).add(i));
            let convert = JSTypedLoweringTester::Unop(R, JSOperatorBuilder::ToNumber(&raw mut (*R).javascript), n);
            let r = JSTypedLoweringTester::reduce(R, convert);
            // Note that either outcome below is correct. It only depends on whether
            // the types of constants are eagerly computed or only computed by the
            // typing pass.
            if Type::Is(&NodeProperties::GetType(n), Type::Number()) {
                // If number constants are eagerly typed, then reduction should
                // remove the ToNumber.
                let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(n, r);
                rt::check!(_cmp, V8_Fatal, c"n == r");
            } else {
                // Otherwise, type-based lowering should only look at the type, and
                // *not* try to constant fold.
                let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(convert, r);
                rt::check!(_cmp, V8_Fatal, c"convert == r");
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static JSTypedLoweringTesterTest_JSToNumberOfConstant_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTesterTest_JSToNumberOfConstant_Test_test_info_() {
    *JSTypedLoweringTesterTest_JSToNumberOfConstant_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6596);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSToNumberOfConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    924,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                924,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                924,
            ),
            unique_ptr_6596::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTesterTest_JSToNumberOfConstant_Test>>(
                    TestFactoryImpl::<JSTypedLoweringTesterTest_JSToNumberOfConstant_Test>::internal_new_17ea9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTest_JSToNumberOfConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_JSToNumberOfNumberOrOtherPrimitive_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_JSToNumberOfNumberOrOtherPrimitive_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTest_JSToNumberOfNumberOrOtherPrimitive_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTest_JSToNumberOfNumberOrOtherPrimitive_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTesterTest_JSToNumberOfNumberOrOtherPrimitive_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTesterTest_JSToNumberOfNumberOrOtherPrimitive_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTesterTest_JSToNumberOfNumberOrOtherPrimitive_Test),
    pub Setup: unsafe fn(
        *mut JSTypedLoweringTesterTest_JSToNumberOfNumberOrOtherPrimitive_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTesterTest_JSToNumberOfNumberOrOtherPrimitive_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTest_JSToNumberOfNumberOrOtherPrimitive_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTest_JSToNumberOfNumberOrOtherPrimitive_Test_vtable {
        destroy: JSTypedLoweringTesterTest_JSToNumberOfNumberOrOtherPrimitive_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTest_JSToNumberOfNumberOrOtherPrimitive_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTesterTest_JSToNumberOfNumberOrOtherPrimitive_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTesterTest_JSToNumberOfNumberOrOtherPrimitive_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTesterTest_JSToNumberOfNumberOrOtherPrimitive_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(R, JSTypedLoweringTester);
        JSTypedLoweringTester::ctor(
            R,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            0,
        );
        let _R = rt::guard(R);
        let mut others: [Type; 4] = [Type::Undefined(), Type::Null(), Type::Boolean(), Type::String_()];
        let mut i: usize = 0;
        while i < rt::len(&raw const others) {
            let t = Type::Union(
                Type::Number(),
                *(&raw mut others as *mut Type).add(i),
                JSTypedLoweringTester::main_zone(R),
            );
            let r = JSTypedLoweringTester::ReduceUnop(R, JSOperatorBuilder::ToNumber(&raw mut (*R).javascript), t);
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(IrOpcode::kPlainPrimitiveToNumber, Node::opcode(r));
            rt::check!(_cmp, V8_Fatal, c"IrOpcode::kPlainPrimitiveToNumber == r->opcode()");
            i = i.wrapping_add(1);
        }
    }
}

pub static JSTypedLoweringTesterTest_JSToNumberOfNumberOrOtherPrimitive_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTesterTest_JSToNumberOfNumberOrOtherPrimitive_Test_test_info_() {
    *JSTypedLoweringTesterTest_JSToNumberOfNumberOrOtherPrimitive_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8cd1);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSToNumberOfNumberOrOtherPrimitive".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    950,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                950,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                950,
            ),
            unique_ptr_8cd1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<JSTypedLoweringTesterTest_JSToNumberOfNumberOrOtherPrimitive_Test>,
                >(TestFactoryImpl::<
                    JSTypedLoweringTesterTest_JSToNumberOfNumberOrOtherPrimitive_Test,
                >::internal_new_e68bd());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTest_JSToNumberOfNumberOrOtherPrimitive_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_JSToString1_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_JSToString1_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTest_JSToString1_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTest_JSToString1_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTesterTest_JSToString1_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTesterTest_JSToString1_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTesterTest_JSToString1_Test),
    pub Setup: unsafe fn(*mut JSTypedLoweringTesterTest_JSToString1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTesterTest_JSToString1_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTest_JSToString1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTest_JSToString1_Test_vtable {
        destroy: JSTypedLoweringTesterTest_JSToString1_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTest_JSToString1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTesterTest_JSToString1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTesterTest_JSToString1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTesterTest_JSToString1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(R, JSTypedLoweringTester);
        JSTypedLoweringTester::ctor(
            R,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            0,
        );
        let _R = rt::guard(R);
        let mut i: usize = 0;
        while i < rt::len(kStringTypes.p()) {
            let r = JSTypedLoweringTester::ReduceUnop(
                R,
                JSOperatorBuilder::ToString(&raw mut (*R).javascript),
                *(kStringTypes.p() as *mut Type).add(i),
            );
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(IrOpcode::kParameter, Node::opcode(r));
            rt::check!(_cmp, V8_Fatal, c"IrOpcode::kParameter == r->opcode()");
            i = i.wrapping_add(1);
        }
        let op = JSOperatorBuilder::ToString(&raw mut (*R).javascript);
        // ToString(undefined) => "undefined"
        let r = JSTypedLoweringTester::ReduceUnop(R, op, Type::Undefined());
        JSTypedLoweringTester::CheckHandle(
            R,
            DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_undefined_string_21d3e(
                    Isolate::factory((*R).isolate) as *mut FactoryBase<Factory>
                ),
            ),
            r,
        );
        // ToString(null) => "null"
        let r = JSTypedLoweringTester::ReduceUnop(R, op, Type::Null());
        JSTypedLoweringTester::CheckHandle(
            R,
            DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_null_string_26a5c(
                    Isolate::factory((*R).isolate) as *mut FactoryBase<Factory>
                ),
            ),
            r,
        );
        // ToString(boolean)
        let r = JSTypedLoweringTester::ReduceUnop(R, op, Type::Boolean());
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(IrOpcode::kSelect, Node::opcode(r));
        rt::check!(_cmp, V8_Fatal, c"IrOpcode::kSelect == r->opcode()");
        // ToString(number)
        let r = JSTypedLoweringTester::ReduceUnop(R, op, Type::Number());
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(IrOpcode::kNumberToString, Node::opcode(r));
        rt::check!(_cmp, V8_Fatal, c"IrOpcode::kNumberToString == r->opcode()");
        // ToString(string)
        let r = JSTypedLoweringTester::ReduceUnop(R, op, Type::String_());
        // No-op
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(IrOpcode::kParameter, Node::opcode(r));
        rt::check!(_cmp, V8_Fatal, c"IrOpcode::kParameter == r->opcode()");
        // ToString(object)
        let r = JSTypedLoweringTester::ReduceUnop(R, op, Type::Object());
        // No reduction.
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(IrOpcode::kJSToString, Node::opcode(r));
        rt::check!(_cmp, V8_Fatal, c"IrOpcode::kJSToString == r->opcode()");
    }
}

pub static JSTypedLoweringTesterTest_JSToString1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTesterTest_JSToString1_Test_test_info_() {
    *JSTypedLoweringTesterTest_JSToString1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8f48);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSToString1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    962,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                962,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                962,
            ),
            unique_ptr_8f48::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTesterTest_JSToString1_Test>>(
                    TestFactoryImpl::<JSTypedLoweringTesterTest_JSToString1_Test>::internal_new_a1faa(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTest_JSToString1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_JSToString_replacement_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_JSToString_replacement_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTest_JSToString_replacement_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTest_JSToString_replacement_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTesterTest_JSToString_replacement_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTesterTest_JSToString_replacement_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTesterTest_JSToString_replacement_Test),
    pub Setup: unsafe fn(
        *mut JSTypedLoweringTesterTest_JSToString_replacement_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTesterTest_JSToString_replacement_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTest_JSToString_replacement_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTest_JSToString_replacement_Test_vtable {
        destroy: JSTypedLoweringTesterTest_JSToString_replacement_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTest_JSToString_replacement_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTesterTest_JSToString_replacement_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTesterTest_JSToString_replacement_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTesterTest_JSToString_replacement_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(R, JSTypedLoweringTester);
        JSTypedLoweringTester::ctor(
            R,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            0,
        );
        let _R = rt::guard(R);
        let mut types: [Type; 3] = [Type::Null(), Type::Undefined(), Type::String_()];
        let mut i: usize = 0;
        while i < rt::len(&raw const types) {
            let n = JSTypedLoweringTester::Parameter(R, *(&raw mut types as *mut Type).add(i), 0);
            let c = TFGraph::NewNode_Node_ptr_6ece(
                &raw mut (*R).graph,
                JSOperatorBuilder::ToString(&raw mut (*R).javascript),
                n,
                JSTypedLoweringTester::context(R),
                JSTypedLoweringTester::EmptyFrameState(R, JSTypedLoweringTester::context(R)),
                JSTypedLoweringTester::start(R),
                JSTypedLoweringTester::start(R),
            );
            let effect_use = JSTypedLoweringTester::UseForEffect(R, c);
            let add = TFGraph::NewNode_Node_ptr_Node_ptr(
                &raw mut (*R).graph,
                SimplifiedOperatorBuilder::ReferenceEqual(&raw mut (*R).simplified),
                n,
                c,
            );
            JSTypedLoweringTester::CheckEffectInput(R, c, effect_use);
            let r = JSTypedLoweringTester::reduce(R, c);
            if Type::Is((&raw mut types as *mut Type).add(i), Type::String_()) {
                let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(n, r);
                rt::check!(_cmp, V8_Fatal, c"n == r");
            } else {
                let _cmp = base_CmpEQImpl_T_T_424_88ed3(IrOpcode::kHeapConstant, Node::opcode(r));
                rt::check!(_cmp, V8_Fatal, c"IrOpcode::kHeapConstant == r->opcode()");
            }
            let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(n, Node::InputAt(add, 0));
            rt::check!(_cmp, V8_Fatal, c"n == add->InputAt(0)");
            let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(r, Node::InputAt(add, 1));
            rt::check!(_cmp, V8_Fatal, c"r == add->InputAt(1)");
            JSTypedLoweringTester::CheckEffectInput(R, JSTypedLoweringTester::start(R), effect_use);
            i = i.wrapping_add(1);
        }
    }
}

pub static JSTypedLoweringTesterTest_JSToString_replacement_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTesterTest_JSToString_replacement_Test_test_info_() {
    *JSTypedLoweringTesterTest_JSToString_replacement_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a839);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSToString_replacement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1003,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1003,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1003,
            ),
            unique_ptr_a839::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTesterTest_JSToString_replacement_Test>>(
                    TestFactoryImpl::<JSTypedLoweringTesterTest_JSToString_replacement_Test>::internal_new_60ee5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTest_JSToString_replacement_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_StringComparison_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_StringComparison_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTest_StringComparison_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTest_StringComparison_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTesterTest_StringComparison_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTesterTest_StringComparison_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTesterTest_StringComparison_Test),
    pub Setup:
        unsafe fn(*mut JSTypedLoweringTesterTest_StringComparison_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTesterTest_StringComparison_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTest_StringComparison_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTest_StringComparison_Test_vtable {
        destroy: JSTypedLoweringTesterTest_StringComparison_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTest_StringComparison_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTesterTest_StringComparison_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTesterTest_StringComparison_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTesterTest_StringComparison_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(R, JSTypedLoweringTester);
        JSTypedLoweringTester::ctor(
            R,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            0,
        );
        let _R = rt::guard(R);
        let mut ops: [*const Operator; 8] = [
            JSOperatorBuilder::LessThan(&raw mut (*R).javascript, compare_operation_hint::kNone),
            SimplifiedOperatorBuilder::StringLessThan(&raw mut (*R).simplified),
            JSOperatorBuilder::LessThanOrEqual(&raw mut (*R).javascript, compare_operation_hint::kNone),
            SimplifiedOperatorBuilder::StringLessThanOrEqual(&raw mut (*R).simplified),
            JSOperatorBuilder::GreaterThan(&raw mut (*R).javascript, compare_operation_hint::kNone),
            SimplifiedOperatorBuilder::StringLessThan(&raw mut (*R).simplified),
            JSOperatorBuilder::GreaterThanOrEqual(&raw mut (*R).javascript, compare_operation_hint::kNone),
            SimplifiedOperatorBuilder::StringLessThanOrEqual(&raw mut (*R).simplified),
        ];
        let mut i: usize = 0;
        while i < rt::len(kStringTypes.p()) {
            let p0 = JSTypedLoweringTester::Parameter(R, *(kStringTypes.p() as *mut Type).add(i), 0);
            let mut j: usize = 0;
            while j < rt::len(kStringTypes.p()) {
                let p1 = JSTypedLoweringTester::Parameter(R, *(kStringTypes.p() as *mut Type).add(j), 1);
                let mut k: usize = 0;
                while k < rt::len(&raw const ops) {
                    let cmp = JSTypedLoweringTester::Binop(R, *(&raw mut ops as *mut *const Operator).add(k), p0, p1);
                    let r = JSTypedLoweringTester::reduce(R, cmp);
                    JSTypedLoweringTester::CheckBinop_Operator_ptr(
                        R,
                        *(&raw mut ops as *mut *const Operator).add(k.wrapping_add(1)),
                        r,
                    );
                    if k >= 4 {
                        // GreaterThan and GreaterThanOrEqual commute the inputs
                        // and use the LessThan and LessThanOrEqual operators.
                        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(p1, Node::InputAt(r, 0));
                        rt::check!(_cmp, V8_Fatal, c"p1 == r->InputAt(0)");
                        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(p0, Node::InputAt(r, 1));
                        rt::check!(_cmp, V8_Fatal, c"p0 == r->InputAt(1)");
                    } else {
                        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(p0, Node::InputAt(r, 0));
                        rt::check!(_cmp, V8_Fatal, c"p0 == r->InputAt(0)");
                        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(p1, Node::InputAt(r, 1));
                        rt::check!(_cmp, V8_Fatal, c"p1 == r->InputAt(1)");
                    }
                    k = k.wrapping_add(2);
                }
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static JSTypedLoweringTesterTest_StringComparison_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTesterTest_StringComparison_Test_test_info_() {
    *JSTypedLoweringTesterTest_StringComparison_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c3b9);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StringComparison".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1031,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1031,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1031,
            ),
            unique_ptr_c3b9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTesterTest_StringComparison_Test>>(
                    TestFactoryImpl::<JSTypedLoweringTesterTest_StringComparison_Test>::internal_new_5ff79(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTest_StringComparison_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

pub unsafe fn CheckIsConvertedToNumber(val: *mut Node, converted: *mut Node) {
    if Type::Is(&NodeProperties::GetType(val), Type::Number()) {
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(val, converted);
        rt::check!(_cmp, V8_Fatal, c"val == converted");
    } else {
        if Node::opcode(converted) == IrOpcode::kNumberConstant {
            return;
        }
        rt::check!(IrOpcode::kJSToNumber == Node::opcode(converted) || IrOpcode::kJSToNumberConvertBigInt == Node::opcode(converted), V8_Fatal, c"IrOpcode::kJSToNumber == converted->opcode() || IrOpcode::kJSToNumberConvertBigInt == converted->opcode()");
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(val, Node::InputAt(converted, 0));
        rt::check!(_cmp, V8_Fatal, c"val == converted->InputAt(0)");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_NumberComparison_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_NumberComparison_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTest_NumberComparison_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTest_NumberComparison_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTesterTest_NumberComparison_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTesterTest_NumberComparison_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTesterTest_NumberComparison_Test),
    pub Setup:
        unsafe fn(*mut JSTypedLoweringTesterTest_NumberComparison_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTesterTest_NumberComparison_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTest_NumberComparison_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTest_NumberComparison_Test_vtable {
        destroy: JSTypedLoweringTesterTest_NumberComparison_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTest_NumberComparison_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTesterTest_NumberComparison_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTesterTest_NumberComparison_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTesterTest_NumberComparison_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(R, JSTypedLoweringTester);
        JSTypedLoweringTester::ctor(
            R,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            0,
        );
        let _R = rt::guard(R);
        let mut ops: [*const Operator; 8] = [
            JSOperatorBuilder::LessThan(&raw mut (*R).javascript, compare_operation_hint::kNone),
            SimplifiedOperatorBuilder::NumberLessThan(&raw mut (*R).simplified),
            JSOperatorBuilder::LessThanOrEqual(&raw mut (*R).javascript, compare_operation_hint::kNone),
            SimplifiedOperatorBuilder::NumberLessThanOrEqual(&raw mut (*R).simplified),
            JSOperatorBuilder::GreaterThan(&raw mut (*R).javascript, compare_operation_hint::kNone),
            SimplifiedOperatorBuilder::NumberLessThan(&raw mut (*R).simplified),
            JSOperatorBuilder::GreaterThanOrEqual(&raw mut (*R).javascript, compare_operation_hint::kNone),
            SimplifiedOperatorBuilder::NumberLessThanOrEqual(&raw mut (*R).simplified),
        ];
        let p0 = JSTypedLoweringTester::Parameter(R, Type::Number(), 0);
        let p1 = JSTypedLoweringTester::Parameter(R, Type::Number(), 1);
        let mut k: usize = 0;
        while k < rt::len(&raw const ops) {
            let cmp = JSTypedLoweringTester::Binop(R, *(&raw mut ops as *mut *const Operator).add(k), p0, p1);
            let r = JSTypedLoweringTester::reduce(R, cmp);
            JSTypedLoweringTester::CheckBinop_Operator_ptr(
                R,
                *(&raw mut ops as *mut *const Operator).add(k.wrapping_add(1)),
                r,
            );
            if k >= 4 {
                // GreaterThan and GreaterThanOrEqual commute the inputs
                // and use the LessThan and LessThanOrEqual operators.
                CheckIsConvertedToNumber(p1, Node::InputAt(r, 0));
                CheckIsConvertedToNumber(p0, Node::InputAt(r, 1));
            } else {
                CheckIsConvertedToNumber(p0, Node::InputAt(r, 0));
                CheckIsConvertedToNumber(p1, Node::InputAt(r, 1));
            }
            k = k.wrapping_add(2);
        }
    }
}

pub static JSTypedLoweringTesterTest_NumberComparison_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTesterTest_NumberComparison_Test_test_info_() {
    *JSTypedLoweringTesterTest_NumberComparison_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1f09);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NumberComparison".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1079,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1079,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1079,
            ),
            unique_ptr_1f09::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTesterTest_NumberComparison_Test>>(
                    TestFactoryImpl::<JSTypedLoweringTesterTest_NumberComparison_Test>::internal_new_d7e77(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTest_NumberComparison_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_MixedComparison1_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_MixedComparison1_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTest_MixedComparison1_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTest_MixedComparison1_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTesterTest_MixedComparison1_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTesterTest_MixedComparison1_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTesterTest_MixedComparison1_Test),
    pub Setup:
        unsafe fn(*mut JSTypedLoweringTesterTest_MixedComparison1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTesterTest_MixedComparison1_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTest_MixedComparison1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTest_MixedComparison1_Test_vtable {
        destroy: JSTypedLoweringTesterTest_MixedComparison1_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTest_MixedComparison1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTesterTest_MixedComparison1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTesterTest_MixedComparison1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTesterTest_MixedComparison1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(R, JSTypedLoweringTester);
        JSTypedLoweringTester::ctor(
            R,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            0,
        );
        let _R = rt::guard(R);
        let mut types: [Type; 3] = [
            Type::Number(),
            Type::String_(),
            Type::Union(Type::Number(), Type::String_(), JSTypedLoweringTester::main_zone(R)),
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const types) {
            let p0 = JSTypedLoweringTester::Parameter(R, *(&raw mut types as *mut Type).add(i), 0);
            let mut j: usize = 0;
            while j < rt::len(&raw const types) {
                let p1 = JSTypedLoweringTester::Parameter(R, *(&raw mut types as *mut Type).add(j), 1);
                let less_than = JSOperatorBuilder::LessThan(&raw mut (*R).javascript, compare_operation_hint::kNone);
                let cmp = JSTypedLoweringTester::Binop(R, less_than, p0, p1);
                let r = JSTypedLoweringTester::reduce(R, cmp);
                if Type::Is((&raw mut types as *mut Type).add(i), Type::String_())
                    && Type::Is((&raw mut types as *mut Type).add(j), Type::String_())
                {
                    JSTypedLoweringTester::CheckBinop_Operator_ptr(
                        R,
                        SimplifiedOperatorBuilder::StringLessThan(&raw mut (*R).simplified),
                        r,
                    );
                } else if (Type::Is((&raw mut types as *mut Type).add(i), Type::Number())
                    && Type::Is((&raw mut types as *mut Type).add(j), Type::Number()))
                    || (!Type::Maybe((&raw mut types as *mut Type).add(i), Type::String_())
                        || !Type::Maybe((&raw mut types as *mut Type).add(j), Type::String_()))
                {
                    JSTypedLoweringTester::CheckBinop_Operator_ptr(
                        R,
                        SimplifiedOperatorBuilder::NumberLessThan(&raw mut (*R).simplified),
                        r,
                    );
                } else {
                    // No reduction of mixed types.
                    let _cmp = base_CmpEQImpl_T_T_424_c67f9::<Operator>(Node::op(r), less_than);
                    rt::check!(_cmp, V8_Fatal, c"r->op() == less_than");
                }
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static JSTypedLoweringTesterTest_MixedComparison1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTesterTest_MixedComparison1_Test_test_info_() {
    *JSTypedLoweringTesterTest_MixedComparison1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9b68);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MixedComparison1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1112,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1112,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1112,
            ),
            unique_ptr_9b68::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTesterTest_MixedComparison1_Test>>(
                    TestFactoryImpl::<JSTypedLoweringTesterTest_MixedComparison1_Test>::internal_new_9e1ec(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTest_MixedComparison1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_RemoveToNumberEffects_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_RemoveToNumberEffects_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTest_RemoveToNumberEffects_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTest_RemoveToNumberEffects_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTesterTest_RemoveToNumberEffects_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTesterTest_RemoveToNumberEffects_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTesterTest_RemoveToNumberEffects_Test),
    pub Setup:
        unsafe fn(*mut JSTypedLoweringTesterTest_RemoveToNumberEffects_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTesterTest_RemoveToNumberEffects_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTest_RemoveToNumberEffects_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTest_RemoveToNumberEffects_Test_vtable {
        destroy: JSTypedLoweringTesterTest_RemoveToNumberEffects_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTest_RemoveToNumberEffects_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTesterTest_RemoveToNumberEffects_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTesterTest_RemoveToNumberEffects_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTesterTest_RemoveToNumberEffects_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(R, JSTypedLoweringTester);
        JSTypedLoweringTester::ctor(
            R,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            0,
        );
        let _R = rt::guard(R);
        let feedback_source = FeedbackSourceWithOneBinarySlot_JSTypedLoweringTester_ptr(R);
        let feedback = JSTypedLoweringTester::UndefinedConstant(R);
        let mut effect_use: *mut Node = std::ptr::null_mut::<Node>();
        let zero =
            TFGraph::NewNode(&raw mut (*R).graph, CommonOperatorBuilder::NumberConstant(&raw mut (*R).common, 0.0));
        for i in 0..10i32 {
            let p0 = JSTypedLoweringTester::Parameter(R, Type::Number(), 0);
            let ton = JSTypedLoweringTester::Unop(R, JSOperatorBuilder::ToNumber(&raw mut (*R).javascript), p0);
            let frame_state = JSTypedLoweringTester::EmptyFrameState(R, JSTypedLoweringTester::context(R));
            effect_use = std::ptr::null_mut::<Node>();
            match i {
                0 => {
                    let _cmp = base_CmpEQImpl_T_T_424_52daf(
                        1,
                        OperatorProperties::GetFrameStateInputCount(JSOperatorBuilder::ToNumber(
                            &raw mut (*R).javascript,
                        )),
                    );
                    rt::check!(
                        _cmp,
                        V8_Fatal,
                        c"1 == OperatorProperties::GetFrameStateInputCount( R.javascript.ToNumber())"
                    );
                    effect_use = TFGraph::NewNode_Node_ptr_6ece(
                        &raw mut (*R).graph,
                        JSOperatorBuilder::ToNumber(&raw mut (*R).javascript),
                        p0,
                        JSTypedLoweringTester::context(R),
                        frame_state,
                        ton,
                        JSTypedLoweringTester::start(R),
                    );
                }
                1 => {
                    let _cmp = base_CmpEQImpl_T_T_424_52daf(
                        1,
                        OperatorProperties::GetFrameStateInputCount(JSOperatorBuilder::ToNumber(
                            &raw mut (*R).javascript,
                        )),
                    );
                    rt::check!(
                        _cmp,
                        V8_Fatal,
                        c"1 == OperatorProperties::GetFrameStateInputCount( R.javascript.ToNumber())"
                    );
                    effect_use = TFGraph::NewNode_Node_ptr_6ece(
                        &raw mut (*R).graph,
                        JSOperatorBuilder::ToNumber(&raw mut (*R).javascript),
                        ton,
                        JSTypedLoweringTester::context(R),
                        frame_state,
                        ton,
                        JSTypedLoweringTester::start(R),
                    );
                }
                2 => {
                    effect_use = TFGraph::NewNode_Node_ptr_Node_ptr(
                        &raw mut (*R).graph,
                        CommonOperatorBuilder::EffectPhi(&raw mut (*R).common, 1),
                        ton,
                        JSTypedLoweringTester::start(R),
                    );
                }
                3 => {
                    effect_use = TFGraph::NewNode_Node_ptr_c434(
                        &raw mut (*R).graph,
                        JSOperatorBuilder::Add(&raw mut (*R).javascript, &raw const feedback_source),
                        ton,
                        ton,
                        feedback,
                        JSTypedLoweringTester::context(R),
                        frame_state,
                        ton,
                        JSTypedLoweringTester::start(R),
                    );
                }
                4 => {
                    effect_use = TFGraph::NewNode_Node_ptr_c434(
                        &raw mut (*R).graph,
                        JSOperatorBuilder::Add(&raw mut (*R).javascript, &raw const feedback_source),
                        p0,
                        p0,
                        feedback,
                        JSTypedLoweringTester::context(R),
                        frame_state,
                        ton,
                        JSTypedLoweringTester::start(R),
                    );
                }
                5 => {
                    effect_use = TFGraph::NewNode_Node_ptr_7d0a(
                        &raw mut (*R).graph,
                        CommonOperatorBuilder::Return(&raw mut (*R).common, 1),
                        zero,
                        p0,
                        ton,
                        JSTypedLoweringTester::start(R),
                    );
                }
                6 => {
                    effect_use = TFGraph::NewNode_Node_ptr_7d0a(
                        &raw mut (*R).graph,
                        CommonOperatorBuilder::Return(&raw mut (*R).common, 1),
                        zero,
                        ton,
                        ton,
                        JSTypedLoweringTester::start(R),
                    );
                }
                _ => {}
            }
            JSTypedLoweringTester::CheckEffectInput(R, JSTypedLoweringTester::start(R), ton);
            if !effect_use.is_null() {
                JSTypedLoweringTester::CheckEffectInput(R, ton, effect_use);
            }
            let r = JSTypedLoweringTester::reduce(R, ton);
            let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(p0, r);
            rt::check!(_cmp, V8_Fatal, c"p0 == r");
            let _cmp = CmpNEImpl_Node_ptr_Node_ptr(JSTypedLoweringTester::start(R), r);
            rt::check!(_cmp, V8_Fatal, c"R.start() != r");
            if !effect_use.is_null() {
                JSTypedLoweringTester::CheckEffectInput(R, JSTypedLoweringTester::start(R), effect_use);
                // Check that value uses of ToNumber() do not go to start().
                for j in 0..Operator::ValueInputCount(Node::op(effect_use)) {
                    let _cmp =
                        CmpNEImpl_Node_ptr_Node_ptr(JSTypedLoweringTester::start(R), Node::InputAt(effect_use, j));
                    rt::check!(_cmp, V8_Fatal, c"R.start() != effect_use->InputAt(j)");
                }
            }
        }
        // should have done all cases above.
        rt::check!(effect_use.is_null(), V8_Fatal, c"!effect_use");
    }
}

pub static JSTypedLoweringTesterTest_RemoveToNumberEffects_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTesterTest_RemoveToNumberEffects_Test_test_info_() {
    *JSTypedLoweringTesterTest_RemoveToNumberEffects_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c008);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RemoveToNumberEffects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1144,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1144,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1144,
            ),
            unique_ptr_c008::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTesterTest_RemoveToNumberEffects_Test>>(
                    TestFactoryImpl::<JSTypedLoweringTesterTest_RemoveToNumberEffects_Test>::internal_new_8f114(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTest_RemoveToNumberEffects_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

/// Helper class for testing the reduction of a single binop.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinopEffectsTester {
    pub R: JSTypedLoweringTester,
    pub p0: *mut Node,
    pub p1: *mut Node,
    pub binop: *mut Node,
    pub effect_use: *mut Node,
    pub result: *mut Node,
}

impl rt::Destroy for BinopEffectsTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut BinopEffectsTester) { BinopEffectsTester::dtor(this) }
}

impl BinopEffectsTester {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTypedLoweringTester::dtor(&raw mut (*this).R); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        op: *const Operator,
        t0: Type,
        t1: Type,
    ) {
        JSTypedLoweringTester::ctor(&raw mut (*this).R, isolate, zone, 0);
        (*this).p0 = JSTypedLoweringTester::Parameter(&raw mut (*this).R, t0, 0);
        (*this).p1 = JSTypedLoweringTester::Parameter(&raw mut (*this).R, t1, 1);
        (*this).binop = JSTypedLoweringTester::Binop(&raw mut (*this).R, op, (*this).p0, (*this).p1);
        (*this).effect_use = TFGraph::NewNode_Node_ptr_Node_ptr(
            &raw mut (*this).R.graph,
            CommonOperatorBuilder::EffectPhi(&raw mut (*this).R.common, 1),
            (*this).binop,
            JSTypedLoweringTester::start(&raw mut (*this).R),
        );
        // Effects should be ordered start -> binop -> effect_use
        JSTypedLoweringTester::CheckEffectInput(
            &raw mut (*this).R,
            JSTypedLoweringTester::start(&raw mut (*this).R),
            (*this).binop,
        );
        JSTypedLoweringTester::CheckEffectInput(&raw mut (*this).R, (*this).binop, (*this).effect_use);
        (*this).result = JSTypedLoweringTester::reduce(&raw mut (*this).R, (*this).binop);
    }

    #[inline]
    pub unsafe fn CheckEffectsRemoved(this: *mut Self) {
        JSTypedLoweringTester::CheckEffectInput(
            &raw mut (*this).R,
            JSTypedLoweringTester::start(&raw mut (*this).R),
            (*this).effect_use,
        );
    }

    #[inline]
    pub unsafe fn CheckConvertedInput(this: *mut Self, opcode: IrOpcode_Value, which: i32, effects: bool) -> *mut Node {
        Self::CheckConverted(this, opcode, Node::InputAt((*this).result, which), effects)
    }

    #[inline]
    pub unsafe fn CheckConverted(this: *mut Self, opcode: IrOpcode_Value, node: *mut Node, effects: bool) -> *mut Node {
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(opcode, Node::opcode(node));
        rt::check!(_cmp, V8_Fatal, c"opcode == node->opcode()");
        if effects {
            let _cmp = CmpLTImpl_i32_i32(0, Operator::EffectInputCount(Node::op(node)));
            rt::check!(_cmp, V8_Fatal, c"0 < node->op()->EffectInputCount()");
        } else {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(0, Operator::EffectInputCount(Node::op(node)));
            rt::check!(_cmp, V8_Fatal, c"0 == node->op()->EffectInputCount()");
        }
        node
    }

    #[inline]
    pub unsafe fn CheckNoOp(this: *mut Self, which: i32) -> *mut Node {
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(
            if which == 0 { (*this).p0 } else { (*this).p1 },
            Node::InputAt((*this).result, which),
        );
        rt::check!(_cmp, V8_Fatal, c"which == 0 ? p0 : p1 == result->InputAt(which)");
        Node::InputAt((*this).result, which)
    }
}

/// Helper function for strict and non-strict equality reductions.
pub unsafe fn CheckEqualityReduction(
    R: *mut JSTypedLoweringTester,
    strict: bool,
    l: *mut Node,
    r: *mut Node,
    expected: IrOpcode_Value,
) {
    for j in 0..2i32 {
        let p0: *mut Node = if j == 0 { l } else { r };
        let p1: *mut Node = if j == 1 { l } else { r };
        let op: *const Operator = if strict {
            JSOperatorBuilder::StrictEqual(&raw mut (*R).javascript, compare_operation_hint::kNone)
        } else {
            JSOperatorBuilder::Equal(&raw mut (*R).javascript, compare_operation_hint::kNone)
        };
        let eq = JSTypedLoweringTester::Binop(R, op, p0, p1);
        let reduced = JSTypedLoweringTester::reduce(R, eq);
        JSTypedLoweringTester::CheckBinop(R, expected, reduced);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_EqualityForNumbers_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_EqualityForNumbers_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTest_EqualityForNumbers_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTest_EqualityForNumbers_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTesterTest_EqualityForNumbers_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTesterTest_EqualityForNumbers_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTesterTest_EqualityForNumbers_Test),
    pub Setup:
        unsafe fn(*mut JSTypedLoweringTesterTest_EqualityForNumbers_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTesterTest_EqualityForNumbers_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTest_EqualityForNumbers_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTest_EqualityForNumbers_Test_vtable {
        destroy: JSTypedLoweringTesterTest_EqualityForNumbers_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTest_EqualityForNumbers_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTesterTest_EqualityForNumbers_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTesterTest_EqualityForNumbers_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTesterTest_EqualityForNumbers_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(R, JSTypedLoweringTester);
        JSTypedLoweringTester::ctor(
            R,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            0,
        );
        let _R = rt::guard(R);
        let mut simple_number_types: [Type; 5] =
            [Type::UnsignedSmall(), Type::SignedSmall(), Type::Signed32(), Type::Unsigned32(), Type::Number()];
        let mut i: usize = 0;
        while i < rt::len(&raw const simple_number_types) {
            let p0 = JSTypedLoweringTester::Parameter(R, *(&raw mut simple_number_types as *mut Type).add(i), 0);
            let mut j: usize = 0;
            while j < rt::len(&raw const simple_number_types) {
                let p1 = JSTypedLoweringTester::Parameter(R, *(&raw mut simple_number_types as *mut Type).add(j), 1);
                CheckEqualityReduction(R, true, p0, p1, IrOpcode::kNumberEqual);
                CheckEqualityReduction(R, false, p0, p1, IrOpcode::kNumberEqual);
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static JSTypedLoweringTesterTest_EqualityForNumbers_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTesterTest_EqualityForNumbers_Test_test_info_() {
    *JSTypedLoweringTesterTest_EqualityForNumbers_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5510);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EqualityForNumbers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1285,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1285,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1285,
            ),
            unique_ptr_5510::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTesterTest_EqualityForNumbers_Test>>(
                    TestFactoryImpl::<JSTypedLoweringTesterTest_EqualityForNumbers_Test>::internal_new_118f5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTest_EqualityForNumbers_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_StrictEqualityForRefEqualTypes_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_StrictEqualityForRefEqualTypes_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTest_StrictEqualityForRefEqualTypes_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTest_StrictEqualityForRefEqualTypes_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTesterTest_StrictEqualityForRefEqualTypes_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTesterTest_StrictEqualityForRefEqualTypes_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTesterTest_StrictEqualityForRefEqualTypes_Test),
    pub Setup: unsafe fn(
        *mut JSTypedLoweringTesterTest_StrictEqualityForRefEqualTypes_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTesterTest_StrictEqualityForRefEqualTypes_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTest_StrictEqualityForRefEqualTypes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTest_StrictEqualityForRefEqualTypes_Test_vtable {
        destroy: JSTypedLoweringTesterTest_StrictEqualityForRefEqualTypes_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTest_StrictEqualityForRefEqualTypes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTesterTest_StrictEqualityForRefEqualTypes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTesterTest_StrictEqualityForRefEqualTypes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTesterTest_StrictEqualityForRefEqualTypes_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(R, JSTypedLoweringTester);
        JSTypedLoweringTester::ctor(
            R,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            0,
        );
        let _R = rt::guard(R);
        let mut types: [Type; 5] = [Type::Undefined(), Type::Null(), Type::Boolean(), Type::Object(), Type::Receiver()];
        let p0 = JSTypedLoweringTester::Parameter(R, Type::Any(), 0);
        let mut i: usize = 0;
        while i < rt::len(&raw const types) {
            let p1 = JSTypedLoweringTester::Parameter(R, *(&raw mut types as *mut Type).add(i), 0);
            CheckEqualityReduction(R, true, p0, p1, IrOpcode::kReferenceEqual);
            i = i.wrapping_add(1);
        }
    }
}

pub static JSTypedLoweringTesterTest_StrictEqualityForRefEqualTypes_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTesterTest_StrictEqualityForRefEqualTypes_Test_test_info_() {
    *JSTypedLoweringTesterTest_StrictEqualityForRefEqualTypes_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4bf9);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StrictEqualityForRefEqualTypes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1304,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1304,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1304,
            ),
            unique_ptr_4bf9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<JSTypedLoweringTesterTest_StrictEqualityForRefEqualTypes_Test>,
                >(TestFactoryImpl::<
                    JSTypedLoweringTesterTest_StrictEqualityForRefEqualTypes_Test,
                >::internal_new_711a9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTest_StrictEqualityForRefEqualTypes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_StrictEqualityForUnique_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_StrictEqualityForUnique_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTest_StrictEqualityForUnique_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTest_StrictEqualityForUnique_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTesterTest_StrictEqualityForUnique_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTesterTest_StrictEqualityForUnique_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTesterTest_StrictEqualityForUnique_Test),
    pub Setup: unsafe fn(
        *mut JSTypedLoweringTesterTest_StrictEqualityForUnique_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTesterTest_StrictEqualityForUnique_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTest_StrictEqualityForUnique_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTest_StrictEqualityForUnique_Test_vtable {
        destroy: JSTypedLoweringTesterTest_StrictEqualityForUnique_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTest_StrictEqualityForUnique_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTesterTest_StrictEqualityForUnique_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTesterTest_StrictEqualityForUnique_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTesterTest_StrictEqualityForUnique_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(R, JSTypedLoweringTester);
        JSTypedLoweringTester::ctor(
            R,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            0,
        );
        let _R = rt::guard(R);
        let p0 = JSTypedLoweringTester::Parameter(R, Type::Unique(), 0);
        let p1 = JSTypedLoweringTester::Parameter(R, Type::Unique(), 0);
        CheckEqualityReduction(R, true, p0, p1, IrOpcode::kReferenceEqual);
        CheckEqualityReduction(R, true, p1, p0, IrOpcode::kReferenceEqual);
    }
}

pub static JSTypedLoweringTesterTest_StrictEqualityForUnique_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTesterTest_StrictEqualityForUnique_Test_test_info_() {
    *JSTypedLoweringTesterTest_StrictEqualityForUnique_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_329a);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StrictEqualityForUnique".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1317,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1317,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1317,
            ),
            unique_ptr_329a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTesterTest_StrictEqualityForUnique_Test>>(
                    TestFactoryImpl::<JSTypedLoweringTesterTest_StrictEqualityForUnique_Test>::internal_new_53159(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTest_StrictEqualityForUnique_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_StringEquality_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_StringEquality_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTest_StringEquality_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTest_StringEquality_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTesterTest_StringEquality_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTesterTest_StringEquality_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTesterTest_StringEquality_Test),
    pub Setup: unsafe fn(*mut JSTypedLoweringTesterTest_StringEquality_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTesterTest_StringEquality_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTest_StringEquality_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTest_StringEquality_Test_vtable {
        destroy: JSTypedLoweringTesterTest_StringEquality_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTest_StringEquality_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTesterTest_StringEquality_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTesterTest_StringEquality_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTesterTest_StringEquality_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(R, JSTypedLoweringTester);
        JSTypedLoweringTester::ctor(
            R,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            0,
        );
        let _R = rt::guard(R);
        let p0 = JSTypedLoweringTester::Parameter(R, Type::String_(), 0);
        let p1 = JSTypedLoweringTester::Parameter(R, Type::String_(), 0);
        CheckEqualityReduction(R, true, p0, p1, IrOpcode::kStringEqual);
        CheckEqualityReduction(R, false, p0, p1, IrOpcode::kStringEqual);
    }
}

pub static JSTypedLoweringTesterTest_StringEquality_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTesterTest_StringEquality_Test_test_info_() {
    *JSTypedLoweringTesterTest_StringEquality_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_237b);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StringEquality".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1326,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1326,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1326,
            ),
            unique_ptr_237b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTesterTest_StringEquality_Test>>(
                    TestFactoryImpl::<JSTypedLoweringTesterTest_StringEquality_Test>::internal_new_43503(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTest_StringEquality_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_RemovePureNumberBinopEffects_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_RemovePureNumberBinopEffects_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTest_RemovePureNumberBinopEffects_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTest_RemovePureNumberBinopEffects_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTesterTest_RemovePureNumberBinopEffects_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTesterTest_RemovePureNumberBinopEffects_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTesterTest_RemovePureNumberBinopEffects_Test),
    pub Setup: unsafe fn(
        *mut JSTypedLoweringTesterTest_RemovePureNumberBinopEffects_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTesterTest_RemovePureNumberBinopEffects_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTest_RemovePureNumberBinopEffects_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTest_RemovePureNumberBinopEffects_Test_vtable {
        destroy: JSTypedLoweringTesterTest_RemovePureNumberBinopEffects_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTest_RemovePureNumberBinopEffects_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTesterTest_RemovePureNumberBinopEffects_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTesterTest_RemovePureNumberBinopEffects_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTesterTest_RemovePureNumberBinopEffects_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(R, JSTypedLoweringTester);
        JSTypedLoweringTester::ctor(
            R,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            0,
        );
        let _R = rt::guard(R);
        let binary_source = FeedbackSourceWithOneBinarySlot_JSTypedLoweringTester_ptr(R);
        let mut ops: [*const Operator; 16] = [
            JSOperatorBuilder::Equal(&raw mut (*R).javascript, compare_operation_hint::kNone),
            SimplifiedOperatorBuilder::NumberEqual(&raw mut (*R).simplified),
            JSOperatorBuilder::Add(&raw mut (*R).javascript, &raw const binary_source),
            SimplifiedOperatorBuilder::NumberAdd(&raw mut (*R).simplified),
            JSOperatorBuilder::Subtract(&raw mut (*R).javascript, &raw const binary_source),
            SimplifiedOperatorBuilder::NumberSubtract(&raw mut (*R).simplified),
            JSOperatorBuilder::Multiply(&raw mut (*R).javascript, &raw const binary_source),
            SimplifiedOperatorBuilder::NumberMultiply(&raw mut (*R).simplified),
            JSOperatorBuilder::Divide(&raw mut (*R).javascript, &raw const binary_source),
            SimplifiedOperatorBuilder::NumberDivide(&raw mut (*R).simplified),
            JSOperatorBuilder::Modulus(&raw mut (*R).javascript, &raw const binary_source),
            SimplifiedOperatorBuilder::NumberModulus(&raw mut (*R).simplified),
            JSOperatorBuilder::LessThan(&raw mut (*R).javascript, compare_operation_hint::kNone),
            SimplifiedOperatorBuilder::NumberLessThan(&raw mut (*R).simplified),
            JSOperatorBuilder::LessThanOrEqual(&raw mut (*R).javascript, compare_operation_hint::kNone),
            SimplifiedOperatorBuilder::NumberLessThanOrEqual(&raw mut (*R).simplified),
        ];
        let mut j: usize = 0;
        while j < rt::len(&raw const ops) {
            {
                rt::local!(B, BinopEffectsTester);
                BinopEffectsTester::ctor(
                    B,
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
                    *(&raw mut ops as *mut *const Operator).add(j),
                    Type::Number(),
                    Type::Number(),
                );
                let _B = rt::guard(B);
                let _cmp = base_CmpEQImpl_T_T_424_eb435(
                    Operator::opcode(*(&raw mut ops as *mut *const Operator).add(j.wrapping_add(1))),
                    Operator::opcode(Node::op((*B).result)),
                );
                rt::check!(_cmp, V8_Fatal, c"ops[j + 1]->opcode() == B.result->op()->opcode()");
                JSTypedLoweringTester::CheckBinop(&raw mut (*B).R, Node::opcode((*B).result), (*B).result);
                BinopEffectsTester::CheckNoOp(B, 0);
                BinopEffectsTester::CheckNoOp(B, 1);
                BinopEffectsTester::CheckEffectsRemoved(B);
            }
            j = j.wrapping_add(2);
        }
    }
}

pub static JSTypedLoweringTesterTest_RemovePureNumberBinopEffects_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTesterTest_RemovePureNumberBinopEffects_Test_test_info_() {
    *JSTypedLoweringTesterTest_RemovePureNumberBinopEffects_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a8dc);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RemovePureNumberBinopEffects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1335,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1335,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1335,
            ),
            unique_ptr_a8dc::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<JSTypedLoweringTesterTest_RemovePureNumberBinopEffects_Test>,
                >(TestFactoryImpl::<
                    JSTypedLoweringTesterTest_RemovePureNumberBinopEffects_Test,
                >::internal_new_cb54d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTest_RemovePureNumberBinopEffects_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_Int32BinopEffects_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_Int32BinopEffects_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTest_Int32BinopEffects_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTest_Int32BinopEffects_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTesterTest_Int32BinopEffects_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTesterTest_Int32BinopEffects_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTesterTest_Int32BinopEffects_Test),
    pub Setup:
        unsafe fn(*mut JSTypedLoweringTesterTest_Int32BinopEffects_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTesterTest_Int32BinopEffects_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTest_Int32BinopEffects_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTest_Int32BinopEffects_Test_vtable {
        destroy: JSTypedLoweringTesterTest_Int32BinopEffects_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTest_Int32BinopEffects_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTesterTest_Int32BinopEffects_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTesterTest_Int32BinopEffects_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTesterTest_Int32BinopEffects_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(R, JSBitwiseTypedLoweringTester);
        JSBitwiseTypedLoweringTester::ctor(
            R,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
        );
        let _R = rt::guard(R);
        let mut j: i32 = 0;
        while j < JSBitwiseTypedLoweringTester::kNumberOps {
            {
                let signed_left = *(&raw mut (*R).signedness as *mut bool).offset(j as isize);
                let signed_right = *(&raw mut (*R).signedness as *mut bool).offset(j.wrapping_add(1) as isize);
                rt::local!(B, BinopEffectsTester);
                BinopEffectsTester::ctor(
                    B,
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
                    *(&raw mut (*R).ops as *mut *const Operator).offset(j as isize),
                    I32Type(signed_left),
                    I32Type(signed_right),
                );
                let _B = rt::guard(B);
                let _cmp = base_CmpEQImpl_T_T_424_eb435(
                    Operator::opcode(*(&raw mut (*R).ops as *mut *const Operator).offset(j.wrapping_add(1) as isize)),
                    Operator::opcode(Node::op((*B).result)),
                );
                rt::check!(_cmp, V8_Fatal, c"R.ops[j + 1]->opcode() == B.result->op()->opcode()");
                JSTypedLoweringTester::CheckBinop(&raw mut (*B).R, Node::opcode((*B).result), (*B).result);
                BinopEffectsTester::CheckNoOp(B, 0);
                BinopEffectsTester::CheckNoOp(B, 1);
                BinopEffectsTester::CheckEffectsRemoved(B);
            }
            j = j.wrapping_add(2);
        }
        let mut j: i32 = 0;
        while j < JSBitwiseTypedLoweringTester::kNumberOps {
            {
                let signed_left = *(&raw mut (*R).signedness as *mut bool).offset(j as isize);
                let signed_right = *(&raw mut (*R).signedness as *mut bool).offset(j.wrapping_add(1) as isize);
                rt::local!(B, BinopEffectsTester);
                BinopEffectsTester::ctor(
                    B,
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
                    *(&raw mut (*R).ops as *mut *const Operator).offset(j as isize),
                    Type::Number(),
                    Type::Number(),
                );
                let _B_2 = rt::guard(B);
                let _cmp = base_CmpEQImpl_T_T_424_eb435(
                    Operator::opcode(*(&raw mut (*R).ops as *mut *const Operator).offset(j.wrapping_add(1) as isize)),
                    Operator::opcode(Node::op((*B).result)),
                );
                rt::check!(_cmp, V8_Fatal, c"R.ops[j + 1]->opcode() == B.result->op()->opcode()");
                JSTypedLoweringTester::CheckBinop(&raw mut (*B).R, Node::opcode((*B).result), (*B).result);
                BinopEffectsTester::CheckConvertedInput(B, NumberToI32(signed_left), 0, false);
                BinopEffectsTester::CheckConvertedInput(B, NumberToI32(signed_right), 1, false);
                BinopEffectsTester::CheckEffectsRemoved(B);
            }
            j = j.wrapping_add(2);
        }
        let mut j: i32 = 0;
        while j < JSBitwiseTypedLoweringTester::kNumberOps {
            {
                let signed_left = *(&raw mut (*R).signedness as *mut bool).offset(j as isize);
                rt::local!(B, BinopEffectsTester);
                BinopEffectsTester::ctor(
                    B,
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
                    *(&raw mut (*R).ops as *mut *const Operator).offset(j as isize),
                    Type::Number(),
                    Type::Boolean(),
                );
                let _B_3 = rt::guard(B);
                JSTypedLoweringTester::CheckBinop(&raw mut (*B).R, Node::opcode((*B).result), (*B).result);
                BinopEffectsTester::CheckConvertedInput(B, NumberToI32(signed_left), 0, false);
                BinopEffectsTester::CheckConvertedInput(B, IrOpcode::kPlainPrimitiveToNumber, 1, false);
                BinopEffectsTester::CheckEffectsRemoved(B);
            }
            j = j.wrapping_add(2);
        }
        let mut j: i32 = 0;
        while j < JSBitwiseTypedLoweringTester::kNumberOps {
            {
                let signed_right = *(&raw mut (*R).signedness as *mut bool).offset(j.wrapping_add(1) as isize);
                rt::local!(B, BinopEffectsTester);
                BinopEffectsTester::ctor(
                    B,
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
                    *(&raw mut (*R).ops as *mut *const Operator).offset(j as isize),
                    Type::Boolean(),
                    Type::Number(),
                );
                let _B_4 = rt::guard(B);
                JSTypedLoweringTester::CheckBinop(&raw mut (*B).R, Node::opcode((*B).result), (*B).result);
                BinopEffectsTester::CheckConvertedInput(B, IrOpcode::kPlainPrimitiveToNumber, 0, false);
                BinopEffectsTester::CheckConvertedInput(B, NumberToI32(signed_right), 1, false);
                BinopEffectsTester::CheckEffectsRemoved(B);
            }
            j = j.wrapping_add(2);
        }
        let mut j: i32 = 0;
        while j < JSBitwiseTypedLoweringTester::kNumberOps {
            {
                rt::local!(B, BinopEffectsTester);
                BinopEffectsTester::ctor(
                    B,
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
                    *(&raw mut (*R).ops as *mut *const Operator).offset(j as isize),
                    Type::Boolean(),
                    Type::Boolean(),
                );
                let _B_5 = rt::guard(B);
                JSTypedLoweringTester::CheckBinop(&raw mut (*B).R, Node::opcode((*B).result), (*B).result);
                BinopEffectsTester::CheckConvertedInput(B, IrOpcode::kPlainPrimitiveToNumber, 0, false);
                BinopEffectsTester::CheckConvertedInput(B, IrOpcode::kPlainPrimitiveToNumber, 1, false);
                BinopEffectsTester::CheckEffectsRemoved(B);
            }
            j = j.wrapping_add(2);
        }
    }
}

pub static JSTypedLoweringTesterTest_Int32BinopEffects_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTesterTest_Int32BinopEffects_Test_test_info_() {
    *JSTypedLoweringTesterTest_Int32BinopEffects_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0457);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Int32BinopEffects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1372,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1372,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1372,
            ),
            unique_ptr_0457::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTesterTest_Int32BinopEffects_Test>>(
                    TestFactoryImpl::<JSTypedLoweringTesterTest_Int32BinopEffects_Test>::internal_new_2261d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTest_Int32BinopEffects_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_Int32AddNarrowing_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_Int32AddNarrowing_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTest_Int32AddNarrowing_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTest_Int32AddNarrowing_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTesterTest_Int32AddNarrowing_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTesterTest_Int32AddNarrowing_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTesterTest_Int32AddNarrowing_Test),
    pub Setup:
        unsafe fn(*mut JSTypedLoweringTesterTest_Int32AddNarrowing_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTesterTest_Int32AddNarrowing_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTest_Int32AddNarrowing_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTest_Int32AddNarrowing_Test_vtable {
        destroy: JSTypedLoweringTesterTest_Int32AddNarrowing_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTest_Int32AddNarrowing_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTesterTest_Int32AddNarrowing_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTesterTest_Int32AddNarrowing_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTesterTest_Int32AddNarrowing_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::local!(R, JSBitwiseTypedLoweringTester);
            JSBitwiseTypedLoweringTester::ctor(
                R,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            );
            let _R = rt::guard(R);
            let mut o: i32 = 0;
            while o < JSBitwiseTypedLoweringTester::kNumberOps {
                let mut i: usize = 0;
                while i < rt::len(kInt32Types.p()) {
                    let n0 = JSTypedLoweringTester::Parameter(
                        R as *mut JSTypedLoweringTester,
                        *(kInt32Types.p() as *mut Type).add(i),
                        0,
                    );
                    let mut j: usize = 0;
                    while j < rt::len(kInt32Types.p()) {
                        let n1 = JSTypedLoweringTester::Parameter(
                            R as *mut JSTypedLoweringTester,
                            *(kInt32Types.p() as *mut Type).add(j),
                            0,
                        );
                        let one = TFGraph::NewNode(
                            &raw mut (*R).base.graph,
                            CommonOperatorBuilder::NumberConstant(&raw mut (*R).base.common, 1.0),
                        );
                        for l in 0..2i32 {
                            let add_node = JSTypedLoweringTester::Binop(
                                R as *mut JSTypedLoweringTester,
                                SimplifiedOperatorBuilder::NumberAdd(&raw mut (*R).base.simplified),
                                n0,
                                n1,
                            );
                            let or_node = JSTypedLoweringTester::Binop(
                                R as *mut JSTypedLoweringTester,
                                *(&raw mut (*R).ops as *mut *const Operator).offset(o as isize),
                                if l != 0 { add_node } else { one },
                                if l != 0 { one } else { add_node },
                            );
                            let r = JSTypedLoweringTester::reduce(R as *mut JSTypedLoweringTester, or_node);
                            let _cmp = base_CmpEQImpl_T_T_424_eb435(
                                Operator::opcode(
                                    *(&raw mut (*R).ops as *mut *const Operator).offset(o.wrapping_add(1) as isize),
                                ),
                                Operator::opcode(Node::op(r)),
                            );
                            rt::check!(_cmp, V8_Fatal, c"R.ops[o + 1]->opcode() == r->op()->opcode()");
                            let _cmp = base_CmpEQImpl_T_T_424_88ed3(IrOpcode::kNumberAdd, Node::opcode(add_node));
                            rt::check!(_cmp, V8_Fatal, c"IrOpcode::kNumberAdd == add_node->opcode()");
                        }
                        j = j.wrapping_add(1);
                    }
                    i = i.wrapping_add(1);
                }
                o = o.wrapping_add(2);
            }
        }
        {
            rt::local!(R, JSBitwiseShiftTypedLoweringTester);
            JSBitwiseShiftTypedLoweringTester::ctor(
                R,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            );
            let _R_2 = rt::guard(R);
            let mut o: i32 = 0;
            while o < JSBitwiseShiftTypedLoweringTester::kNumberOps {
                let mut i: usize = 0;
                while i < rt::len(kInt32Types.p()) {
                    let n0 = JSTypedLoweringTester::Parameter(
                        R as *mut JSTypedLoweringTester,
                        *(kInt32Types.p() as *mut Type).add(i),
                        0,
                    );
                    let mut j: usize = 0;
                    while j < rt::len(kInt32Types.p()) {
                        let n1 = JSTypedLoweringTester::Parameter(
                            R as *mut JSTypedLoweringTester,
                            *(kInt32Types.p() as *mut Type).add(j),
                            0,
                        );
                        let one = TFGraph::NewNode(
                            &raw mut (*R).base.graph,
                            CommonOperatorBuilder::NumberConstant(&raw mut (*R).base.common, 1.0),
                        );
                        for l in 0..2i32 {
                            let add_node = JSTypedLoweringTester::Binop(
                                R as *mut JSTypedLoweringTester,
                                SimplifiedOperatorBuilder::NumberAdd(&raw mut (*R).base.simplified),
                                n0,
                                n1,
                            );
                            let or_node = JSTypedLoweringTester::Binop(
                                R as *mut JSTypedLoweringTester,
                                *(&raw mut (*R).ops as *mut *const Operator).offset(o as isize),
                                if l != 0 { add_node } else { one },
                                if l != 0 { one } else { add_node },
                            );
                            let r = JSTypedLoweringTester::reduce(R as *mut JSTypedLoweringTester, or_node);
                            let _cmp = base_CmpEQImpl_T_T_424_eb435(
                                Operator::opcode(
                                    *(&raw mut (*R).ops as *mut *const Operator).offset(o.wrapping_add(1) as isize),
                                ),
                                Operator::opcode(Node::op(r)),
                            );
                            rt::check!(_cmp, V8_Fatal, c"R.ops[o + 1]->opcode() == r->op()->opcode()");
                            let _cmp = base_CmpEQImpl_T_T_424_88ed3(IrOpcode::kNumberAdd, Node::opcode(add_node));
                            rt::check!(_cmp, V8_Fatal, c"IrOpcode::kNumberAdd == add_node->opcode()");
                        }
                        j = j.wrapping_add(1);
                    }
                    i = i.wrapping_add(1);
                }
                o = o.wrapping_add(2);
            }
        }
        {
            rt::local!(R, JSBitwiseTypedLoweringTester);
            JSBitwiseTypedLoweringTester::ctor(
                R,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            );
            let _R_3 = rt::guard(R);
            let mut o: i32 = 0;
            while o < JSBitwiseTypedLoweringTester::kNumberOps {
                let n0 = JSTypedLoweringTester::Parameter(
                    R as *mut JSTypedLoweringTester,
                    I32Type(*(&raw mut (*R).signedness as *mut bool).offset(o as isize)),
                    0,
                );
                let n1 = JSTypedLoweringTester::Parameter(
                    R as *mut JSTypedLoweringTester,
                    I32Type(*(&raw mut (*R).signedness as *mut bool).offset(o.wrapping_add(1) as isize)),
                    0,
                );
                let one = TFGraph::NewNode(
                    &raw mut (*R).base.graph,
                    CommonOperatorBuilder::NumberConstant(&raw mut (*R).base.common, 1.0),
                );
                let add_node = JSTypedLoweringTester::Binop(
                    R as *mut JSTypedLoweringTester,
                    SimplifiedOperatorBuilder::NumberAdd(&raw mut (*R).base.simplified),
                    n0,
                    n1,
                );
                let or_node = JSTypedLoweringTester::Binop(
                    R as *mut JSTypedLoweringTester,
                    *(&raw mut (*R).ops as *mut *const Operator).offset(o as isize),
                    add_node,
                    one,
                );
                let other_use = JSTypedLoweringTester::Binop(
                    R as *mut JSTypedLoweringTester,
                    SimplifiedOperatorBuilder::NumberAdd(&raw mut (*R).base.simplified),
                    add_node,
                    one,
                );
                let r = JSTypedLoweringTester::reduce(R as *mut JSTypedLoweringTester, or_node);
                let _cmp = base_CmpEQImpl_T_T_424_eb435(
                    Operator::opcode(*(&raw mut (*R).ops as *mut *const Operator).offset(o.wrapping_add(1) as isize)),
                    Operator::opcode(Node::op(r)),
                );
                rt::check!(_cmp, V8_Fatal, c"R.ops[o + 1]->opcode() == r->op()->opcode()");
                let _cmp = base_CmpEQImpl_T_T_424_88ed3(IrOpcode::kNumberAdd, Node::opcode(add_node));
                rt::check!(_cmp, V8_Fatal, c"IrOpcode::kNumberAdd == add_node->opcode()");
                // Conversion to int32 should be done.
                CheckToI32(add_node, Node::InputAt(r, 0), *(&raw mut (*R).signedness as *mut bool).offset(o as isize));
                CheckToI32(
                    one,
                    Node::InputAt(r, 1),
                    *(&raw mut (*R).signedness as *mut bool).offset(o.wrapping_add(1) as isize),
                );
                // The other use should also not be touched.
                let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(add_node, Node::InputAt(other_use, 0));
                rt::check!(_cmp, V8_Fatal, c"add_node == other_use->InputAt(0)");
                let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(one, Node::InputAt(other_use, 1));
                rt::check!(_cmp, V8_Fatal, c"one == other_use->InputAt(1)");
                o = o.wrapping_add(2);
            }
        }
    }
}

pub static JSTypedLoweringTesterTest_Int32AddNarrowing_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTesterTest_Int32AddNarrowing_Test_test_info_() {
    *JSTypedLoweringTesterTest_Int32AddNarrowing_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c596);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Int32AddNarrowing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1441,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1441,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1441,
            ),
            unique_ptr_c596::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTesterTest_Int32AddNarrowing_Test>>(
                    TestFactoryImpl::<JSTypedLoweringTesterTest_Int32AddNarrowing_Test>::internal_new_1c574(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTest_Int32AddNarrowing_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_Int32Comparisons_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_Int32Comparisons_Test_vtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTest_Int32Comparisons_Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTest_Int32Comparisons_Test),
    pub SetUp: unsafe fn(*mut JSTypedLoweringTesterTest_Int32Comparisons_Test),
    pub TearDown: unsafe fn(*mut JSTypedLoweringTesterTest_Int32Comparisons_Test),
    pub TestBody: unsafe fn(*mut JSTypedLoweringTesterTest_Int32Comparisons_Test),
    pub Setup:
        unsafe fn(*mut JSTypedLoweringTesterTest_Int32Comparisons_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSTypedLoweringTesterTest_Int32Comparisons_Test_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTest_Int32Comparisons_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTest_Int32Comparisons_Test_vtable {
        destroy: JSTypedLoweringTesterTest_Int32Comparisons_Test::dtor,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTest_Int32Comparisons_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSTypedLoweringTesterTest_Int32Comparisons_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSTypedLoweringTesterTest_Int32Comparisons_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const JSTypedLoweringTesterTest_Int32Comparisons_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(R, JSTypedLoweringTester);
        JSTypedLoweringTester::ctor(
            R,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            0,
        );
        let _R = rt::guard(R);
        let mut ops: [JSTypedLoweringTesterTest_Int32Comparisons_Test_TestBody_Entry; 4] = [
            JSTypedLoweringTesterTest_Int32Comparisons_Test_TestBody_Entry {
                js_op: JSOperatorBuilder::LessThan(&raw mut (*R).javascript, compare_operation_hint::kNone),
                num_op: SimplifiedOperatorBuilder::NumberLessThan(&raw mut (*R).simplified),
                commute: false,
            },
            JSTypedLoweringTesterTest_Int32Comparisons_Test_TestBody_Entry {
                js_op: JSOperatorBuilder::LessThanOrEqual(&raw mut (*R).javascript, compare_operation_hint::kNone),
                num_op: SimplifiedOperatorBuilder::NumberLessThanOrEqual(&raw mut (*R).simplified),
                commute: false,
            },
            JSTypedLoweringTesterTest_Int32Comparisons_Test_TestBody_Entry {
                js_op: JSOperatorBuilder::GreaterThan(&raw mut (*R).javascript, compare_operation_hint::kNone),
                num_op: SimplifiedOperatorBuilder::NumberLessThan(&raw mut (*R).simplified),
                commute: true,
            },
            JSTypedLoweringTesterTest_Int32Comparisons_Test_TestBody_Entry {
                js_op: JSOperatorBuilder::GreaterThanOrEqual(&raw mut (*R).javascript, compare_operation_hint::kNone),
                num_op: SimplifiedOperatorBuilder::NumberLessThanOrEqual(&raw mut (*R).simplified),
                commute: true,
            },
        ];
        let mut o: usize = 0;
        while o < rt::len(&raw const ops) {
            let mut i: usize = 0;
            while i < rt::len(kNumberTypes.p()) {
                let t0 = *(kNumberTypes.p() as *mut Type).add(i);
                let p0 = JSTypedLoweringTester::Parameter(R, t0, 0);
                let mut j: usize = 0;
                while j < rt::len(kNumberTypes.p()) {
                    let t1 = *(kNumberTypes.p() as *mut Type).add(j);
                    let p1 = JSTypedLoweringTester::Parameter(R, t1, 1);
                    let cmp = JSTypedLoweringTester::Binop(
                        R,
                        (*(&raw mut ops as *mut JSTypedLoweringTesterTest_Int32Comparisons_Test_TestBody_Entry).add(o))
                            .js_op,
                        p0,
                        p1,
                    );
                    let r = JSTypedLoweringTester::reduce(R, cmp);
                    JSTypedLoweringTester::CheckBinop_Operator_ptr(
                        R,
                        (*(&raw mut ops as *mut JSTypedLoweringTesterTest_Int32Comparisons_Test_TestBody_Entry).add(o))
                            .num_op,
                        r,
                    );
                    if (*(&raw mut ops as *mut JSTypedLoweringTesterTest_Int32Comparisons_Test_TestBody_Entry).add(o))
                        .commute
                    {
                        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(p1, Node::InputAt(r, 0));
                        rt::check!(_cmp, V8_Fatal, c"p1 == r->InputAt(0)");
                        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(p0, Node::InputAt(r, 1));
                        rt::check!(_cmp, V8_Fatal, c"p0 == r->InputAt(1)");
                    } else {
                        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(p0, Node::InputAt(r, 0));
                        rt::check!(_cmp, V8_Fatal, c"p0 == r->InputAt(0)");
                        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(p1, Node::InputAt(r, 1));
                        rt::check!(_cmp, V8_Fatal, c"p1 == r->InputAt(1)");
                    }
                    j = j.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
            o = o.wrapping_add(1);
        }
    }
}

pub static JSTypedLoweringTesterTest_Int32Comparisons_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSTypedLoweringTesterTest_Int32Comparisons_Test_test_info_() {
    *JSTypedLoweringTesterTest_Int32Comparisons_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8d43);
        string::ctor_0(t_1.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Int32Comparisons".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1512,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1512,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1512,
            ),
            unique_ptr_8d43::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSTypedLoweringTesterTest_Int32Comparisons_Test>>(
                    TestFactoryImpl::<JSTypedLoweringTesterTest_Int32Comparisons_Test>::internal_new_2453c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTest_Int32Comparisons_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTest_Int32Comparisons_Test_TestBody_Entry {
    pub js_op: *const Operator,
    pub num_op: *const Operator,
    pub commute: bool,
}
