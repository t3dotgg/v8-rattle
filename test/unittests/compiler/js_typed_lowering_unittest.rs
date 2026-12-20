// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/js-typed-lowering-unittest.cc

use crate::lib::math::isnan_f64;
use crate::lib::memory::{
    UniquePtrJSTypedLoweringTestJSAddWithStringTest, UniquePtrJSTypedLoweringTestJSHasContextExtensionTest,
    UniquePtrJSTypedLoweringTestJSLoadContextNoCellTest, UniquePtrJSTypedLoweringTestJSLoadNamedStringLengthTest,
    UniquePtrJSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTest,
    UniquePtrJSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32Test,
    UniquePtrJSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTest,
    UniquePtrJSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32Test,
    UniquePtrJSTypedLoweringTestJSShiftRightWithSigned32AndConstantTest,
    UniquePtrJSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32Test,
    UniquePtrJSTypedLoweringTestJSStoreContextNoCellTest, UniquePtrJSTypedLoweringTestJSStrictEqualWithTheHoleTest,
    UniquePtrJSTypedLoweringTestJSStrictEqualWithUniqueTest, UniquePtrJSTypedLoweringTestJSToNameWithAnyTest,
    UniquePtrJSTypedLoweringTestJSToNameWithStringTest, UniquePtrJSTypedLoweringTestJSToNameWithSymbolTest,
    UniquePtrJSTypedLoweringTestJSToNumberWithPlainPrimitiveTest, UniquePtrJSTypedLoweringTestJSToObjectWithAnyTest,
    UniquePtrJSTypedLoweringTestJSToObjectWithReceiverTest, UniquePtrJSTypedLoweringTestJSToStringWithBooleanTest,
    UniquePtrJSTypedLoweringTesterTestAddNumber1Test, UniquePtrJSTypedLoweringTesterTestEqualityForNumbersTest,
    UniquePtrJSTypedLoweringTesterTestInt32AddNarrowingTest, UniquePtrJSTypedLoweringTesterTestInt32BinopEffectsTest,
    UniquePtrJSTypedLoweringTesterTestInt32BitwiseBinopsTest, UniquePtrJSTypedLoweringTesterTestInt32BitwiseShiftsTest,
    UniquePtrJSTypedLoweringTesterTestInt32ComparisonsTest, UniquePtrJSTypedLoweringTesterTestJSToNumber1Test,
    UniquePtrJSTypedLoweringTesterTestJSToNumberOfConstantTest,
    UniquePtrJSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTest,
    UniquePtrJSTypedLoweringTesterTestJSToNumberReplacementTest, UniquePtrJSTypedLoweringTesterTestJSToString1Test,
    UniquePtrJSTypedLoweringTesterTestJSToStringReplacementTest,
    UniquePtrJSTypedLoweringTesterTestMixedComparison1Test, UniquePtrJSTypedLoweringTesterTestNumberBinopsTest,
    UniquePtrJSTypedLoweringTesterTestNumberComparisonTest,
    UniquePtrJSTypedLoweringTesterTestRemovePureNumberBinopEffectsTest,
    UniquePtrJSTypedLoweringTesterTestRemoveToNumberEffectsTest,
    UniquePtrJSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTest,
    UniquePtrJSTypedLoweringTesterTestStrictEqualityForUniqueTest, UniquePtrJSTypedLoweringTesterTestStringBinopsTest,
    UniquePtrJSTypedLoweringTesterTestStringComparisonTest, UniquePtrJSTypedLoweringTesterTestStringEqualityTest,
    allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorNodePtrAllocator_2;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{
    check, check_eq, check_lt, check_ne_2, cmp_eq_impl, cmp_eq_impl_5, cmp_eq_impl_ptr_2, v8_fatal,
};
use crate::src::base::macros::arraysize;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder, SparseInputMask, heap_constant_of};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::{FrameStateType, OutputFrameStateCombine};
use crate::src::compiler::graph_reducer::{AdvancedReducerEditor, GraphReducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_operator::{JSOperator, JSOperatorBuilder};
use crate::src::compiler::js_typed_lowering::JSTypedLowering;
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::ObserveNodeManager;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{OpEqualToF64, OpHashF64, Operator, op_parameter};
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::simplified_operator::{FieldAccess, SimplifiedOperatorBuilder};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_typer::{Typer, TyperFlag};
use crate::src::compiler::turbofan_types::Type;
use crate::src::copies::base::logging::cmp_eq_impl_ir_opcode_value;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::{fast_d2_i, fast_d2_ui};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::ContextField;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::TheHole;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::type_hints::CompareOperationHint;
use crate::src::utils::utils::{BytecodeOffset, FeedbackSlot};
use crate::src::zone::zone::Zone;
use crate::test_::common::copies::src::base::logging::cmp_eq_impl_f64;
use crate::test_::unittests::compiler::graph_unittest::{GraphTest, TypedGraphTest};
use crate::test_::unittests::compiler::js_heap_broker_base::JSHeapBrokerTestBase;
use crate::test_::unittests::compiler::node_test_utils::{
    is_heap_constant, is_load_field, is_number_constant, is_number_shift_left, is_number_shift_right,
    is_number_shift_right_logical, is_phi, is_plain_primitive_to_number, is_reference_equal, is_select, is_store_field,
    is_string_concat, is_string_length,
};
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_heap_object_heap_object;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_js_typed_lowering_test, get_type_id_test_with_native_context_and_zone,
};
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixinTestWithContext, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable, WithZoneMixin,
};
use crate::testing::gmock_support::{BitEqMatcherP, bit_eq};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    AnythingMatcher, MatcherBaseImplF64, MatcherCastImplNodePtrMatcherNode, PredicateFormatterFromMatcher, __STATIC,
    make_predicate_formatter_from_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

pub static INDICES: rt::Const<[usize; 5]> = rt::Const::new([0, 1, 42, 100, 1024]);

pub static JS_TYPES: rt::Late<[Type; 6]> = rt::Late::zeroed();

pub unsafe fn start_js_types() {
    *JS_TYPES.start() =
        [Type::undefined(), Type::null(), Type::boolean(), Type::number(), Type::string(), Type::object()];
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest {
    pub base: TypedGraphTest,
    pub javascript: JSOperatorBuilder,
    pub deps: CompilationDependencies,
}

impl JSTypedLoweringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypedGraphTest::construct(this as *mut TypedGraphTest, 3);
        *(this as *mut *const rt::Table) = &raw const JS_TYPED_LOWERING_TEST_VTABLE.0.0.slots as *const rt::Table;
        JSOperatorBuilder::construct(
            &raw mut (*this).javascript,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        CompilationDependencies::construct(
            &raw mut (*this).deps,
            GraphTest::broker(this as *mut GraphTest),
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const JS_TYPED_LOWERING_TEST_VTABLE.0.0.slots as *const rt::Table;
        CompilationDependencies::destroy(&raw mut (*this).deps);
        TypedGraphTest::destroy(this as *mut TypedGraphTest);
    }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(
            machine = MachineOperatorBuilder::construct(
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                ),
                MachineType::PointerRepresentation(),
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        rt::local!(
            simplified =
                SimplifiedOperatorBuilder::construct(WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                ))
        );
        rt::object!(
            jsgraph = JSGraph::construct(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                ),
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::common(this as *mut GraphTest),
                Self::javascript(this),
                simplified,
                machine
            )
        );
        rt::object!(
            graph_reducer = GraphReducer::construct(
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                ),
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::tick_counter(this as *mut GraphTest),
                GraphTest::broker(this as *mut GraphTest),
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<ObserveNodeManager>()
            )
        );
        rt::local!(
            reducer = JSTypedLowering::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                jsgraph,
                GraphTest::broker(this as *mut GraphTest),
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                )
            )
        );
        JSTypedLowering::reduce(reducer, node)
    }

    #[inline]
    pub unsafe fn javascript(this: *mut Self) -> *mut JSOperatorBuilder { &raw mut (*this).javascript }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_VTABLE: rt::Const<(rt::VTable<JSTypedLoweringTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSTypedLoweringTestVtable {
            destroy: JSTypedLoweringTest::destroy,
            delete: |p0| unsafe {
                JSTypedLoweringTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

// -----------------------------------------------------------------------------
// JSToName

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSToNameWithStringTest {
    pub base: JSTypedLoweringTest,
}

impl JSTypedLoweringTestJSToNameWithStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        let input = GraphTest::parameter_type(this as *mut GraphTest, Type::string(), 0);
        let context = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 1);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSTypedLoweringTest::reduce(
            this as *mut JSTypedLoweringTest,
            TFGraph::new_node_node_node_node_15(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::to_name(JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest)),
                input,
                context,
                GraphTest::empty_frame_state(this as *mut GraphTest),
                effect,
                control,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        84,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"input".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const input,
                &r.replacement(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                        85,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTestJSToNameWithStringTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSToNameWithString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_js_typed_lowering_test(),
            SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                77,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                77,
            ),
            UniquePtrJSTypedLoweringTestJSToNameWithStringTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTestJSToNameWithStringTest>>(TestFactoryImplVtable::<JSTypedLoweringTestJSToNameWithStringTest>::new_js_typed_lowering_test_js_to_name_with_string_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTestJSToNameWithStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSTypedLoweringTest::construct(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TEST_JS_TO_NAME_WITH_STRING_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // JSToName
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTypedLoweringTest::destroy(this as *mut JSTypedLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSToNameWithStringTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSToNameWithStringTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSToNameWithStringTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSToNameWithStringTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSToNameWithStringTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSToNameWithStringTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTestJSToNameWithStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_TO_NAME_WITH_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSToNameWithStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTestJSToNameWithStringTestVtable {
        destroy: JSTypedLoweringTestJSToNameWithStringTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTestJSToNameWithStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTestJSToNameWithStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSToNameWithSymbolTest {
    pub base: JSTypedLoweringTest,
}

impl JSTypedLoweringTestJSToNameWithSymbolTest {
    pub unsafe fn test_body(this: *mut Self) {
        let input = GraphTest::parameter_type(this as *mut GraphTest, Type::symbol(), 0);
        let context = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 1);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSTypedLoweringTest::reduce(
            this as *mut JSTypedLoweringTest,
            TFGraph::new_node_node_node_node_15(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::to_name(JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest)),
                input,
                context,
                GraphTest::empty_frame_state(this as *mut GraphTest),
                effect,
                control,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        95,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"input".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const input,
                &r.replacement(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                        96,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_TO_NAME_WITH_SYMBOL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_to_name_with_symbol_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_TO_NAME_WITH_SYMBOL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTestJSToNameWithSymbolTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSToNameWithSymbol".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_js_typed_lowering_test(),
            SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                88,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                88,
            ),
            UniquePtrJSTypedLoweringTestJSToNameWithSymbolTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTestJSToNameWithSymbolTest>>(TestFactoryImplVtable::<JSTypedLoweringTestJSToNameWithSymbolTest>::new_js_typed_lowering_test_js_to_name_with_symbol_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTestJSToNameWithSymbolTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSTypedLoweringTest::construct(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TEST_JS_TO_NAME_WITH_SYMBOL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTypedLoweringTest::destroy(this as *mut JSTypedLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSToNameWithSymbolTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSToNameWithSymbolTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSToNameWithSymbolTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSToNameWithSymbolTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSToNameWithSymbolTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSToNameWithSymbolTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTestJSToNameWithSymbolTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_TO_NAME_WITH_SYMBOL_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSToNameWithSymbolTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTestJSToNameWithSymbolTestVtable {
        destroy: JSTypedLoweringTestJSToNameWithSymbolTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTestJSToNameWithSymbolTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTestJSToNameWithSymbolTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSToNameWithAnyTest {
    pub base: JSTypedLoweringTest,
}

impl JSTypedLoweringTestJSToNameWithAnyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let input = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let context = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 1);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSTypedLoweringTest::reduce(
            this as *mut JSTypedLoweringTest,
            TFGraph::new_node_node_node_node_15(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::to_name(JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest)),
                input,
                context,
                GraphTest::empty_frame_state(this as *mut GraphTest),
                effect,
                control,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        106,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_TO_NAME_WITH_ANY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_to_name_with_any_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_TO_NAME_WITH_ANY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTestJSToNameWithAnyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSToNameWithAny".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_js_typed_lowering_test(),
            SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                99,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                99,
            ),
            UniquePtrJSTypedLoweringTestJSToNameWithAnyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTestJSToNameWithAnyTest>>(TestFactoryImplVtable::<JSTypedLoweringTestJSToNameWithAnyTest>::new_js_typed_lowering_test_js_to_name_with_any_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTestJSToNameWithAnyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSTypedLoweringTest::construct(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TEST_JS_TO_NAME_WITH_ANY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTypedLoweringTest::destroy(this as *mut JSTypedLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSToNameWithAnyTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSToNameWithAnyTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSToNameWithAnyTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSToNameWithAnyTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSToNameWithAnyTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSToNameWithAnyTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTestJSToNameWithAnyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_TO_NAME_WITH_ANY_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSToNameWithAnyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTestJSToNameWithAnyTestVtable {
        destroy: JSTypedLoweringTestJSToNameWithAnyTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTestJSToNameWithAnyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTestJSToNameWithAnyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// JSToNumber

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSToNumberWithPlainPrimitiveTest {
    pub base: JSTypedLoweringTest,
}

impl JSTypedLoweringTestJSToNumberWithPlainPrimitiveTest {
    pub unsafe fn test_body(this: *mut Self) {
        let input = GraphTest::parameter_type(this as *mut GraphTest, Type::plain_primitive(), 0);
        let context = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 1);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSTypedLoweringTest::reduce(
            this as *mut JSTypedLoweringTest,
            TFGraph::new_node_node_node_node_15(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::to_number(JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest)),
                input,
                context,
                GraphTest::empty_frame_state(this as *mut GraphTest),
                effect,
                control,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        120,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                    is_plain_primitive_to_number(t_2.p(), {
                        <Matcher<*mut Node>>::construct_from_value(t.p(), input);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                        121,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_TO_NUMBER_WITH_PLAIN_PRIMITIVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_to_number_with_plain_primitive_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_TO_NUMBER_WITH_PLAIN_PRIMITIVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTestJSToNumberWithPlainPrimitiveTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSToNumberWithPlainPrimitive".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_js_typed_lowering_test(),
            SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                112,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                112,
            ),
            UniquePtrJSTypedLoweringTestJSToNumberWithPlainPrimitiveTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTestJSToNumberWithPlainPrimitiveTest>>(TestFactoryImplVtable::<JSTypedLoweringTestJSToNumberWithPlainPrimitiveTest>::new_js_typed_lowering_test_js_to_number_with_plain_primitive_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTestJSToNumberWithPlainPrimitiveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSTypedLoweringTest::construct(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TEST_JS_TO_NUMBER_WITH_PLAIN_PRIMITIVE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // JSToNumber
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTypedLoweringTest::destroy(this as *mut JSTypedLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSToNumberWithPlainPrimitiveTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSToNumberWithPlainPrimitiveTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSToNumberWithPlainPrimitiveTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSToNumberWithPlainPrimitiveTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSToNumberWithPlainPrimitiveTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSToNumberWithPlainPrimitiveTest),
    pub setup:
        unsafe fn(*mut JSTypedLoweringTestJSToNumberWithPlainPrimitiveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_TO_NUMBER_WITH_PLAIN_PRIMITIVE_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSToNumberWithPlainPrimitiveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTestJSToNumberWithPlainPrimitiveTestVtable {
        destroy: JSTypedLoweringTestJSToNumberWithPlainPrimitiveTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTestJSToNumberWithPlainPrimitiveTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTestJSToNumberWithPlainPrimitiveTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// JSToObject

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSToObjectWithAnyTest {
    pub base: JSTypedLoweringTest,
}

impl JSTypedLoweringTestJSToObjectWithAnyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let input = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let context = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 1);
        let frame_state = GraphTest::empty_frame_state(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSTypedLoweringTest::reduce(
            this as *mut JSTypedLoweringTest,
            TFGraph::new_node_node_node_node_15(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::to_object(JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest)),
                input,
                context,
                frame_state,
                effect,
                control,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        137,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<MachineRepresentation>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_5.p(), {
                    is_phi(
                        t_6.p(),
                        {
                            <Matcher<MachineRepresentation>>::construct_from_value(
                                t.p(),
                                MachineRepresentation::Tagged,
                            );
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_m::<*const AnythingMatcher, *const AnythingMatcher, ()>(
                                t_2.p(),
                                __STATIC.p(),
                            );
                            t_2.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_m::<*const AnythingMatcher, *const AnythingMatcher, ()>(
                                t_3.p(),
                                __STATIC.p(),
                            );
                            t_3.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_m::<*const AnythingMatcher, *const AnythingMatcher, ()>(
                                t_4.p(),
                                __STATIC.p(),
                            );
                            t_4.live()
                        },
                    );
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_TO_OBJECT_WITH_ANY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_to_object_with_any_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_TO_OBJECT_WITH_ANY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTestJSToObjectWithAnyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSToObjectWithAny".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_js_typed_lowering_test(),
            SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                129,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                129,
            ),
            UniquePtrJSTypedLoweringTestJSToObjectWithAnyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTestJSToObjectWithAnyTest>>(TestFactoryImplVtable::<JSTypedLoweringTestJSToObjectWithAnyTest>::new_js_typed_lowering_test_js_to_object_with_any_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTestJSToObjectWithAnyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSTypedLoweringTest::construct(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TEST_JS_TO_OBJECT_WITH_ANY_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // JSToObject
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTypedLoweringTest::destroy(this as *mut JSTypedLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSToObjectWithAnyTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSToObjectWithAnyTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSToObjectWithAnyTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSToObjectWithAnyTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSToObjectWithAnyTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSToObjectWithAnyTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTestJSToObjectWithAnyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_TO_OBJECT_WITH_ANY_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSToObjectWithAnyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTestJSToObjectWithAnyTestVtable {
        destroy: JSTypedLoweringTestJSToObjectWithAnyTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTestJSToObjectWithAnyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTestJSToObjectWithAnyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSToObjectWithReceiverTest {
    pub base: JSTypedLoweringTest,
}

impl JSTypedLoweringTestJSToObjectWithReceiverTest {
    pub unsafe fn test_body(this: *mut Self) {
        let input = GraphTest::parameter_type(this as *mut GraphTest, Type::receiver(), 0);
        let context = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 1);
        let frame_state = GraphTest::empty_frame_state(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSTypedLoweringTest::reduce(
            this as *mut JSTypedLoweringTest,
            TFGraph::new_node_node_node_node_15(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::to_object(JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest)),
                input,
                context,
                frame_state,
                effect,
                control,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        150,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"input".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const input,
                &r.replacement(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                        151,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_TO_OBJECT_WITH_RECEIVER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_to_object_with_receiver_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_TO_OBJECT_WITH_RECEIVER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTestJSToObjectWithReceiverTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSToObjectWithReceiver".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_js_typed_lowering_test(),
            SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                142,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                142,
            ),
            UniquePtrJSTypedLoweringTestJSToObjectWithReceiverTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTestJSToObjectWithReceiverTest>>(TestFactoryImplVtable::<JSTypedLoweringTestJSToObjectWithReceiverTest>::new_js_typed_lowering_test_js_to_object_with_receiver_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTestJSToObjectWithReceiverTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSTypedLoweringTest::construct(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TEST_JS_TO_OBJECT_WITH_RECEIVER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTypedLoweringTest::destroy(this as *mut JSTypedLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSToObjectWithReceiverTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSToObjectWithReceiverTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSToObjectWithReceiverTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSToObjectWithReceiverTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSToObjectWithReceiverTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSToObjectWithReceiverTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTestJSToObjectWithReceiverTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_TO_OBJECT_WITH_RECEIVER_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSToObjectWithReceiverTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTestJSToObjectWithReceiverTestVtable {
        destroy: JSTypedLoweringTestJSToObjectWithReceiverTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTestJSToObjectWithReceiverTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTestJSToObjectWithReceiverTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// JSToString

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSToStringWithBooleanTest {
    pub base: JSTypedLoweringTest,
}

impl JSTypedLoweringTestJSToStringWithBooleanTest {
    pub unsafe fn test_body(this: *mut Self) {
        let input = GraphTest::parameter_type(this as *mut GraphTest, Type::boolean(), 0);
        let context = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 1);
        let frame_state = GraphTest::empty_frame_state(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSTypedLoweringTest::reduce(
            this as *mut JSTypedLoweringTest,
            TFGraph::new_node_node_node_node_15(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::to_string(JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest)),
                input,
                context,
                frame_state,
                effect,
                control,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        167,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<MachineRepresentation>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_5.p(), {
                    is_select(
                        t_6.p(),
                        {
                            <Matcher<MachineRepresentation>>::construct_from_value(
                                t.p(),
                                MachineRepresentation::Tagged,
                            );
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), input);
                            t_2.live()
                        },
                        {
                            is_heap_constant(
                                t_3.p(),
                                Handle::<HeapObject>::from_handle::<InternalizedString>(
                                    FactoryBase::<Factory>::true_string::<Isolate>(
                                        WithInternalIsolateMixinTestWithContext::factory(
                                            this as *const WithInternalIsolateMixinTestWithContext,
                                        ) as *mut FactoryBase<Factory>,
                                    ),
                                ),
                            );
                            t_3.live()
                        },
                        {
                            is_heap_constant(
                                t_4.p(),
                                Handle::<HeapObject>::from_handle::<InternalizedString>(
                                    FactoryBase::<Factory>::false_string::<Isolate>(
                                        WithInternalIsolateMixinTestWithContext::factory(
                                            this as *const WithInternalIsolateMixinTestWithContext,
                                        ) as *mut FactoryBase<Factory>,
                                    ),
                                ),
                            );
                            t_4.live()
                        },
                    );
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                        171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_TO_STRING_WITH_BOOLEAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_to_string_with_boolean_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_TO_STRING_WITH_BOOLEAN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTestJSToStringWithBooleanTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSToStringWithBoolean".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_js_typed_lowering_test(),
            SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                159,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                159,
            ),
            UniquePtrJSTypedLoweringTestJSToStringWithBooleanTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTestJSToStringWithBooleanTest>>(TestFactoryImplVtable::<JSTypedLoweringTestJSToStringWithBooleanTest>::new_js_typed_lowering_test_js_to_string_with_boolean_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTestJSToStringWithBooleanTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSTypedLoweringTest::construct(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TEST_JS_TO_STRING_WITH_BOOLEAN_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // JSToString
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTypedLoweringTest::destroy(this as *mut JSTypedLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSToStringWithBooleanTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSToStringWithBooleanTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSToStringWithBooleanTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSToStringWithBooleanTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSToStringWithBooleanTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSToStringWithBooleanTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTestJSToStringWithBooleanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_TO_STRING_WITH_BOOLEAN_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSToStringWithBooleanTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTestJSToStringWithBooleanTestVtable {
        destroy: JSTypedLoweringTestJSToStringWithBooleanTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTestJSToStringWithBooleanTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTestJSToStringWithBooleanTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// JSStrictEqual

pub unsafe fn feedback_source_with_one_binary_slot(r: *mut JSTypedLoweringTest) -> FeedbackSource {
    rt::local!(
        v = FeedbackSource::construct(
            FeedbackVector::new_with_one_binary_slot_for_testing(
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    r as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                ),
                WithInternalIsolateMixinTestWithContext::isolate(r as *const WithInternalIsolateMixinTestWithContext)
            ),
            FeedbackSlot::with_id(0)
        )
    );
    *v
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSStrictEqualWithTheHoleTest {
    pub base: JSTypedLoweringTest,
}

impl JSTypedLoweringTestJSStrictEqualWithTheHoleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let the_hole = GraphTest::heap_constant_hole(
            this as *mut GraphTest,
            &Handle::<HeapObject>::from_handle::<TheHole>(FactoryBase::<Factory>::the_hole_value(
                WithInternalIsolateMixinTestWithContext::factory(this as *const WithInternalIsolateMixinTestWithContext)
                    as *mut FactoryBase<Factory>,
            )),
        );
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        for type_ in rt::values_in(JS_TYPES.p()) {
            let mut type_done = false;
            while !type_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            193,
                            Message::shl_3::<Type>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<5>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"type\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                type_,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !type_done {
                        let lhs = GraphTest::parameter_type(this as *mut GraphTest, type_, 0);
                        let r = JSTypedLoweringTest::reduce(
                            this as *mut JSTypedLoweringTest,
                            TFGraph::new_node_node_node_node_15(
                                GraphTest::graph(this as *mut GraphTest),
                                JSOperatorBuilder::strict_equal(
                                    JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest),
                                    CompareOperationHint::None,
                                ),
                                lhs,
                                the_hole,
                                context,
                                effect,
                                control,
                            ),
                        );
                        {
                            rt::scoped!(
                                AssertionResultExpectation,
                                gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::from_bool(r.changed()),
                                    expected_result: false
                                }
                            );
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t, Message);
                                    rt::temp!(t_2, basic_string<i8>);
                                    rt::temp!(t_3, AssertHelper);
                                    Message::construct(t.p());
                                    let a = t.live() as *const Message;
                                    AssertHelper::construct_string_view(
                                        t_3.p(),
                                        TestPartResultType::FatalFailure,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc"
                                                .as_ptr(),
                                            __size: 59,
                                            _of: std::marker::PhantomData,
                                        },
                                        198,
                                        <basic_string<i8>>::to_string_view({
                                            get_bool_assertion_failure_message(
                                                t_2.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"r.Changed()".as_ptr(),
                                                c"true".as_ptr(),
                                                c"false".as_ptr(),
                                            );
                                            t_2.live()
                                        }),
                                    );
                                    AssertHelper::assign(t_3.live(), a);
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

pub static JS_TYPED_LOWERING_TEST_JS_STRICT_EQUAL_WITH_THE_HOLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_strict_equal_with_the_hole_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_STRICT_EQUAL_WITH_THE_HOLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTestJSStrictEqualWithTheHoleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSStrictEqualWithTheHole".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_js_typed_lowering_test(),
            SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                188,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                188,
            ),
            UniquePtrJSTypedLoweringTestJSStrictEqualWithTheHoleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTestJSStrictEqualWithTheHoleTest>>(TestFactoryImplVtable::<JSTypedLoweringTestJSStrictEqualWithTheHoleTest>::new_js_typed_lowering_test_js_strict_equal_with_the_hole_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTestJSStrictEqualWithTheHoleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSTypedLoweringTest::construct(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TEST_JS_STRICT_EQUAL_WITH_THE_HOLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTypedLoweringTest::destroy(this as *mut JSTypedLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSStrictEqualWithTheHoleTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSStrictEqualWithTheHoleTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSStrictEqualWithTheHoleTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSStrictEqualWithTheHoleTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSStrictEqualWithTheHoleTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSStrictEqualWithTheHoleTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTestJSStrictEqualWithTheHoleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_STRICT_EQUAL_WITH_THE_HOLE_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSStrictEqualWithTheHoleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTestJSStrictEqualWithTheHoleTestVtable {
        destroy: JSTypedLoweringTestJSStrictEqualWithTheHoleTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTestJSStrictEqualWithTheHoleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTestJSStrictEqualWithTheHoleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSStrictEqualWithUniqueTest {
    pub base: JSTypedLoweringTest,
}

impl JSTypedLoweringTestJSStrictEqualWithUniqueTest {
    pub unsafe fn test_body(this: *mut Self) {
        let lhs = GraphTest::parameter_type(this as *mut GraphTest, Type::unique(), 0);
        let rhs = GraphTest::parameter_type(this as *mut GraphTest, Type::unique(), 1);
        let context = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 2);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSTypedLoweringTest::reduce(
            this as *mut JSTypedLoweringTest,
            TFGraph::new_node_node_node_node_15(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::strict_equal(
                    JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest),
                    CompareOperationHint::None,
                ),
                lhs,
                rhs,
                context,
                effect,
                control,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        212,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                    is_reference_equal(
                        t_3.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), lhs);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), rhs);
                            t_2.live()
                        },
                    );
                    t_3.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_4.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                        213,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_STRICT_EQUAL_WITH_UNIQUE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_strict_equal_with_unique_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_STRICT_EQUAL_WITH_UNIQUE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTestJSStrictEqualWithUniqueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSStrictEqualWithUnique".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_js_typed_lowering_test(),
            SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                203,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                203,
            ),
            UniquePtrJSTypedLoweringTestJSStrictEqualWithUniqueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTestJSStrictEqualWithUniqueTest>>(TestFactoryImplVtable::<JSTypedLoweringTestJSStrictEqualWithUniqueTest>::new_js_typed_lowering_test_js_strict_equal_with_unique_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTestJSStrictEqualWithUniqueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSTypedLoweringTest::construct(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TEST_JS_STRICT_EQUAL_WITH_UNIQUE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTypedLoweringTest::destroy(this as *mut JSTypedLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSStrictEqualWithUniqueTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSStrictEqualWithUniqueTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSStrictEqualWithUniqueTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSStrictEqualWithUniqueTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSStrictEqualWithUniqueTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSStrictEqualWithUniqueTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTestJSStrictEqualWithUniqueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_STRICT_EQUAL_WITH_UNIQUE_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSStrictEqualWithUniqueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTestJSStrictEqualWithUniqueTestVtable {
        destroy: JSTypedLoweringTestJSStrictEqualWithUniqueTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTestJSStrictEqualWithUniqueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTestJSStrictEqualWithUniqueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// JSShiftLeft

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTest {
    pub base: JSTypedLoweringTest,
}

impl JSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        let lhs = GraphTest::parameter_type(this as *mut GraphTest, Type::signed32(), 0);
        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let mut rhs_i: f64 = 0.0;
        while rhs_i <= 31.0 {
            let mut rhs_done = false;
            while !rhs_done {
                let rhs = rhs_i;
                while !rhs_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                                226,
                                Message::shl::<f64>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<4>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"rhs\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    rhs,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !rhs_done {
                            let r = JSTypedLoweringTest::reduce(
                                this as *mut JSTypedLoweringTest,
                                TFGraph::new_node_node_node_node_13(
                                    GraphTest::graph(this as *mut GraphTest),
                                    JSOperatorBuilder::shift_left(
                                        JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest),
                                        &feedback_source_with_one_binary_slot(this as *mut JSTypedLoweringTest),
                                    ),
                                    lhs,
                                    GraphTest::number_constant(this as *mut GraphTest, rhs),
                                    feedback,
                                    context,
                                    GraphTest::empty_frame_state(this as *mut GraphTest),
                                    effect,
                                    control,
                                ),
                            );
                            {
                                rt::scoped!(
                                    AssertionResultExpectation,
                                    gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::from_bool(r.changed()),
                                        expected_result: true
                                    }
                                );
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t, Message);
                                        rt::temp!(t_2, basic_string<i8>);
                                        rt::temp!(t_3, AssertHelper);
                                        Message::construct(t.p());
                                        let a = t.live() as *const Message;
                                        AssertHelper::construct_string_view(
                                            t_3.p(),
                                            TestPartResultType::FatalFailure,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc"
                                                    .as_ptr(),
                                                __size: 59,
                                                _of: std::marker::PhantomData,
                                            },
                                            231,
                                            <basic_string<i8>>::to_string_view({
                                                get_bool_assertion_failure_message(
                                                    t_2.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"r.Changed()".as_ptr(),
                                                    c"false".as_ptr(),
                                                    c"true".as_ptr(),
                                                );
                                                t_2.live()
                                            }),
                                        );
                                        AssertHelper::assign(t_3.live(), a);
                                    }
                                    return;
                                }
                            }
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                {
                                    rt::temp!(t, Matcher<*mut Node>);
                                    let mut t_2 = rt::room!(BitEqMatcherP<f64>);
                                    rt::temp!(t_3, Matcher<f64>);
                                    rt::temp!(t_4, Matcher<*mut Node>);
                                    rt::temp!(t_5, Matcher<*mut Node>);
                                    rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                    make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_6.p(), {
                                        is_number_shift_left(
                                            t_5.p(),
                                            {
                                                <Matcher<*mut Node>>::construct_from_value(t.p(), lhs);
                                                t.live()
                                            },
                                            {
                                                is_number_constant(t_4.p(), {
                                                    MatcherBaseImplF64::to_f64_matcher_2(t_3.p(), {
                                                        t_2 = bit_eq::<f64>(rhs);
                                                        &raw const t_2.base
                                                    });
                                                    t_3.live()
                                                });
                                                t_4.live()
                                            },
                                        );
                                        t_5.live()
                                    });
                                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                        *mut Node,
                                        *mut Node,
                                        0,
                                        MatcherCastImplNodePtrMatcherNode,
                                    >(
                                        &raw mut gtest_ar, t_6.live(), c"r.replacement()".as_ptr(), &r.replacement()
                                    );
                                }
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t, Message);
                                        rt::temp!(t_2, AssertHelper);
                                        Message::construct(t.p());
                                        let a = t.live() as *const Message;
                                        AssertHelper::construct(
                                            t_2.p(),
                                            TestPartResultType::NonFatalFailure,
                                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                                            233,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            rhs_done = true;
                        }
                    }
                }
            }
            rhs_i += 1.0;
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_SHIFT_LEFT_WITH_SIGNED32_AND_CONSTANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_shift_left_with_signed32_and_constant_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_SHIFT_LEFT_WITH_SIGNED32_AND_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSShiftLeftWithSigned32AndConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_js_typed_lowering_test(),
            SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                220,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                220,
            ),
            UniquePtrJSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<JSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTest>,
                >(TestFactoryImplVtable::<
                    JSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTest,
                >::new_js_typed_lowering_test_js_shift_left_with_signed32_and_constant_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSTypedLoweringTest::construct(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TEST_JS_SHIFT_LEFT_WITH_SIGNED32_AND_CONSTANT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // JSShiftLeft
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTypedLoweringTest::destroy(this as *mut JSTypedLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTest),
    pub setup:
        unsafe fn(*mut JSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_SHIFT_LEFT_WITH_SIGNED32_AND_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTestVtable {
        destroy: JSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32Test {
    pub base: JSTypedLoweringTest,
}

impl JSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let lhs = GraphTest::parameter_type(this as *mut GraphTest, Type::signed32(), 0);
        let rhs = GraphTest::parameter_type(this as *mut GraphTest, Type::unsigned32(), 0);
        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSTypedLoweringTest::reduce(
            this as *mut JSTypedLoweringTest,
            TFGraph::new_node_node_node_node_13(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::shift_left(
                    JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest),
                    &feedback_source_with_one_binary_slot(this as *mut JSTypedLoweringTest),
                ),
                lhs,
                rhs,
                feedback,
                context,
                GraphTest::empty_frame_state(this as *mut GraphTest),
                effect,
                control,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        247,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                    is_number_shift_left(
                        t_3.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), lhs);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), rhs);
                            t_2.live()
                        },
                    );
                    t_3.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_4.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                        248,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_SHIFT_LEFT_WITH_SIGNED32_AND_UNSIGNED32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_shift_left_with_signed32_and_unsigned32_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_SHIFT_LEFT_WITH_SIGNED32_AND_UNSIGNED32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSShiftLeftWithSigned32AndUnsigned32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_js_typed_lowering_test(),
            SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                237,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                237,
            ),
            UniquePtrJSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32Test>>(TestFactoryImplVtable::<JSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32Test>::new_js_typed_lowering_test_js_shift_left_with_signed32_and_unsigned32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSTypedLoweringTest::construct(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TEST_JS_SHIFT_LEFT_WITH_SIGNED32_AND_UNSIGNED32_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTypedLoweringTest::destroy(this as *mut JSTypedLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32TestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32Test),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32Test),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32Test),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32Test),
    pub setup: unsafe fn(
        *mut JSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_SHIFT_LEFT_WITH_SIGNED32_AND_UNSIGNED32_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32TestVtable {
        destroy: JSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32Test::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// JSShiftRight

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSShiftRightWithSigned32AndConstantTest {
    pub base: JSTypedLoweringTest,
}

impl JSTypedLoweringTestJSShiftRightWithSigned32AndConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        let lhs = GraphTest::parameter_type(this as *mut GraphTest, Type::signed32(), 0);
        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let mut rhs_i: f64 = 0.0;
        while rhs_i <= 31.0 {
            let mut rhs_done = false;
            while !rhs_done {
                let rhs = rhs_i;
                while !rhs_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                                262,
                                Message::shl::<f64>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<4>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"rhs\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    rhs,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !rhs_done {
                            let r = JSTypedLoweringTest::reduce(
                                this as *mut JSTypedLoweringTest,
                                TFGraph::new_node_node_node_node_13(
                                    GraphTest::graph(this as *mut GraphTest),
                                    JSOperatorBuilder::shift_right(
                                        JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest),
                                        &feedback_source_with_one_binary_slot(this as *mut JSTypedLoweringTest),
                                    ),
                                    lhs,
                                    GraphTest::number_constant(this as *mut GraphTest, rhs),
                                    feedback,
                                    context,
                                    GraphTest::empty_frame_state(this as *mut GraphTest),
                                    effect,
                                    control,
                                ),
                            );
                            {
                                rt::scoped!(
                                    AssertionResultExpectation,
                                    gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::from_bool(r.changed()),
                                        expected_result: true
                                    }
                                );
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t, Message);
                                        rt::temp!(t_2, basic_string<i8>);
                                        rt::temp!(t_3, AssertHelper);
                                        Message::construct(t.p());
                                        let a = t.live() as *const Message;
                                        AssertHelper::construct_string_view(
                                            t_3.p(),
                                            TestPartResultType::FatalFailure,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc"
                                                    .as_ptr(),
                                                __size: 59,
                                                _of: std::marker::PhantomData,
                                            },
                                            267,
                                            <basic_string<i8>>::to_string_view({
                                                get_bool_assertion_failure_message(
                                                    t_2.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"r.Changed()".as_ptr(),
                                                    c"false".as_ptr(),
                                                    c"true".as_ptr(),
                                                );
                                                t_2.live()
                                            }),
                                        );
                                        AssertHelper::assign(t_3.live(), a);
                                    }
                                    return;
                                }
                            }
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                {
                                    rt::temp!(t, Matcher<*mut Node>);
                                    let mut t_2 = rt::room!(BitEqMatcherP<f64>);
                                    rt::temp!(t_3, Matcher<f64>);
                                    rt::temp!(t_4, Matcher<*mut Node>);
                                    rt::temp!(t_5, Matcher<*mut Node>);
                                    rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                    make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_6.p(), {
                                        is_number_shift_right(
                                            t_5.p(),
                                            {
                                                <Matcher<*mut Node>>::construct_from_value(t.p(), lhs);
                                                t.live()
                                            },
                                            {
                                                is_number_constant(t_4.p(), {
                                                    MatcherBaseImplF64::to_f64_matcher_2(t_3.p(), {
                                                        t_2 = bit_eq::<f64>(rhs);
                                                        &raw const t_2.base
                                                    });
                                                    t_3.live()
                                                });
                                                t_4.live()
                                            },
                                        );
                                        t_5.live()
                                    });
                                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                        *mut Node,
                                        *mut Node,
                                        0,
                                        MatcherCastImplNodePtrMatcherNode,
                                    >(
                                        &raw mut gtest_ar, t_6.live(), c"r.replacement()".as_ptr(), &r.replacement()
                                    );
                                }
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t, Message);
                                        rt::temp!(t_2, AssertHelper);
                                        Message::construct(t.p());
                                        let a = t.live() as *const Message;
                                        AssertHelper::construct(
                                            t_2.p(),
                                            TestPartResultType::NonFatalFailure,
                                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                                            269,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            rhs_done = true;
                        }
                    }
                }
            }
            rhs_i += 1.0;
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_WITH_SIGNED32_AND_CONSTANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_shift_right_with_signed32_and_constant_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_WITH_SIGNED32_AND_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTestJSShiftRightWithSigned32AndConstantTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSShiftRightWithSigned32AndConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_js_typed_lowering_test(),
            SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                256,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                256,
            ),
            UniquePtrJSTypedLoweringTestJSShiftRightWithSigned32AndConstantTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<JSTypedLoweringTestJSShiftRightWithSigned32AndConstantTest>,
                >(TestFactoryImplVtable::<
                    JSTypedLoweringTestJSShiftRightWithSigned32AndConstantTest,
                >::new_js_typed_lowering_test_js_shift_right_with_signed32_and_constant_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTestJSShiftRightWithSigned32AndConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSTypedLoweringTest::construct(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_WITH_SIGNED32_AND_CONSTANT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // JSShiftRight
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTypedLoweringTest::destroy(this as *mut JSTypedLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSShiftRightWithSigned32AndConstantTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSShiftRightWithSigned32AndConstantTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSShiftRightWithSigned32AndConstantTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSShiftRightWithSigned32AndConstantTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSShiftRightWithSigned32AndConstantTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSShiftRightWithSigned32AndConstantTest),
    pub setup: unsafe fn(
        *mut JSTypedLoweringTestJSShiftRightWithSigned32AndConstantTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_WITH_SIGNED32_AND_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSShiftRightWithSigned32AndConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTestJSShiftRightWithSigned32AndConstantTestVtable {
        destroy: JSTypedLoweringTestJSShiftRightWithSigned32AndConstantTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTestJSShiftRightWithSigned32AndConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTestJSShiftRightWithSigned32AndConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32Test {
    pub base: JSTypedLoweringTest,
}

impl JSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let lhs = GraphTest::parameter_type(this as *mut GraphTest, Type::signed32(), 0);
        let rhs = GraphTest::parameter_type(this as *mut GraphTest, Type::unsigned32(), 0);
        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSTypedLoweringTest::reduce(
            this as *mut JSTypedLoweringTest,
            TFGraph::new_node_node_node_node_13(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::shift_right(
                    JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest),
                    &feedback_source_with_one_binary_slot(this as *mut JSTypedLoweringTest),
                ),
                lhs,
                rhs,
                feedback,
                context,
                GraphTest::empty_frame_state(this as *mut GraphTest),
                effect,
                control,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        284,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                    is_number_shift_right(
                        t_3.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), lhs);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), rhs);
                            t_2.live()
                        },
                    );
                    t_3.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_4.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                        285,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_WITH_SIGNED32_AND_UNSIGNED32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_shift_right_with_signed32_and_unsigned32_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_WITH_SIGNED32_AND_UNSIGNED32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSShiftRightWithSigned32AndUnsigned32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_js_typed_lowering_test(),
            SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                274,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                274,
            ),
            UniquePtrJSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32Test>>(TestFactoryImplVtable::<JSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32Test>::new_js_typed_lowering_test_js_shift_right_with_signed32_and_unsigned32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSTypedLoweringTest::construct(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_WITH_SIGNED32_AND_UNSIGNED32_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTypedLoweringTest::destroy(this as *mut JSTypedLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32TestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32Test),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32Test),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32Test),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32Test),
    pub setup: unsafe fn(
        *mut JSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_WITH_SIGNED32_AND_UNSIGNED32_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32TestVtable {
        destroy: JSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32Test::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// JSShiftRightLogical

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTest {
    pub base: JSTypedLoweringTest,
}

impl JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        let lhs = GraphTest::parameter_type(this as *mut GraphTest, Type::unsigned32(), 0);
        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let mut rhs_i: f64 = 0.0;
        while rhs_i <= 31.0 {
            let mut rhs_done = false;
            while !rhs_done {
                let rhs = rhs_i;
                while !rhs_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                                300,
                                Message::shl::<f64>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<4>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"rhs\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    rhs,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !rhs_done {
                            let r = JSTypedLoweringTest::reduce(
                                this as *mut JSTypedLoweringTest,
                                TFGraph::new_node_node_node_node_13(
                                    GraphTest::graph(this as *mut GraphTest),
                                    JSOperatorBuilder::shift_right_logical(
                                        JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest),
                                        &feedback_source_with_one_binary_slot(this as *mut JSTypedLoweringTest),
                                    ),
                                    lhs,
                                    GraphTest::number_constant(this as *mut GraphTest, rhs),
                                    feedback,
                                    context,
                                    GraphTest::empty_frame_state(this as *mut GraphTest),
                                    effect,
                                    control,
                                ),
                            );
                            {
                                rt::scoped!(
                                    AssertionResultExpectation,
                                    gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::from_bool(r.changed()),
                                        expected_result: true
                                    }
                                );
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t, Message);
                                        rt::temp!(t_2, basic_string<i8>);
                                        rt::temp!(t_3, AssertHelper);
                                        Message::construct(t.p());
                                        let a = t.live() as *const Message;
                                        AssertHelper::construct_string_view(
                                            t_3.p(),
                                            TestPartResultType::FatalFailure,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc"
                                                    .as_ptr(),
                                                __size: 59,
                                                _of: std::marker::PhantomData,
                                            },
                                            305,
                                            <basic_string<i8>>::to_string_view({
                                                get_bool_assertion_failure_message(
                                                    t_2.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"r.Changed()".as_ptr(),
                                                    c"false".as_ptr(),
                                                    c"true".as_ptr(),
                                                );
                                                t_2.live()
                                            }),
                                        );
                                        AssertHelper::assign(t_3.live(), a);
                                    }
                                    return;
                                }
                            }
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                {
                                    rt::temp!(t, Matcher<*mut Node>);
                                    let mut t_2 = rt::room!(BitEqMatcherP<f64>);
                                    rt::temp!(t_3, Matcher<f64>);
                                    rt::temp!(t_4, Matcher<*mut Node>);
                                    rt::temp!(t_5, Matcher<*mut Node>);
                                    rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                    make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_6.p(), {
                                        is_number_shift_right_logical(
                                            t_5.p(),
                                            {
                                                <Matcher<*mut Node>>::construct_from_value(t.p(), lhs);
                                                t.live()
                                            },
                                            {
                                                is_number_constant(t_4.p(), {
                                                    MatcherBaseImplF64::to_f64_matcher_2(t_3.p(), {
                                                        t_2 = bit_eq::<f64>(rhs);
                                                        &raw const t_2.base
                                                    });
                                                    t_3.live()
                                                });
                                                t_4.live()
                                            },
                                        );
                                        t_5.live()
                                    });
                                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                        *mut Node,
                                        *mut Node,
                                        0,
                                        MatcherCastImplNodePtrMatcherNode,
                                    >(
                                        &raw mut gtest_ar, t_6.live(), c"r.replacement()".as_ptr(), &r.replacement()
                                    );
                                }
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t, Message);
                                        rt::temp!(t_2, AssertHelper);
                                        Message::construct(t.p());
                                        let a = t.live() as *const Message;
                                        AssertHelper::construct(
                                            t_2.p(),
                                            TestPartResultType::NonFatalFailure,
                                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                                            307,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            rhs_done = true;
                        }
                    }
                }
            }
            rhs_i += 1.0;
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_LOGICAL_WITH_UNSIGNED32_AND_CONSTANT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_shift_right_logical_with_unsigned32_and_constant_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_LOGICAL_WITH_UNSIGNED32_AND_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSShiftRightLogicalWithUnsigned32AndConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_js_typed_lowering_test(),
            SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                294,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                294,
            ),
            UniquePtrJSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTest>>(TestFactoryImplVtable::<JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTest>::new_js_typed_lowering_test_js_shift_right_logical_with_unsigned32_and_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSTypedLoweringTest::construct(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_LOGICAL_WITH_UNSIGNED32_AND_CONSTANT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // JSShiftRightLogical
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTypedLoweringTest::destroy(this as *mut JSTypedLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTest),
    pub setup: unsafe fn(
        *mut JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_LOGICAL_WITH_UNSIGNED32_AND_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTestVtable {
        destroy: JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32Test {
    pub base: JSTypedLoweringTest,
}

impl JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let lhs = GraphTest::parameter_type(this as *mut GraphTest, Type::unsigned32(), 0);
        let rhs = GraphTest::parameter_type(this as *mut GraphTest, Type::unsigned32(), 0);
        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSTypedLoweringTest::reduce(
            this as *mut JSTypedLoweringTest,
            TFGraph::new_node_node_node_node_13(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::shift_right_logical(
                    JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest),
                    &feedback_source_with_one_binary_slot(this as *mut JSTypedLoweringTest),
                ),
                lhs,
                rhs,
                feedback,
                context,
                GraphTest::empty_frame_state(this as *mut GraphTest),
                effect,
                control,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        322,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                    is_number_shift_right_logical(
                        t_3.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), lhs);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), rhs);
                            t_2.live()
                        },
                    );
                    t_3.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_4.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                        323,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_LOGICAL_WITH_UNSIGNED32_AND_UNSIGNED32_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_shift_right_logical_with_unsigned32_and_unsigned32_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_LOGICAL_WITH_UNSIGNED32_AND_UNSIGNED32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSShiftRightLogicalWithUnsigned32AndUnsigned32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_js_typed_lowering_test(),
            SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                312,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                312,
            ),
            UniquePtrJSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32Test>>(TestFactoryImplVtable::<JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32Test>::new_js_typed_lowering_test_js_shift_right_logical_with_unsigned32_and_unsigned32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSTypedLoweringTest::construct(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_LOGICAL_WITH_UNSIGNED32_AND_UNSIGNED32_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTypedLoweringTest::destroy(this as *mut JSTypedLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32TestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32Test),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32Test),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32Test),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32Test),
    pub setup: unsafe fn(
        *mut JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_LOGICAL_WITH_UNSIGNED32_AND_UNSIGNED32_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32TestVtable {
        destroy: JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32Test::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// JSHasContextExtension

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSHasContextExtensionTest {
    pub base: JSTypedLoweringTest,
}

impl JSTypedLoweringTestJSHasContextExtensionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let context = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let branch = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::branch(
                GraphTest::common(this as *mut GraphTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            GraphTest::parameter_type(this as *mut GraphTest, Type::boolean(), 1),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let control = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let has_ext0 = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            JSOperatorBuilder::has_context_extension(
                JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest),
                0,
            ),
            context,
            effect,
            control,
        );
        let sentinel0 = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::effect_phi(GraphTest::common(this as *mut GraphTest), 1),
            has_ext0,
            control,
        );
        let r0 = JSTypedLoweringTest::reduce(this as *mut JSTypedLoweringTest, has_ext0);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r0.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        341,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r0.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<FieldAccess>);
                rt::temp!(t_2, Matcher<FieldAccess>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_8, Matcher<*mut Node>);
                rt::temp!(t_9, Matcher<*mut Node>);
                rt::temp!(t_10, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_5.p(), {
                    is_load_field(
                        t_6.p(),
                        {
                            <Matcher<FieldAccess>>::construct_from_value(t.p(), AccessBuilder::for_scope_info_flags());
                            t.live()
                        },
                        {
                            is_load_field(
                                t_8.p(),
                                {
                                    <Matcher<FieldAccess>>::construct_from_value(
                                        t_2.p(),
                                        AccessBuilder::for_context_slot(ContextField::SCOPE_INFO_INDEX as usize),
                                    );
                                    t_2.live()
                                },
                                {
                                    <Matcher<*mut Node>>::construct_from_value(t_3.p(), context);
                                    t_3.live()
                                },
                                {
                                    <Matcher<*mut Node>>::construct_from_value(t_4.p(), effect);
                                    t_4.live()
                                },
                                {
                                    <Matcher<*mut Node>>::construct_from_value(t_7.p(), control);
                                    t_7.live()
                                },
                            );
                            t_8.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_m::<*const AnythingMatcher, *const AnythingMatcher, ()>(
                                t_9.p(),
                                __STATIC.p(),
                            );
                            t_9.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_10.p(), control);
                            t_10.live()
                        },
                    );
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(
                    &raw mut gtest_ar,
                    t_5.live(),
                    c"NodeProperties::GetEffectInput(sentinel0)".as_ptr(),
                    &NodeProperties::get_effect_input(sentinel0, 0),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                        348,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let has_ext1 = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            JSOperatorBuilder::has_context_extension(
                JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest),
                1,
            ),
            context,
            effect,
            control,
        );
        let sentinel1 = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::effect_phi(GraphTest::common(this as *mut GraphTest), 1),
            has_ext1,
            control,
        );
        let r1 = JSTypedLoweringTest::reduce(this as *mut JSTypedLoweringTest, has_ext1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r1.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        355,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r1.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<FieldAccess>);
                rt::temp!(t_2, Matcher<FieldAccess>);
                rt::temp!(t_3, Matcher<FieldAccess>);
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_5, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_8, Matcher<*mut Node>);
                rt::temp!(t_9, Matcher<*mut Node>);
                rt::temp!(t_10, Matcher<*mut Node>);
                rt::temp!(t_11, Matcher<*mut Node>);
                rt::temp!(t_12, Matcher<*mut Node>);
                rt::temp!(t_13, Matcher<*mut Node>);
                rt::temp!(t_14, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_14.p(), {
                    is_load_field(
                        t_13.p(),
                        {
                            <Matcher<FieldAccess>>::construct_from_value(t.p(), AccessBuilder::for_scope_info_flags());
                            t.live()
                        },
                        {
                            is_load_field(
                                t_10.p(),
                                {
                                    <Matcher<FieldAccess>>::construct_from_value(
                                        t_2.p(),
                                        AccessBuilder::for_context_slot(ContextField::SCOPE_INFO_INDEX as usize),
                                    );
                                    t_2.live()
                                },
                                {
                                    is_load_field(
                                        t_7.p(),
                                        {
                                            <Matcher<FieldAccess>>::construct_from_value(
                                                t_3.p(),
                                                AccessBuilder::for_context_slot_known_pointer(
                                                    ContextField::PREVIOUS_INDEX as usize,
                                                ),
                                            );
                                            t_3.live()
                                        },
                                        {
                                            <Matcher<*mut Node>>::construct_from_value(t_4.p(), context);
                                            t_4.live()
                                        },
                                        {
                                            <Matcher<*mut Node>>::construct_from_value(t_5.p(), effect);
                                            t_5.live()
                                        },
                                        {
                                            <Matcher<*mut Node>>::construct_from_value(t_6.p(), control);
                                            t_6.live()
                                        },
                                    );
                                    t_7.live()
                                },
                                {
                                    <Matcher<*mut Node>>::construct_from_m::<
                                        *const AnythingMatcher,
                                        *const AnythingMatcher,
                                        (),
                                    >(t_8.p(), __STATIC.p());
                                    t_8.live()
                                },
                                {
                                    <Matcher<*mut Node>>::construct_from_value(t_9.p(), control);
                                    t_9.live()
                                },
                            );
                            t_10.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_m::<*const AnythingMatcher, *const AnythingMatcher, ()>(
                                t_11.p(),
                                __STATIC.p(),
                            );
                            t_11.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_12.p(), control);
                            t_12.live()
                        },
                    );
                    t_13.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(
                    &raw mut gtest_ar,
                    t_14.live(),
                    c"NodeProperties::GetEffectInput(sentinel1)".as_ptr(),
                    &NodeProperties::get_effect_input(sentinel1, 0),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                        365,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_HAS_CONTEXT_EXTENSION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_has_context_extension_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_HAS_CONTEXT_EXTENSION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTestJSHasContextExtensionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSHasContextExtension".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_js_typed_lowering_test(),
            SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                329,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                329,
            ),
            UniquePtrJSTypedLoweringTestJSHasContextExtensionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTestJSHasContextExtensionTest>>(TestFactoryImplVtable::<JSTypedLoweringTestJSHasContextExtensionTest>::new_js_typed_lowering_test_js_has_context_extension_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTestJSHasContextExtensionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSTypedLoweringTest::construct(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TEST_JS_HAS_CONTEXT_EXTENSION_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // JSHasContextExtension
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTypedLoweringTest::destroy(this as *mut JSTypedLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSHasContextExtensionTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSHasContextExtensionTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSHasContextExtensionTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSHasContextExtensionTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSHasContextExtensionTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSHasContextExtensionTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTestJSHasContextExtensionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_HAS_CONTEXT_EXTENSION_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSHasContextExtensionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTestJSHasContextExtensionTestVtable {
        destroy: JSTypedLoweringTestJSHasContextExtensionTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTestJSHasContextExtensionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTestJSHasContextExtensionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// JSLoadContextNoCell

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSLoadContextNoCellTest {
    pub base: JSTypedLoweringTest,
}

impl JSTypedLoweringTestJSLoadContextNoCellTest {
    pub unsafe fn test_body(this: *mut Self) {
        let context = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let branch = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::branch(
                GraphTest::common(this as *mut GraphTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            GraphTest::parameter_type(this as *mut GraphTest, Type::boolean(), 1),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let control = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        for index in rt::values_in(INDICES.p()) {
            let mut index_done = false;
            while !index_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            378,
                            Message::shl::<usize>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<6>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"index\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                index,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !index_done {
                        for immutable in rt::values_in(TEST_BODY_BOOLEANS.p()) {
                            let mut immutable_done = false;
                            while !immutable_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                                            379,
                                            Message::shl_bool(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"immutable\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                immutable,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !immutable_done {
                                        let r1 = JSTypedLoweringTest::reduce(
                                            this as *mut JSTypedLoweringTest,
                                            TFGraph::new_node_node_node_operator_3(
                                                GraphTest::graph(this as *mut GraphTest),
                                                JSOperatorBuilder::load_context_no_cell(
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
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
                                                    expected_result: true
                                                }
                                            );
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, basic_string<i8>);
                                                    rt::temp!(t_3, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(), __size: 59, _of: std::marker::PhantomData }, 383, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_2.live()
                                                    }));
                                                    AssertHelper::assign(t_3.live(), a);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            {
                                                rt::temp!(t, Matcher<FieldAccess>);
                                                rt::temp!(t_2, Matcher<*mut Node>);
                                                rt::temp!(t_3, Matcher<*mut Node>);
                                                rt::temp!(t_4, Matcher<*mut Node>);
                                                rt::temp!(t_5, Matcher<*mut Node>);
                                                rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_6.p(), {
                                                    is_load_field(
                                                        t_5.p(),
                                                        {
                                                            <Matcher<FieldAccess>>::construct_from_value(
                                                                t.p(),
                                                                AccessBuilder::for_context_slot(index),
                                                            );
                                                            t.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(
                                                                t_2.p(),
                                                                context,
                                                            );
                                                            t_2.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t_3.p(), effect);
                                                            t_3.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(
                                                                t_4.p(),
                                                                control,
                                                            );
                                                            t_4.live()
                                                        },
                                                    );
                                                    t_5.live()
                                                });
                                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                    *mut Node,
                                                    *mut Node,
                                                    0,
                                                    MatcherCastImplNodePtrMatcherNode,
                                                >(
                                                    &raw mut gtest_ar,
                                                    t_6.live(),
                                                    c"r1.replacement()".as_ptr(),
                                                    &r1.replacement(),
                                                );
                                            }
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(
                                                        t_2.p(),
                                                        TestPartResultType::NonFatalFailure,
                                                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc"
                                                            .as_ptr(),
                                                        386,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        let r2 = JSTypedLoweringTest::reduce(
                                            this as *mut JSTypedLoweringTest,
                                            TFGraph::new_node_node_node_operator_3(
                                                GraphTest::graph(this as *mut GraphTest),
                                                JSOperatorBuilder::load_context_no_cell(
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
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
                                                    expected_result: true
                                                }
                                            );
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, basic_string<i8>);
                                                    rt::temp!(t_3, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(), __size: 59, _of: std::marker::PhantomData }, 391, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_2.live()
                                                    }));
                                                    AssertHelper::assign(t_3.live(), a);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            {
                                                rt::temp!(t, Matcher<FieldAccess>);
                                                rt::temp!(t_2, Matcher<FieldAccess>);
                                                rt::temp!(t_3, Matcher<*mut Node>);
                                                rt::temp!(t_4, Matcher<*mut Node>);
                                                rt::temp!(t_5, Matcher<*mut Node>);
                                                rt::temp!(t_6, Matcher<*mut Node>);
                                                rt::temp!(t_7, Matcher<*mut Node>);
                                                rt::temp!(t_8, Matcher<*mut Node>);
                                                rt::temp!(t_9, Matcher<*mut Node>);
                                                rt::temp!(t_10, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(
                                                    t_10.p(),
                                                    {
                                                        is_load_field(
                                                            t_9.p(),
                                                            {
                                                                <Matcher<FieldAccess>>::construct_from_value(
                                                                    t.p(),
                                                                    AccessBuilder::for_context_slot(index),
                                                                );
                                                                t.live()
                                                            },
                                                            {
                                                                is_load_field(
                                                                    t_6.p(),
                                                                    {
                                                                        <Matcher<FieldAccess>>::construct_from_value(t_2.p(), AccessBuilder::for_context_slot_known_pointer(ContextField::PREVIOUS_INDEX as usize));
                                                                        t_2.live()
                                                                    },
                                                                    {
                                                                        <Matcher<*mut Node>>::construct_from_value(
                                                                            t_3.p(),
                                                                            context,
                                                                        );
                                                                        t_3.live()
                                                                    },
                                                                    {
                                                                        <Matcher<*mut Node>>::construct_from_value(
                                                                            t_4.p(),
                                                                            effect,
                                                                        );
                                                                        t_4.live()
                                                                    },
                                                                    {
                                                                        <Matcher<*mut Node>>::construct_from_value(
                                                                            t_5.p(),
                                                                            control,
                                                                        );
                                                                        t_5.live()
                                                                    },
                                                                );
                                                                t_6.live()
                                                            },
                                                            {
                                                                <Matcher<*mut Node>>::construct_from_m::<
                                                                    *const AnythingMatcher,
                                                                    *const AnythingMatcher,
                                                                    (),
                                                                >(
                                                                    t_7.p(), __STATIC.p()
                                                                );
                                                                t_7.live()
                                                            },
                                                            {
                                                                <Matcher<*mut Node>>::construct_from_value(
                                                                    t_8.p(),
                                                                    control,
                                                                );
                                                                t_8.live()
                                                            },
                                                        );
                                                        t_9.live()
                                                    },
                                                );
                                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                    *mut Node,
                                                    *mut Node,
                                                    0,
                                                    MatcherCastImplNodePtrMatcherNode,
                                                >(
                                                    &raw mut gtest_ar,
                                                    t_10.live(),
                                                    c"r2.replacement()".as_ptr(),
                                                    &r2.replacement(),
                                                );
                                            }
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(
                                                        t_2.p(),
                                                        TestPartResultType::NonFatalFailure,
                                                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc"
                                                            .as_ptr(),
                                                        398,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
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

pub static JS_TYPED_LOWERING_TEST_JS_LOAD_CONTEXT_NO_CELL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_load_context_no_cell_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_LOAD_CONTEXT_NO_CELL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTestJSLoadContextNoCellTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSLoadContextNoCell".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_js_typed_lowering_test(),
            SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                371,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                371,
            ),
            UniquePtrJSTypedLoweringTestJSLoadContextNoCellTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTestJSLoadContextNoCellTest>>(TestFactoryImplVtable::<JSTypedLoweringTestJSLoadContextNoCellTest>::new_js_typed_lowering_test_js_load_context_no_cell_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_BOOLEANS: rt::Global<[bool; 2]> = rt::Global::new([false, true]);

impl JSTypedLoweringTestJSLoadContextNoCellTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSTypedLoweringTest::construct(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TEST_JS_LOAD_CONTEXT_NO_CELL_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // JSLoadContextNoCell
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTypedLoweringTest::destroy(this as *mut JSTypedLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSLoadContextNoCellTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSLoadContextNoCellTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSLoadContextNoCellTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSLoadContextNoCellTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSLoadContextNoCellTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSLoadContextNoCellTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTestJSLoadContextNoCellTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_LOAD_CONTEXT_NO_CELL_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSLoadContextNoCellTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTestJSLoadContextNoCellTestVtable {
        destroy: JSTypedLoweringTestJSLoadContextNoCellTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTestJSLoadContextNoCellTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTestJSLoadContextNoCellTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// JSStoreContextNoCell

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSStoreContextNoCellTest {
    pub base: JSTypedLoweringTest,
}

impl JSTypedLoweringTestJSStoreContextNoCellTest {
    pub unsafe fn test_body(this: *mut Self) {
        let context = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let branch = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::branch(
                GraphTest::common(this as *mut GraphTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            GraphTest::parameter_type(this as *mut GraphTest, Type::boolean(), 1),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let control = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        for index in rt::values_in(INDICES.p()) {
            let mut index_done = false;
            while !index_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            412,
                            Message::shl::<usize>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<6>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"index\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                index,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !index_done {
                        for type_ in rt::values_in(JS_TYPES.p()) {
                            let mut type_done = false;
                            while !type_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                                            413,
                                            Message::shl_3::<Type>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<5>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"type\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                type_,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !type_done {
                                        let value = GraphTest::parameter_type(this as *mut GraphTest, type_, 0);
                                        let r1 = JSTypedLoweringTest::reduce(
                                            this as *mut JSTypedLoweringTest,
                                            TFGraph::new_node_node_node_node_16(
                                                GraphTest::graph(this as *mut GraphTest),
                                                JSOperatorBuilder::store_context_no_cell(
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
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
                                                    expected_result: true
                                                }
                                            );
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, basic_string<i8>);
                                                    rt::temp!(t_3, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(), __size: 59, _of: std::marker::PhantomData }, 419, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_2.live()
                                                    }));
                                                    AssertHelper::assign(t_3.live(), a);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            {
                                                rt::temp!(t, Matcher<FieldAccess>);
                                                rt::temp!(t_2, Matcher<*mut Node>);
                                                rt::temp!(t_3, Matcher<*mut Node>);
                                                rt::temp!(t_4, Matcher<*mut Node>);
                                                rt::temp!(t_5, Matcher<*mut Node>);
                                                rt::temp!(t_6, Matcher<*mut Node>);
                                                rt::temp!(t_7, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_7.p(), {
                                                    is_store_field(
                                                        t_6.p(),
                                                        {
                                                            <Matcher<FieldAccess>>::construct_from_value(
                                                                t.p(),
                                                                AccessBuilder::for_context_slot(index),
                                                            );
                                                            t.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(
                                                                t_2.p(),
                                                                context,
                                                            );
                                                            t_2.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t_3.p(), value);
                                                            t_3.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t_4.p(), effect);
                                                            t_4.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(
                                                                t_5.p(),
                                                                control,
                                                            );
                                                            t_5.live()
                                                        },
                                                    );
                                                    t_6.live()
                                                });
                                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                    *mut Node,
                                                    *mut Node,
                                                    0,
                                                    MatcherCastImplNodePtrMatcherNode,
                                                >(
                                                    &raw mut gtest_ar,
                                                    t_7.live(),
                                                    c"r1.replacement()".as_ptr(),
                                                    &r1.replacement(),
                                                );
                                            }
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(
                                                        t_2.p(),
                                                        TestPartResultType::NonFatalFailure,
                                                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc"
                                                            .as_ptr(),
                                                        422,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        let r2 = JSTypedLoweringTest::reduce(
                                            this as *mut JSTypedLoweringTest,
                                            TFGraph::new_node_node_node_node_16(
                                                GraphTest::graph(this as *mut GraphTest),
                                                JSOperatorBuilder::store_context_no_cell(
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
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
                                                    expected_result: true
                                                }
                                            );
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, basic_string<i8>);
                                                    rt::temp!(t_3, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(), __size: 59, _of: std::marker::PhantomData }, 427, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_2.live()
                                                    }));
                                                    AssertHelper::assign(t_3.live(), a);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            {
                                                rt::temp!(t, Matcher<FieldAccess>);
                                                rt::temp!(t_2, Matcher<FieldAccess>);
                                                rt::temp!(t_3, Matcher<*mut Node>);
                                                rt::temp!(t_4, Matcher<*mut Node>);
                                                rt::temp!(t_5, Matcher<*mut Node>);
                                                rt::temp!(t_6, Matcher<*mut Node>);
                                                rt::temp!(t_7, Matcher<*mut Node>);
                                                rt::temp!(t_8, Matcher<*mut Node>);
                                                rt::temp!(t_9, Matcher<*mut Node>);
                                                rt::temp!(t_10, Matcher<*mut Node>);
                                                rt::temp!(t_11, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(
                                                    t_11.p(),
                                                    {
                                                        is_store_field(
                                                            t_10.p(),
                                                            {
                                                                <Matcher<FieldAccess>>::construct_from_value(
                                                                    t.p(),
                                                                    AccessBuilder::for_context_slot(index),
                                                                );
                                                                t.live()
                                                            },
                                                            {
                                                                is_load_field(
                                                                    t_6.p(),
                                                                    {
                                                                        <Matcher<FieldAccess>>::construct_from_value(t_2.p(), AccessBuilder::for_context_slot_known_pointer(ContextField::PREVIOUS_INDEX as usize));
                                                                        t_2.live()
                                                                    },
                                                                    {
                                                                        <Matcher<*mut Node>>::construct_from_value(
                                                                            t_3.p(),
                                                                            context,
                                                                        );
                                                                        t_3.live()
                                                                    },
                                                                    {
                                                                        <Matcher<*mut Node>>::construct_from_value(
                                                                            t_4.p(),
                                                                            effect,
                                                                        );
                                                                        t_4.live()
                                                                    },
                                                                    {
                                                                        <Matcher<*mut Node>>::construct_from_value(
                                                                            t_5.p(),
                                                                            control,
                                                                        );
                                                                        t_5.live()
                                                                    },
                                                                );
                                                                t_6.live()
                                                            },
                                                            {
                                                                <Matcher<*mut Node>>::construct_from_value(
                                                                    t_7.p(),
                                                                    value,
                                                                );
                                                                t_7.live()
                                                            },
                                                            {
                                                                <Matcher<*mut Node>>::construct_from_m::<
                                                                    *const AnythingMatcher,
                                                                    *const AnythingMatcher,
                                                                    (),
                                                                >(
                                                                    t_8.p(), __STATIC.p()
                                                                );
                                                                t_8.live()
                                                            },
                                                            {
                                                                <Matcher<*mut Node>>::construct_from_value(
                                                                    t_9.p(),
                                                                    control,
                                                                );
                                                                t_9.live()
                                                            },
                                                        );
                                                        t_10.live()
                                                    },
                                                );
                                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                    *mut Node,
                                                    *mut Node,
                                                    0,
                                                    MatcherCastImplNodePtrMatcherNode,
                                                >(
                                                    &raw mut gtest_ar,
                                                    t_11.live(),
                                                    c"r2.replacement()".as_ptr(),
                                                    &r2.replacement(),
                                                );
                                            }
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(
                                                        t_2.p(),
                                                        TestPartResultType::NonFatalFailure,
                                                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc"
                                                            .as_ptr(),
                                                        434,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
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

pub static JS_TYPED_LOWERING_TEST_JS_STORE_CONTEXT_NO_CELL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_store_context_no_cell_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_STORE_CONTEXT_NO_CELL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTestJSStoreContextNoCellTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSStoreContextNoCell".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_js_typed_lowering_test(),
            SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                406,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                406,
            ),
            UniquePtrJSTypedLoweringTestJSStoreContextNoCellTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTestJSStoreContextNoCellTest>>(TestFactoryImplVtable::<JSTypedLoweringTestJSStoreContextNoCellTest>::new_js_typed_lowering_test_js_store_context_no_cell_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTestJSStoreContextNoCellTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSTypedLoweringTest::construct(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TEST_JS_STORE_CONTEXT_NO_CELL_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // JSStoreContextNoCell
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTypedLoweringTest::destroy(this as *mut JSTypedLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSStoreContextNoCellTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSStoreContextNoCellTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSStoreContextNoCellTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSStoreContextNoCellTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSStoreContextNoCellTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSStoreContextNoCellTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTestJSStoreContextNoCellTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_STORE_CONTEXT_NO_CELL_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSStoreContextNoCellTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTestJSStoreContextNoCellTestVtable {
        destroy: JSTypedLoweringTestJSStoreContextNoCellTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTestJSStoreContextNoCellTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTestJSStoreContextNoCellTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// JSLoadNamed

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSLoadNamedStringLengthTest {
    pub base: JSTypedLoweringTest,
}

impl JSTypedLoweringTestJSLoadNamedStringLengthTest {
    pub unsafe fn test_body(this: *mut Self) {
        let name = JSHeapBroker::length_string(GraphTest::broker(this as *mut GraphTest)).base.base;
        let receiver = GraphTest::parameter_type(this as *mut GraphTest, Type::string(), 0);
        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSTypedLoweringTest::reduce(
            this as *mut JSTypedLoweringTest,
            TFGraph::new_node_node_node_node_14(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::load_named(
                    JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest),
                    name,
                    &FeedbackSource::new(),
                ),
                receiver,
                feedback,
                context,
                GraphTest::empty_frame_state(this as *mut GraphTest),
                effect,
                control,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        453,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                    is_string_length(t_2.p(), {
                        <Matcher<*mut Node>>::construct_from_value(t.p(), receiver);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                        454,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_LOAD_NAMED_STRING_LENGTH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_load_named_string_length_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_LOAD_NAMED_STRING_LENGTH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTestJSLoadNamedStringLengthTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSLoadNamedStringLength".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_js_typed_lowering_test(),
            SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                443,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                443,
            ),
            UniquePtrJSTypedLoweringTestJSLoadNamedStringLengthTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTestJSLoadNamedStringLengthTest>>(TestFactoryImplVtable::<JSTypedLoweringTestJSLoadNamedStringLengthTest>::new_js_typed_lowering_test_js_load_named_string_length_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTestJSLoadNamedStringLengthTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSTypedLoweringTest::construct(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TEST_JS_LOAD_NAMED_STRING_LENGTH_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // JSLoadNamed
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTypedLoweringTest::destroy(this as *mut JSTypedLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSLoadNamedStringLengthTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSLoadNamedStringLengthTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSLoadNamedStringLengthTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSLoadNamedStringLengthTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSLoadNamedStringLengthTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSLoadNamedStringLengthTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTestJSLoadNamedStringLengthTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_LOAD_NAMED_STRING_LENGTH_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSLoadNamedStringLengthTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTestJSLoadNamedStringLengthTestVtable {
        destroy: JSTypedLoweringTestJSLoadNamedStringLengthTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTestJSLoadNamedStringLengthTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTestJSLoadNamedStringLengthTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// JSAdd

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSAddWithStringTest {
    pub base: JSTypedLoweringTest,
}

impl JSTypedLoweringTestJSAddWithStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        let lhs = GraphTest::parameter_type(this as *mut GraphTest, Type::string(), 0);
        let rhs = GraphTest::parameter_type(this as *mut GraphTest, Type::string(), 1);
        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
        let context = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 2);
        let frame_state = GraphTest::empty_frame_state(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSTypedLoweringTest::reduce(
            this as *mut JSTypedLoweringTest,
            TFGraph::new_node_node_node_node_13(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::add(
                    JSTypedLoweringTest::javascript(this as *mut JSTypedLoweringTest),
                    &feedback_source_with_one_binary_slot(this as *mut JSTypedLoweringTest),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        473,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_5.p(), {
                    is_string_concat(
                        t_4.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_m::<*const AnythingMatcher, *const AnythingMatcher, ()>(
                                t.p(),
                                __STATIC.p(),
                            );
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), lhs);
                            t_2.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_3.p(), rhs);
                            t_3.live()
                        },
                    );
                    t_4.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                        474,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_ADD_WITH_STRING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_add_with_string_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_ADD_WITH_STRING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTestJSAddWithStringTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSAddWithString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_js_typed_lowering_test(),
            SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                462,
            ),
            SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                462,
            ),
            UniquePtrJSTypedLoweringTestJSAddWithStringTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTestJSAddWithStringTest>>(TestFactoryImplVtable::<JSTypedLoweringTestJSAddWithStringTest>::new_js_typed_lowering_test_js_add_with_string_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTestJSAddWithStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSTypedLoweringTest::construct(this as *mut JSTypedLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TEST_JS_ADD_WITH_STRING_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // JSAdd
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTypedLoweringTest::destroy(this as *mut JSTypedLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSAddWithStringTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSAddWithStringTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSAddWithStringTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSAddWithStringTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSAddWithStringTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSAddWithStringTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTestJSAddWithStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_ADD_WITH_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSAddWithStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTestJSAddWithStringTestVtable {
        destroy: JSTypedLoweringTestJSAddWithStringTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTestJSAddWithStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTestJSAddWithStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTester {
    pub base: JSHeapBrokerTestBase,
    pub isolate: *mut Isolate,
    pub zone: *mut Zone,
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

impl JSTypedLoweringTester {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CompilationDependencies::destroy(&raw mut (*this).deps);
        Typer::destroy(&raw mut (*this).typer);
        JSHeapBrokerTestBase::destroy(this as *mut JSHeapBrokerTestBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, num_parameters: i32) {
        JSHeapBrokerTestBase::construct(this as *mut JSHeapBrokerTestBase, isolate, zone);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).tick_counter = TickCounter::new();
        (*this).binop = std::ptr::null::<Operator>();
        (*this).unop = std::ptr::null::<Operator>();
        JSOperatorBuilder::construct(&raw mut (*this).javascript, zone);
        MachineOperatorBuilder::construct(
            &raw mut (*this).machine,
            zone,
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::NO_FLAGS,
            AlignmentRequirements::full_unaligned_access_support(),
        );
        SimplifiedOperatorBuilder::construct(&raw mut (*this).simplified, zone);
        CommonOperatorBuilder::construct(&raw mut (*this).common, zone);
        TFGraph::construct(&raw mut (*this).graph, zone);
        Typer::construct(
            &raw mut (*this).typer,
            JSHeapBrokerTestBase::broker(this as *mut JSHeapBrokerTestBase),
            <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
            &raw mut (*this).graph,
            &raw mut (*this).tick_counter,
        );
        (*this).context_node = std::ptr::null_mut::<Node>();
        CompilationDependencies::construct(
            &raw mut (*this).deps,
            JSHeapBrokerTestBase::broker(this as *mut JSHeapBrokerTestBase),
            zone,
        );
        TFGraph::set_start(
            &raw mut (*this).graph,
            TFGraph::new_node_2(
                &raw mut (*this).graph,
                CommonOperatorBuilder::start(&raw mut (*this).common, num_parameters),
            ),
        );
        TFGraph::set_end(
            &raw mut (*this).graph,
            TFGraph::new_node_operator_node(
                &raw mut (*this).graph,
                CommonOperatorBuilder::end(&raw mut (*this).common, 1),
                TFGraph::start(&raw const (*this).graph),
            ),
        );
        Typer::run(&raw mut (*this).typer);
    }

    #[inline]
    pub unsafe fn main_isolate(this: *mut Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn main_zone(this: *mut Self) -> *mut Zone { (*this).zone }

    #[inline]
    pub unsafe fn parameter(this: *mut Self, t: Type, index: i32) -> *mut Node {
        let n = TFGraph::new_node_operator_node(
            &raw mut (*this).graph,
            CommonOperatorBuilder::parameter(&raw mut (*this).common, index, std::ptr::null::<i8>()),
            TFGraph::start(&raw const (*this).graph),
        );
        NodeProperties::set_type(n, t);
        n
    }

    #[inline]
    pub unsafe fn undefined_constant(this: *mut Self) -> *mut Node {
        let value = Handle::<HeapObject>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
        ));
        TFGraph::new_node_2(
            &raw mut (*this).graph,
            CommonOperatorBuilder::heap_constant(&raw mut (*this).common, &raw const value),
        )
    }

    #[inline]
    pub unsafe fn empty_frame_state(this: *mut Self, context: *mut Node) -> *mut Node {
        let parameters = TFGraph::new_node_2(
            &raw mut (*this).graph,
            CommonOperatorBuilder::state_values(&raw mut (*this).common, 0, SparseInputMask::dense()),
        );
        let locals = TFGraph::new_node_2(
            &raw mut (*this).graph,
            CommonOperatorBuilder::state_values(&raw mut (*this).common, 0, SparseInputMask::dense()),
        );
        let stack = TFGraph::new_node_2(
            &raw mut (*this).graph,
            CommonOperatorBuilder::state_values(&raw mut (*this).common, 0, SparseInputMask::dense()),
        );
        let function_info = CommonOperatorBuilder::create_frame_state_function_info(
            &raw mut (*this).common,
            FrameStateType::UnoptimizedFunction,
            0,
            0,
            0,
            Handle::<SharedFunctionInfo>::new(),
            Handle::<BytecodeArray>::new(),
        );
        let state_node = TFGraph::new_node_node_node_node_14(
            &raw mut (*this).graph,
            CommonOperatorBuilder::frame_state(
                &raw mut (*this).common,
                BytecodeOffset::none(),
                OutputFrameStateCombine::ignore(),
                function_info,
            ),
            parameters,
            locals,
            stack,
            context,
            Self::undefined_constant(this),
            TFGraph::start(&raw const (*this).graph),
        );
        state_node
    }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> *mut Node {
        rt::object!(
            jsgraph = JSGraph::construct(
                Self::main_isolate(this),
                &raw mut (*this).graph,
                &raw mut (*this).common,
                &raw mut (*this).javascript,
                &raw mut (*this).simplified,
                &raw mut (*this).machine
            )
        );
        rt::object!(
            graph_reducer = GraphReducer::construct(
                Self::main_zone(this),
                &raw mut (*this).graph,
                &raw mut (*this).tick_counter,
                JSHeapBrokerTestBase::broker(this as *mut JSHeapBrokerTestBase),
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<ObserveNodeManager>()
            )
        );
        rt::local!(
            reducer = JSTypedLowering::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                jsgraph,
                JSHeapBrokerTestBase::broker(this as *mut JSHeapBrokerTestBase),
                Self::main_zone(this)
            )
        );
        let reduction = JSTypedLowering::reduce(reducer, node);
        if reduction.changed() {
            return reduction.replacement();
        }
        node
    }

    #[inline]
    pub unsafe fn start(this: *mut Self) -> *mut Node { TFGraph::start(&raw const (*this).graph) }

    #[inline]
    pub unsafe fn context(this: *mut Self) -> *mut Node {
        if (*this).context_node.is_null() {
            (*this).context_node = TFGraph::new_node_operator_node(
                &raw mut (*this).graph,
                CommonOperatorBuilder::parameter(&raw mut (*this).common, -1, std::ptr::null::<i8>()),
                TFGraph::start(&raw const (*this).graph),
            );
        }
        (*this).context_node
    }

    #[inline]
    pub unsafe fn control(this: *mut Self) -> *mut Node { Self::start(this) }

    #[inline]
    pub unsafe fn check_binop(this: *mut Self, expected: IrOpcodeValue, node: *mut Node) {
        let _cmp = cmp_eq_impl_ir_opcode_value(expected, Node::opcode(node));
        rt::check!(_cmp, v8_fatal, c"expected == node->opcode()");
    }

    #[inline]
    pub unsafe fn check_binop_operator(this: *mut Self, expected: *const Operator, node: *mut Node) {
        let _cmp = cmp_eq_impl(Operator::opcode(expected), Operator::opcode(Node::op(node)));
        rt::check!(_cmp, v8_fatal, c"expected->opcode() == node->op()->opcode()");
    }

    #[inline]
    pub unsafe fn reduce_unop(this: *mut Self, op: *const Operator, input_type: Type) -> *mut Node {
        Self::reduce(this, Self::unop(this, op, Self::parameter(this, input_type, 0)))
    }

    #[inline]
    pub unsafe fn binop(this: *mut Self, op: *const Operator, left: *mut Node, right: *mut Node) -> *mut Node {
        // JS binops also require context, effect, and control
        rt::scoped!(VectorNodePtrAllocator_2, inputs = VectorNodePtrAllocator_2::new());
        VectorNodePtrAllocator_2::push_back(&raw mut inputs, left);
        VectorNodePtrAllocator_2::push_back(&raw mut inputs, right);
        if JSOperator::is_binary_with_feedback(Operator::opcode(op)) {
            VectorNodePtrAllocator_2::push_back_move_move(&raw mut inputs, Self::undefined_constant(this)); // Feedback vector.
        }
        if OperatorProperties::has_context_input(op) {
            VectorNodePtrAllocator_2::push_back_move_move(&raw mut inputs, Self::context(this));
        }
        let mut i: i32 = 0;
        while i < OperatorProperties::get_frame_state_input_count(op) {
            VectorNodePtrAllocator_2::push_back_move_move(
                &raw mut inputs,
                Self::empty_frame_state(this, Self::context(this)),
            );
            i += 1;
        }
        if Operator::effect_input_count(op) > 0 {
            VectorNodePtrAllocator_2::push_back_move_move(&raw mut inputs, Self::start(this));
        }
        if Operator::control_input_count(op) > 0 {
            VectorNodePtrAllocator_2::push_back_move_move(&raw mut inputs, Self::control(this));
        }
        TFGraph::new_node_with_input_count(
            &raw mut (*this).graph,
            op,
            VectorNodePtrAllocator_2::size(&raw const inputs) as i32,
            VectorNodePtrAllocator_2::front(&raw mut inputs),
            false,
        )
    }

    #[inline]
    pub unsafe fn unop(this: *mut Self, op: *const Operator, input: *mut Node) -> *mut Node {
        // JS unops also require context, effect, and control
        if OperatorProperties::get_frame_state_input_count(op) > 0 {
            check_eq!(
                1,
                OperatorProperties::get_frame_state_input_count(op),
                c"1 == OperatorProperties::GetFrameStateInputCount(op)"
            );
            TFGraph::new_node_node_node_node_15(
                &raw mut (*this).graph,
                op,
                input,
                Self::context(this),
                Self::empty_frame_state(this, Self::context(this)),
                Self::start(this),
                Self::control(this),
            )
        } else {
            TFGraph::new_node_node_node_node_16(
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
    pub unsafe fn use_for_effect(this: *mut Self, node: *mut Node) -> *mut Node {
        let merge = TFGraph::new_node_operator_node(
            &raw mut (*this).graph,
            CommonOperatorBuilder::merge(&raw mut (*this).common, 1),
            Self::start(this),
        );
        TFGraph::new_node_node_operator_node(
            &raw mut (*this).graph,
            CommonOperatorBuilder::effect_phi(&raw mut (*this).common, 1),
            node,
            merge,
        )
    }

    #[inline]
    pub unsafe fn check_effect_input(this: *mut Self, effect: *mut Node, use_: *mut Node) {
        let _cmp = cmp_eq_impl_ptr_2::<Node>(effect, NodeProperties::get_effect_input(use_, 0));
        rt::check!(_cmp, v8_fatal, c"effect == NodeProperties::GetEffectInput(use)");
    }

    #[inline]
    pub unsafe fn check_number_constant(this: *mut Self, expected: f64, result: *mut Node) {
        let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::NumberConstant, Node::opcode(result));
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kNumberConstant == result->opcode()");
        let _cmp = cmp_eq_impl_f64(expected, *op_parameter::<f64, OpEqualToF64, OpHashF64>(Node::op(result)));
        rt::check!(_cmp, v8_fatal, c"expected == OpParameter<double>(result->op())");
    }

    #[inline]
    pub unsafe fn check_nan(this: *mut Self, result: *mut Node) {
        let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::NumberConstant, Node::opcode(result));
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kNumberConstant == result->opcode()");
        let value = *op_parameter::<f64, OpEqualToF64, OpHashF64>(Node::op(result));
        check!(isnan_f64(value), c"std::isnan(value)");
    }

    #[inline]
    pub unsafe fn check_handle(this: *mut Self, expected: DirectHandle<HeapObject>, result: *mut Node) {
        let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::HeapConstant, Node::opcode(result));
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kHeapConstant == result->opcode()");
        let value = DirectHandle::<HeapObject>::from_handle(heap_constant_of(Node::op(result)));
        let _cmp = cmp_eq_impl_heap_object_heap_object(expected.deref_heap_object(), value.deref_heap_object());
        rt::check!(_cmp, v8_fatal, c"*expected == *value");
    }
}

impl rt::Destroy for JSTypedLoweringTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSTypedLoweringTester) { JSTypedLoweringTester::destroy(this) }
}

pub static STRING_TYPES: rt::Global<[Type; 2]> = rt::Global::zeroed();

pub unsafe fn start_string_types() { *STRING_TYPES.p() = [Type::internalized_string(), Type::string()]; }

pub static INT32_TYPES: rt::Global<[Type; 7]> = rt::Global::zeroed();

pub unsafe fn start_int32_types() {
    *INT32_TYPES.p() = [
        Type::unsigned_small(),
        Type::negative32(),
        Type::unsigned31(),
        Type::signed_small(),
        Type::signed32(),
        Type::unsigned32(),
        Type::integral32(),
    ];
}

pub static NUMBER_TYPES: rt::Global<[Type; 12]> = rt::Global::zeroed();

pub unsafe fn start_number_types() {
    *NUMBER_TYPES.p() = [
        Type::unsigned_small(),
        Type::negative32(),
        Type::unsigned31(),
        Type::signed_small(),
        Type::signed32(),
        Type::unsigned32(),
        Type::integral32(),
        Type::minus_zero(),
        Type::nan(),
        Type::ordered_number(),
        Type::plain_number(),
        Type::number(),
    ];
}

pub unsafe fn i32_type(is_signed: bool) -> Type { if is_signed { Type::signed32() } else { Type::unsigned32() } }

pub unsafe fn number_to_i32(is_signed: bool) -> IrOpcodeValue {
    if is_signed { IrOpcodeValue::NumberToInt32 } else { IrOpcodeValue::NumberToUint32 }
}

pub unsafe fn feedback_source_with_one_binary_slot_js_typed_lowering_tester(
    r: *mut JSTypedLoweringTester,
) -> FeedbackSource {
    rt::local!(
        v = FeedbackSource::construct(
            FeedbackVector::new_with_one_binary_slot_for_testing(
                JSTypedLoweringTester::main_zone(r),
                JSTypedLoweringTester::main_isolate(r)
            ),
            FeedbackSlot::with_id(0)
        )
    );
    *v
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestStringBinopsTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSTypedLoweringTesterTestStringBinopsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = JSTypedLoweringTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>), 0));
        let mut i: usize = 0;
        while i < rt::len(STRING_TYPES.p()) {
            let p0 = JSTypedLoweringTester::parameter(r, *(STRING_TYPES.p() as *mut Type).add(i), 0);
            let mut j: usize = 0;
            while j < rt::len(STRING_TYPES.p()) {
                let p1 = JSTypedLoweringTester::parameter(r, *(STRING_TYPES.p() as *mut Type).add(j), 1);
                let add = JSTypedLoweringTester::binop(
                    r,
                    JSOperatorBuilder::add(
                        &raw mut (*r).javascript,
                        &feedback_source_with_one_binary_slot_js_typed_lowering_tester(r),
                    ),
                    p0,
                    p1,
                );
                let r_2 = JSTypedLoweringTester::reduce(r, add);
                JSTypedLoweringTester::check_binop(r, IrOpcodeValue::StringConcat, r_2);
                let _cmp = cmp_eq_impl_ptr_2::<Node>(p0, Node::input_at(r_2, 1));
                rt::check!(_cmp, v8_fatal, c"p0 == r->InputAt(1)");
                let _cmp = cmp_eq_impl_ptr_2::<Node>(p1, Node::input_at(r_2, 2));
                rt::check!(_cmp, v8_fatal, c"p1 == r->InputAt(2)");
                j += 1;
            }
            i += 1;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_STRING_BINOPS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_string_binops_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_STRING_BINOPS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTesterTestStringBinopsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StringBinops".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                688,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                688,
            ),
            UniquePtrJSTypedLoweringTesterTestStringBinopsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTesterTestStringBinopsTest>>(TestFactoryImplVtable::<JSTypedLoweringTesterTestStringBinopsTest>::new_js_typed_lowering_tester_test_string_binops_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTestStringBinopsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TESTER_TEST_STRING_BINOPS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestStringBinopsTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestStringBinopsTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestStringBinopsTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestStringBinopsTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestStringBinopsTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestStringBinopsTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestStringBinopsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_STRING_BINOPS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestStringBinopsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTestStringBinopsTestVtable {
        destroy: JSTypedLoweringTesterTestStringBinopsTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTestStringBinopsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTesterTestStringBinopsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestAddNumber1Test {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSTypedLoweringTesterTestAddNumber1Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = JSTypedLoweringTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>), 0));
        let mut i: usize = 0;
        while i < rt::len(NUMBER_TYPES.p()) {
            let p0 = JSTypedLoweringTester::parameter(r, *(NUMBER_TYPES.p() as *mut Type).add(i), 0);
            let p1 = JSTypedLoweringTester::parameter(r, *(NUMBER_TYPES.p() as *mut Type).add(i), 1);
            let add = JSTypedLoweringTester::binop(
                r,
                JSOperatorBuilder::add(
                    &raw mut (*r).javascript,
                    &feedback_source_with_one_binary_slot_js_typed_lowering_tester(r),
                ),
                p0,
                p1,
            );
            let r_2 = JSTypedLoweringTester::reduce(r, add);
            JSTypedLoweringTester::check_binop(r, IrOpcodeValue::NumberAdd, r_2);
            let _cmp = cmp_eq_impl_ptr_2::<Node>(p0, Node::input_at(r_2, 0));
            rt::check!(_cmp, v8_fatal, c"p0 == r->InputAt(0)");
            let _cmp = cmp_eq_impl_ptr_2::<Node>(p1, Node::input_at(r_2, 1));
            rt::check!(_cmp, v8_fatal, c"p1 == r->InputAt(1)");
            i += 1;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_ADD_NUMBER1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_add_number1_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_ADD_NUMBER1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTesterTestAddNumber1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AddNumber1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                708,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                708,
            ),
            UniquePtrJSTypedLoweringTesterTestAddNumber1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTesterTestAddNumber1Test>>(TestFactoryImplVtable::<JSTypedLoweringTesterTestAddNumber1Test>::new_js_typed_lowering_tester_test_add_number1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTestAddNumber1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TESTER_TEST_ADD_NUMBER1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestAddNumber1TestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestAddNumber1Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestAddNumber1Test),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestAddNumber1Test),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestAddNumber1Test),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestAddNumber1Test),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestAddNumber1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_ADD_NUMBER1_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestAddNumber1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTestAddNumber1TestVtable {
        destroy: JSTypedLoweringTesterTestAddNumber1Test::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTestAddNumber1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTesterTestAddNumber1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestNumberBinopsTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSTypedLoweringTesterTestNumberBinopsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = JSTypedLoweringTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>), 0));
        let feedback_source = feedback_source_with_one_binary_slot_js_typed_lowering_tester(r);
        let mut ops: [*const Operator; 10] = [
            JSOperatorBuilder::add(&raw mut (*r).javascript, &raw const feedback_source),
            SimplifiedOperatorBuilder::number_add(&raw mut (*r).simplified),
            JSOperatorBuilder::subtract(&raw mut (*r).javascript, &raw const feedback_source),
            SimplifiedOperatorBuilder::number_subtract(&raw mut (*r).simplified),
            JSOperatorBuilder::multiply(&raw mut (*r).javascript, &raw const feedback_source),
            SimplifiedOperatorBuilder::number_multiply(&raw mut (*r).simplified),
            JSOperatorBuilder::divide(&raw mut (*r).javascript, &raw const feedback_source),
            SimplifiedOperatorBuilder::number_divide(&raw mut (*r).simplified),
            JSOperatorBuilder::modulus(&raw mut (*r).javascript, &raw const feedback_source),
            SimplifiedOperatorBuilder::number_modulus(&raw mut (*r).simplified),
        ];
        let mut i: usize = 0;
        while i < rt::len(NUMBER_TYPES.p()) {
            let p0 = JSTypedLoweringTester::parameter(r, *(NUMBER_TYPES.p() as *mut Type).add(i), 0);
            let mut j: usize = 0;
            while j < rt::len(NUMBER_TYPES.p()) {
                let p1 = JSTypedLoweringTester::parameter(r, *(NUMBER_TYPES.p() as *mut Type).add(j), 1);
                let mut k: usize = 0;
                while k < arraysize!(ops) {
                    let add = JSTypedLoweringTester::binop(r, *(&raw mut ops as *mut *const Operator).add(k), p0, p1);
                    let r_2 = JSTypedLoweringTester::reduce(r, add);
                    JSTypedLoweringTester::check_binop_operator(
                        r,
                        *(&raw mut ops as *mut *const Operator).add(k + 1),
                        r_2,
                    );
                    let _cmp = cmp_eq_impl_ptr_2::<Node>(p0, Node::input_at(r_2, 0));
                    rt::check!(_cmp, v8_fatal, c"p0 == r->InputAt(0)");
                    let _cmp = cmp_eq_impl_ptr_2::<Node>(p1, Node::input_at(r_2, 1));
                    rt::check!(_cmp, v8_fatal, c"p1 == r->InputAt(1)");
                    k += 2;
                }
                j += 1;
            }
            i += 1;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_NUMBER_BINOPS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_number_binops_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_NUMBER_BINOPS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTesterTestNumberBinopsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NumberBinops".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                723,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                723,
            ),
            UniquePtrJSTypedLoweringTesterTestNumberBinopsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTesterTestNumberBinopsTest>>(TestFactoryImplVtable::<JSTypedLoweringTesterTestNumberBinopsTest>::new_js_typed_lowering_tester_test_number_binops_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTestNumberBinopsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TESTER_TEST_NUMBER_BINOPS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestNumberBinopsTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestNumberBinopsTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestNumberBinopsTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestNumberBinopsTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestNumberBinopsTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestNumberBinopsTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestNumberBinopsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_NUMBER_BINOPS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestNumberBinopsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTestNumberBinopsTestVtable {
        destroy: JSTypedLoweringTesterTestNumberBinopsTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTestNumberBinopsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTesterTestNumberBinopsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn check_to_i32(old_input: *mut Node, new_input: *mut Node, is_signed: bool) {
    let old_type = NodeProperties::get_type(old_input);
    let new_type = NodeProperties::get_type(new_input);
    let expected_type = i32_type(is_signed);
    check!(Type::is(&raw const new_type, expected_type), c"new_type.Is(expected_type)");
    if Type::is(&raw const old_type, expected_type) {
        let _cmp = cmp_eq_impl_ptr_2::<Node>(old_input, new_input);
        rt::check!(_cmp, v8_fatal, c"old_input == new_input");
    } else if matches!(Node::opcode(new_input), IrOpcodeValue::NumberConstant) {
        let v = *op_parameter::<f64, OpEqualToF64, OpHashF64>(Node::op(new_input));
        let e = if is_signed { fast_d2_i(v) as u32 } else { fast_d2_ui(v) } as f64;
        let _cmp = cmp_eq_impl_f64(e, v);
        rt::check!(_cmp, v8_fatal, c"e == v");
    }
}

/// A helper class for testing lowering of bitwise shift operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSBitwiseShiftTypedLoweringTester {
    pub base: JSTypedLoweringTester,
    pub ops: [*const Operator; JSBitwiseShiftTypedLoweringTester::NUMBER_OPS as usize],
    pub signedness: [bool; JSBitwiseShiftTypedLoweringTester::NUMBER_OPS as usize],
}

impl JSBitwiseShiftTypedLoweringTester {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTypedLoweringTester::destroy(this as *mut JSTypedLoweringTester); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        JSTypedLoweringTester::construct(this as *mut JSTypedLoweringTester, isolate, zone, 0);
        let mut i: i32 = 0;
        let feedback_source =
            feedback_source_with_one_binary_slot_js_typed_lowering_tester(this as *mut JSTypedLoweringTester);
        Self::set(
            this,
            i,
            JSOperatorBuilder::shift_left(&raw mut (*this).base.javascript, &raw const feedback_source),
            true,
        );
        i = i.wrapping_add(1);
        Self::set(this, i, SimplifiedOperatorBuilder::number_shift_left(&raw mut (*this).base.simplified), false);
        i = i.wrapping_add(1);
        Self::set(
            this,
            i,
            JSOperatorBuilder::shift_right(&raw mut (*this).base.javascript, &raw const feedback_source),
            true,
        );
        i = i.wrapping_add(1);
        Self::set(this, i, SimplifiedOperatorBuilder::number_shift_right(&raw mut (*this).base.simplified), false);
        i = i.wrapping_add(1);
        Self::set(
            this,
            i,
            JSOperatorBuilder::shift_right_logical(&raw mut (*this).base.javascript, &raw const feedback_source),
            false,
        );
        i = i.wrapping_add(1);
        Self::set(
            this,
            i,
            SimplifiedOperatorBuilder::number_shift_right_logical(&raw mut (*this).base.simplified),
            false,
        );
        i = i.wrapping_add(1);
    }

    pub const NUMBER_OPS: i32 = 6;

    #[inline]
    pub unsafe fn set(this: *mut Self, idx: i32, op: *const Operator, s: bool) {
        *(&raw mut (*this).ops as *mut *const Operator).offset(idx as isize) = op;
        *(&raw mut (*this).signedness as *mut bool).offset(idx as isize) = s;
    }
}

impl rt::Destroy for JSBitwiseShiftTypedLoweringTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSBitwiseShiftTypedLoweringTester) { JSBitwiseShiftTypedLoweringTester::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestInt32BitwiseShiftsTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSTypedLoweringTesterTestInt32BitwiseShiftsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = JSBitwiseShiftTypedLoweringTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>)));
        let mut types: [Type; 14] = [
            Type::signed_small(),
            Type::unsigned_small(),
            Type::negative32(),
            Type::unsigned31(),
            Type::unsigned32(),
            Type::signed32(),
            Type::minus_zero(),
            Type::nan(),
            Type::undefined(),
            Type::null(),
            Type::boolean(),
            Type::number(),
            Type::plain_number(),
            Type::string(),
        ];
        let mut i: usize = 0;
        while i < arraysize!(types) {
            let p0 = JSTypedLoweringTester::parameter(
                r as *mut JSTypedLoweringTester,
                *(&raw mut types as *mut Type).add(i),
                0,
            );
            let mut j: usize = 0;
            while j < arraysize!(types) {
                let p1 = JSTypedLoweringTester::parameter(
                    r as *mut JSTypedLoweringTester,
                    *(&raw mut types as *mut Type).add(j),
                    1,
                );
                let mut k: i32 = 0;
                while k < JSBitwiseShiftTypedLoweringTester::NUMBER_OPS {
                    let add = JSTypedLoweringTester::binop(
                        r as *mut JSTypedLoweringTester,
                        *(&raw mut (*r).ops as *mut *const Operator).offset(k as isize),
                        p0,
                        p1,
                    );
                    let r_2 = JSTypedLoweringTester::reduce(r as *mut JSTypedLoweringTester, add);
                    JSTypedLoweringTester::check_binop_operator(
                        r as *mut JSTypedLoweringTester,
                        *(&raw mut (*r).ops as *mut *const Operator).offset((k + 1) as isize),
                        r_2,
                    );
                    let r0 = Node::input_at(r_2, 0);
                    let r1 = Node::input_at(r_2, 1);
                    check_to_i32(p0, r0, *(&raw mut (*r).signedness as *mut bool).offset(k as isize));
                    check_to_i32(p1, r1, false);
                    k += 2;
                }
                j += 1;
            }
            i += 1;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_INT32_BITWISE_SHIFTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_int32_bitwise_shifts_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_INT32_BITWISE_SHIFTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTesterTestInt32BitwiseShiftsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Int32BitwiseShifts".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                791,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                791,
            ),
            UniquePtrJSTypedLoweringTesterTestInt32BitwiseShiftsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTesterTestInt32BitwiseShiftsTest>>(TestFactoryImplVtable::<JSTypedLoweringTesterTestInt32BitwiseShiftsTest>::new_js_typed_lowering_tester_test_int32_bitwise_shifts_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTestInt32BitwiseShiftsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TESTER_TEST_INT32_BITWISE_SHIFTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestInt32BitwiseShiftsTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestInt32BitwiseShiftsTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestInt32BitwiseShiftsTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestInt32BitwiseShiftsTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestInt32BitwiseShiftsTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestInt32BitwiseShiftsTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestInt32BitwiseShiftsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_INT32_BITWISE_SHIFTS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestInt32BitwiseShiftsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTestInt32BitwiseShiftsTestVtable {
        destroy: JSTypedLoweringTesterTestInt32BitwiseShiftsTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTestInt32BitwiseShiftsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTesterTestInt32BitwiseShiftsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// A helper class for testing lowering of bitwise operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSBitwiseTypedLoweringTester {
    pub base: JSTypedLoweringTester,
    pub ops: [*const Operator; JSBitwiseTypedLoweringTester::NUMBER_OPS as usize],
    pub signedness: [bool; JSBitwiseTypedLoweringTester::NUMBER_OPS as usize],
}

impl JSBitwiseTypedLoweringTester {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTypedLoweringTester::destroy(this as *mut JSTypedLoweringTester); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        JSTypedLoweringTester::construct(this as *mut JSTypedLoweringTester, isolate, zone, 0);
        let mut i: i32 = 0;
        let feedback_source =
            feedback_source_with_one_binary_slot_js_typed_lowering_tester(this as *mut JSTypedLoweringTester);
        Self::set(
            this,
            i,
            JSOperatorBuilder::bitwise_or(&raw mut (*this).base.javascript, &raw const feedback_source),
            true,
        );
        i = i.wrapping_add(1);
        Self::set(this, i, SimplifiedOperatorBuilder::number_bitwise_or(&raw mut (*this).base.simplified), true);
        i = i.wrapping_add(1);
        Self::set(
            this,
            i,
            JSOperatorBuilder::bitwise_xor(&raw mut (*this).base.javascript, &raw const feedback_source),
            true,
        );
        i = i.wrapping_add(1);
        Self::set(this, i, SimplifiedOperatorBuilder::number_bitwise_xor(&raw mut (*this).base.simplified), true);
        i = i.wrapping_add(1);
        Self::set(
            this,
            i,
            JSOperatorBuilder::bitwise_and(&raw mut (*this).base.javascript, &raw const feedback_source),
            true,
        );
        i = i.wrapping_add(1);
        Self::set(this, i, SimplifiedOperatorBuilder::number_bitwise_and(&raw mut (*this).base.simplified), true);
        i = i.wrapping_add(1);
    }

    pub const NUMBER_OPS: i32 = 6;

    #[inline]
    pub unsafe fn set(this: *mut Self, idx: i32, op: *const Operator, s: bool) {
        *(&raw mut (*this).ops as *mut *const Operator).offset(idx as isize) = op;
        *(&raw mut (*this).signedness as *mut bool).offset(idx as isize) = s;
    }
}

impl rt::Destroy for JSBitwiseTypedLoweringTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSBitwiseTypedLoweringTester) { JSBitwiseTypedLoweringTester::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestInt32BitwiseBinopsTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSTypedLoweringTesterTestInt32BitwiseBinopsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = JSBitwiseTypedLoweringTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>)));
        let mut types: [Type; 13] = [
            Type::signed_small(),
            Type::unsigned_small(),
            Type::unsigned32(),
            Type::signed32(),
            Type::minus_zero(),
            Type::nan(),
            Type::ordered_number(),
            Type::plain_number(),
            Type::undefined(),
            Type::null(),
            Type::boolean(),
            Type::number(),
            Type::string(),
        ];
        let mut i: usize = 0;
        while i < arraysize!(types) {
            let p0 = JSTypedLoweringTester::parameter(
                r as *mut JSTypedLoweringTester,
                *(&raw mut types as *mut Type).add(i),
                0,
            );
            let mut j: usize = 0;
            while j < arraysize!(types) {
                let p1 = JSTypedLoweringTester::parameter(
                    r as *mut JSTypedLoweringTester,
                    *(&raw mut types as *mut Type).add(j),
                    1,
                );
                let mut k: i32 = 0;
                while k < JSBitwiseTypedLoweringTester::NUMBER_OPS {
                    let add = JSTypedLoweringTester::binop(
                        r as *mut JSTypedLoweringTester,
                        *(&raw mut (*r).ops as *mut *const Operator).offset(k as isize),
                        p0,
                        p1,
                    );
                    let r_2 = JSTypedLoweringTester::reduce(r as *mut JSTypedLoweringTester, add);
                    JSTypedLoweringTester::check_binop_operator(
                        r as *mut JSTypedLoweringTester,
                        *(&raw mut (*r).ops as *mut *const Operator).offset((k + 1) as isize),
                        r_2,
                    );
                    check_to_i32(
                        p0,
                        Node::input_at(r_2, 0),
                        *(&raw mut (*r).signedness as *mut bool).offset(k as isize),
                    );
                    check_to_i32(
                        p1,
                        Node::input_at(r_2, 1),
                        *(&raw mut (*r).signedness as *mut bool).offset((k + 1) as isize),
                    );
                    k += 2;
                }
                j += 1;
            }
            i += 1;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_INT32_BITWISE_BINOPS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_int32_bitwise_binops_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_INT32_BITWISE_BINOPS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTesterTestInt32BitwiseBinopsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Int32BitwiseBinops".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                847,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                847,
            ),
            UniquePtrJSTypedLoweringTesterTestInt32BitwiseBinopsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTesterTestInt32BitwiseBinopsTest>>(TestFactoryImplVtable::<JSTypedLoweringTesterTestInt32BitwiseBinopsTest>::new_js_typed_lowering_tester_test_int32_bitwise_binops_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTestInt32BitwiseBinopsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TESTER_TEST_INT32_BITWISE_BINOPS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestInt32BitwiseBinopsTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestInt32BitwiseBinopsTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestInt32BitwiseBinopsTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestInt32BitwiseBinopsTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestInt32BitwiseBinopsTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestInt32BitwiseBinopsTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestInt32BitwiseBinopsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_INT32_BITWISE_BINOPS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestInt32BitwiseBinopsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTestInt32BitwiseBinopsTestVtable {
        destroy: JSTypedLoweringTesterTestInt32BitwiseBinopsTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTestInt32BitwiseBinopsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTesterTestInt32BitwiseBinopsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestJSToNumber1Test {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSTypedLoweringTesterTestJSToNumber1Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = JSTypedLoweringTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>), 0));
        let ton = JSOperatorBuilder::to_number(&raw mut (*r).javascript);
        let mut i: usize = 0;
        while i < rt::len(NUMBER_TYPES.p()) {
            // ToNumber(number)
            let r_2 = JSTypedLoweringTester::reduce_unop(r, ton, *(NUMBER_TYPES.p() as *mut Type).add(i));
            let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::Parameter, Node::opcode(r_2));
            rt::check!(_cmp, v8_fatal, c"IrOpcode::kParameter == r->opcode()");
            i += 1;
        }
        // ToNumber(undefined)
        JSTypedLoweringTester::check_nan(r, JSTypedLoweringTester::reduce_unop(r, ton, Type::undefined()));
        // ToNumber(null)
        JSTypedLoweringTester::check_number_constant(r, 0.0, JSTypedLoweringTester::reduce_unop(r, ton, Type::null()));
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_js_to_number1_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTesterTestJSToNumber1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSToNumber1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                876,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                876,
            ),
            UniquePtrJSTypedLoweringTesterTestJSToNumber1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTesterTestJSToNumber1Test>>(TestFactoryImplVtable::<JSTypedLoweringTesterTestJSToNumber1Test>::new_js_typed_lowering_tester_test_js_to_number1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTestJSToNumber1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestJSToNumber1TestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumber1Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumber1Test),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumber1Test),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumber1Test),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumber1Test),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumber1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER1_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestJSToNumber1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTestJSToNumber1TestVtable {
        destroy: JSTypedLoweringTesterTestJSToNumber1Test::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTestJSToNumber1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTesterTestJSToNumber1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestJSToNumberReplacementTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSTypedLoweringTesterTestJSToNumberReplacementTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = JSTypedLoweringTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>), 0));
        let mut types: [Type; 3] = [Type::null(), Type::undefined(), Type::number()];
        let mut i: usize = 0;
        while i < arraysize!(types) {
            let n = JSTypedLoweringTester::parameter(r, *(&raw mut types as *mut Type).add(i), 0);
            let c = TFGraph::new_node_node_node_node_15(
                &raw mut (*r).graph,
                JSOperatorBuilder::to_number(&raw mut (*r).javascript),
                n,
                JSTypedLoweringTester::context(r),
                JSTypedLoweringTester::empty_frame_state(r, JSTypedLoweringTester::context(r)),
                JSTypedLoweringTester::start(r),
                JSTypedLoweringTester::start(r),
            );
            let effect_use = JSTypedLoweringTester::use_for_effect(r, c);
            let add = TFGraph::new_node_node_operator_node(
                &raw mut (*r).graph,
                SimplifiedOperatorBuilder::reference_equal(&raw mut (*r).simplified),
                n,
                c,
            );
            JSTypedLoweringTester::check_effect_input(r, c, effect_use);
            let r_2 = JSTypedLoweringTester::reduce(r, c);
            if Type::is((&raw mut types as *mut Type).add(i), Type::number()) {
                let _cmp = cmp_eq_impl_ptr_2::<Node>(n, r_2);
                rt::check!(_cmp, v8_fatal, c"n == r");
            } else {
                let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::NumberConstant, Node::opcode(r_2));
                rt::check!(_cmp, v8_fatal, c"IrOpcode::kNumberConstant == r->opcode()");
            }
            let _cmp = cmp_eq_impl_ptr_2::<Node>(n, Node::input_at(add, 0));
            rt::check!(_cmp, v8_fatal, c"n == add->InputAt(0)");
            let _cmp = cmp_eq_impl_ptr_2::<Node>(r_2, Node::input_at(add, 1));
            rt::check!(_cmp, v8_fatal, c"r == add->InputAt(1)");
            JSTypedLoweringTester::check_effect_input(r, JSTypedLoweringTester::start(r), effect_use);
            i += 1;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER_REPLACEMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_js_to_number_replacement_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER_REPLACEMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTesterTestJSToNumberReplacementTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSToNumber_replacement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                896,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                896,
            ),
            UniquePtrJSTypedLoweringTesterTestJSToNumberReplacementTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTesterTestJSToNumberReplacementTest>>(TestFactoryImplVtable::<JSTypedLoweringTesterTestJSToNumberReplacementTest>::new_js_typed_lowering_tester_test_js_to_number_replacement_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTestJSToNumberReplacementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER_REPLACEMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestJSToNumberReplacementTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberReplacementTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberReplacementTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberReplacementTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberReplacementTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberReplacementTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberReplacementTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER_REPLACEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestJSToNumberReplacementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTestJSToNumberReplacementTestVtable {
        destroy: JSTypedLoweringTesterTestJSToNumberReplacementTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTestJSToNumberReplacementTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTesterTestJSToNumberReplacementTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestJSToNumberOfConstantTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSTypedLoweringTesterTestJSToNumberOfConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = JSTypedLoweringTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>), 0));
        let mut ops: [*const Operator; 3] = [
            CommonOperatorBuilder::number_constant(&raw mut (*r).common, 0.0),
            CommonOperatorBuilder::number_constant(&raw mut (*r).common, -1.0),
            CommonOperatorBuilder::number_constant(&raw mut (*r).common, 0.1),
        ];
        let mut i: usize = 0;
        while i < arraysize!(ops) {
            let n = TFGraph::new_node_2(&raw mut (*r).graph, *(&raw mut ops as *mut *const Operator).add(i));
            let convert = JSTypedLoweringTester::unop(r, JSOperatorBuilder::to_number(&raw mut (*r).javascript), n);
            let r_2 = JSTypedLoweringTester::reduce(r, convert);
            // Note that either outcome below is correct. It only depends on whether
            // the types of constants are eagerly computed or only computed by the
            // typing pass.
            if Type::is(&NodeProperties::get_type(n), Type::number()) {
                // If number constants are eagerly typed, then reduction should
                // remove the ToNumber.
                let _cmp = cmp_eq_impl_ptr_2::<Node>(n, r_2);
                rt::check!(_cmp, v8_fatal, c"n == r");
            } else {
                // Otherwise, type-based lowering should only look at the type, and
                // *not* try to constant fold.
                let _cmp = cmp_eq_impl_ptr_2::<Node>(convert, r_2);
                rt::check!(_cmp, v8_fatal, c"convert == r");
            }
            i += 1;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER_OF_CONSTANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_js_to_number_of_constant_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER_OF_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTesterTestJSToNumberOfConstantTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSToNumberOfConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                924,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                924,
            ),
            UniquePtrJSTypedLoweringTesterTestJSToNumberOfConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTesterTestJSToNumberOfConstantTest>>(TestFactoryImplVtable::<JSTypedLoweringTesterTestJSToNumberOfConstantTest>::new_js_typed_lowering_tester_test_js_to_number_of_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTestJSToNumberOfConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER_OF_CONSTANT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestJSToNumberOfConstantTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberOfConstantTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberOfConstantTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberOfConstantTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberOfConstantTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberOfConstantTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberOfConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER_OF_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestJSToNumberOfConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTestJSToNumberOfConstantTestVtable {
        destroy: JSTypedLoweringTesterTestJSToNumberOfConstantTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTestJSToNumberOfConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTesterTestJSToNumberOfConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = JSTypedLoweringTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>), 0));
        let mut others: [Type; 4] = [Type::undefined(), Type::null(), Type::boolean(), Type::string()];
        let mut i: usize = 0;
        while i < arraysize!(others) {
            let t = Type::union_(
                Type::number(),
                *(&raw mut others as *mut Type).add(i),
                JSTypedLoweringTester::main_zone(r),
            );
            let r_2 = JSTypedLoweringTester::reduce_unop(r, JSOperatorBuilder::to_number(&raw mut (*r).javascript), t);
            let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::PlainPrimitiveToNumber, Node::opcode(r_2));
            rt::check!(_cmp, v8_fatal, c"IrOpcode::kPlainPrimitiveToNumber == r->opcode()");
            i += 1;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER_OF_NUMBER_OR_OTHER_PRIMITIVE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_js_to_number_of_number_or_other_primitive_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER_OF_NUMBER_OR_OTHER_PRIMITIVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSToNumberOfNumberOrOtherPrimitive".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                950,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                950,
            ),
            UniquePtrJSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTest>>(TestFactoryImplVtable::<JSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTest>::new_js_typed_lowering_tester_test_js_to_number_of_number_or_other_primitive_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER_OF_NUMBER_OR_OTHER_PRIMITIVE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTest),
    pub setup: unsafe fn(
        *mut JSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER_OF_NUMBER_OR_OTHER_PRIMITIVE_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTestVtable {
        destroy: JSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestJSToString1Test {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSTypedLoweringTesterTestJSToString1Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = JSTypedLoweringTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>), 0));
        let mut i: usize = 0;
        while i < rt::len(STRING_TYPES.p()) {
            let r_2 = JSTypedLoweringTester::reduce_unop(
                r,
                JSOperatorBuilder::to_string(&raw mut (*r).javascript),
                *(STRING_TYPES.p() as *mut Type).add(i),
            );
            let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::Parameter, Node::opcode(r_2));
            rt::check!(_cmp, v8_fatal, c"IrOpcode::kParameter == r->opcode()");
            i += 1;
        }
        let op = JSOperatorBuilder::to_string(&raw mut (*r).javascript);
        // ToString(undefined) => "undefined"
        let r_2 = JSTypedLoweringTester::reduce_unop(r, op, Type::undefined());
        JSTypedLoweringTester::check_handle(
            r,
            DirectHandle::<HeapObject>::from_handle_internalized_string(FactoryBase::<Factory>::undefined_string(
                Isolate::factory((*r).isolate) as *mut FactoryBase<Factory>,
            )),
            r_2,
        );
        // ToString(null) => "null"
        let r_2 = JSTypedLoweringTester::reduce_unop(r, op, Type::null());
        JSTypedLoweringTester::check_handle(
            r,
            DirectHandle::<HeapObject>::from_handle_internalized_string(
                FactoryBase::<Factory>::null_string::<Isolate>(
                    Isolate::factory((*r).isolate) as *mut FactoryBase<Factory>
                ),
            ),
            r_2,
        );
        // ToString(boolean)
        let r_2 = JSTypedLoweringTester::reduce_unop(r, op, Type::boolean());
        let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::Select, Node::opcode(r_2));
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kSelect == r->opcode()");
        // ToString(number)
        let r_2 = JSTypedLoweringTester::reduce_unop(r, op, Type::number());
        let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::NumberToString, Node::opcode(r_2));
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kNumberToString == r->opcode()");
        // ToString(string)
        let r_2 = JSTypedLoweringTester::reduce_unop(r, op, Type::string());
        // No-op
        let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::Parameter, Node::opcode(r_2));
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kParameter == r->opcode()");
        // ToString(object)
        let r_2 = JSTypedLoweringTester::reduce_unop(r, op, Type::object());
        // No reduction.
        let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::JSToString, Node::opcode(r_2));
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kJSToString == r->opcode()");
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_JS_TO_STRING1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_js_to_string1_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_JS_TO_STRING1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTesterTestJSToString1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSToString1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                962,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                962,
            ),
            UniquePtrJSTypedLoweringTesterTestJSToString1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTesterTestJSToString1Test>>(TestFactoryImplVtable::<JSTypedLoweringTesterTestJSToString1Test>::new_js_typed_lowering_tester_test_js_to_string1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTestJSToString1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TESTER_TEST_JS_TO_STRING1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestJSToString1TestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestJSToString1Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestJSToString1Test),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestJSToString1Test),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestJSToString1Test),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestJSToString1Test),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestJSToString1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_JS_TO_STRING1_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestJSToString1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTestJSToString1TestVtable {
        destroy: JSTypedLoweringTesterTestJSToString1Test::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTestJSToString1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTesterTestJSToString1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestJSToStringReplacementTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSTypedLoweringTesterTestJSToStringReplacementTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = JSTypedLoweringTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>), 0));
        let mut types: [Type; 3] = [Type::null(), Type::undefined(), Type::string()];
        let mut i: usize = 0;
        while i < arraysize!(types) {
            let n = JSTypedLoweringTester::parameter(r, *(&raw mut types as *mut Type).add(i), 0);
            let c = TFGraph::new_node_node_node_node_15(
                &raw mut (*r).graph,
                JSOperatorBuilder::to_string(&raw mut (*r).javascript),
                n,
                JSTypedLoweringTester::context(r),
                JSTypedLoweringTester::empty_frame_state(r, JSTypedLoweringTester::context(r)),
                JSTypedLoweringTester::start(r),
                JSTypedLoweringTester::start(r),
            );
            let effect_use = JSTypedLoweringTester::use_for_effect(r, c);
            let add = TFGraph::new_node_node_operator_node(
                &raw mut (*r).graph,
                SimplifiedOperatorBuilder::reference_equal(&raw mut (*r).simplified),
                n,
                c,
            );
            JSTypedLoweringTester::check_effect_input(r, c, effect_use);
            let r_2 = JSTypedLoweringTester::reduce(r, c);
            if Type::is((&raw mut types as *mut Type).add(i), Type::string()) {
                let _cmp = cmp_eq_impl_ptr_2::<Node>(n, r_2);
                rt::check!(_cmp, v8_fatal, c"n == r");
            } else {
                let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::HeapConstant, Node::opcode(r_2));
                rt::check!(_cmp, v8_fatal, c"IrOpcode::kHeapConstant == r->opcode()");
            }
            let _cmp = cmp_eq_impl_ptr_2::<Node>(n, Node::input_at(add, 0));
            rt::check!(_cmp, v8_fatal, c"n == add->InputAt(0)");
            let _cmp = cmp_eq_impl_ptr_2::<Node>(r_2, Node::input_at(add, 1));
            rt::check!(_cmp, v8_fatal, c"r == add->InputAt(1)");
            JSTypedLoweringTester::check_effect_input(r, JSTypedLoweringTester::start(r), effect_use);
            i += 1;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_JS_TO_STRING_REPLACEMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_js_to_string_replacement_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_JS_TO_STRING_REPLACEMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTesterTestJSToStringReplacementTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSToString_replacement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1003,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1003,
            ),
            UniquePtrJSTypedLoweringTesterTestJSToStringReplacementTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTesterTestJSToStringReplacementTest>>(TestFactoryImplVtable::<JSTypedLoweringTesterTestJSToStringReplacementTest>::new_js_typed_lowering_tester_test_js_to_string_replacement_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTestJSToStringReplacementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TESTER_TEST_JS_TO_STRING_REPLACEMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestJSToStringReplacementTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestJSToStringReplacementTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestJSToStringReplacementTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestJSToStringReplacementTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestJSToStringReplacementTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestJSToStringReplacementTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestJSToStringReplacementTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_JS_TO_STRING_REPLACEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestJSToStringReplacementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTestJSToStringReplacementTestVtable {
        destroy: JSTypedLoweringTesterTestJSToStringReplacementTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTestJSToStringReplacementTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTesterTestJSToStringReplacementTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestStringComparisonTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSTypedLoweringTesterTestStringComparisonTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = JSTypedLoweringTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>), 0));
        let mut ops: [*const Operator; 8] = [
            JSOperatorBuilder::less_than(&raw mut (*r).javascript, CompareOperationHint::None),
            SimplifiedOperatorBuilder::string_less_than(&raw mut (*r).simplified),
            JSOperatorBuilder::less_than_or_equal(&raw mut (*r).javascript, CompareOperationHint::None),
            SimplifiedOperatorBuilder::string_less_than_or_equal(&raw mut (*r).simplified),
            JSOperatorBuilder::greater_than(&raw mut (*r).javascript, CompareOperationHint::None),
            SimplifiedOperatorBuilder::string_less_than(&raw mut (*r).simplified),
            JSOperatorBuilder::greater_than_or_equal(&raw mut (*r).javascript, CompareOperationHint::None),
            SimplifiedOperatorBuilder::string_less_than_or_equal(&raw mut (*r).simplified),
        ];
        let mut i: usize = 0;
        while i < rt::len(STRING_TYPES.p()) {
            let p0 = JSTypedLoweringTester::parameter(r, *(STRING_TYPES.p() as *mut Type).add(i), 0);
            let mut j: usize = 0;
            while j < rt::len(STRING_TYPES.p()) {
                let p1 = JSTypedLoweringTester::parameter(r, *(STRING_TYPES.p() as *mut Type).add(j), 1);
                let mut k: usize = 0;
                while k < arraysize!(ops) {
                    let cmp = JSTypedLoweringTester::binop(r, *(&raw mut ops as *mut *const Operator).add(k), p0, p1);
                    let r_2 = JSTypedLoweringTester::reduce(r, cmp);
                    JSTypedLoweringTester::check_binop_operator(
                        r,
                        *(&raw mut ops as *mut *const Operator).add(k + 1),
                        r_2,
                    );
                    if k >= 4 {
                        // GreaterThan and GreaterThanOrEqual commute the inputs
                        // and use the LessThan and LessThanOrEqual operators.
                        let _cmp = cmp_eq_impl_ptr_2::<Node>(p1, Node::input_at(r_2, 0));
                        rt::check!(_cmp, v8_fatal, c"p1 == r->InputAt(0)");
                        let _cmp = cmp_eq_impl_ptr_2::<Node>(p0, Node::input_at(r_2, 1));
                        rt::check!(_cmp, v8_fatal, c"p0 == r->InputAt(1)");
                    } else {
                        let _cmp = cmp_eq_impl_ptr_2::<Node>(p0, Node::input_at(r_2, 0));
                        rt::check!(_cmp, v8_fatal, c"p0 == r->InputAt(0)");
                        let _cmp = cmp_eq_impl_ptr_2::<Node>(p1, Node::input_at(r_2, 1));
                        rt::check!(_cmp, v8_fatal, c"p1 == r->InputAt(1)");
                    }
                    k += 2;
                }
                j += 1;
            }
            i += 1;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_STRING_COMPARISON_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_string_comparison_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_STRING_COMPARISON_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTesterTestStringComparisonTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StringComparison".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1031,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1031,
            ),
            UniquePtrJSTypedLoweringTesterTestStringComparisonTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTesterTestStringComparisonTest>>(TestFactoryImplVtable::<JSTypedLoweringTesterTestStringComparisonTest>::new_js_typed_lowering_tester_test_string_comparison_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTestStringComparisonTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TESTER_TEST_STRING_COMPARISON_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestStringComparisonTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestStringComparisonTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestStringComparisonTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestStringComparisonTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestStringComparisonTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestStringComparisonTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestStringComparisonTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_STRING_COMPARISON_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestStringComparisonTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTestStringComparisonTestVtable {
        destroy: JSTypedLoweringTesterTestStringComparisonTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTestStringComparisonTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTesterTestStringComparisonTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn check_is_converted_to_number(val: *mut Node, converted: *mut Node) {
    if Type::is(&NodeProperties::get_type(val), Type::number()) {
        let _cmp = cmp_eq_impl_ptr_2::<Node>(val, converted);
        rt::check!(_cmp, v8_fatal, c"val == converted");
    } else {
        if matches!(Node::opcode(converted), IrOpcodeValue::NumberConstant) {
            return;
        }
        check!(matches!(Node::opcode(converted), IrOpcodeValue::JSToNumber) || matches!(Node::opcode(converted), IrOpcodeValue::JSToNumberConvertBigInt), c"IrOpcode::kJSToNumber == converted->opcode() || IrOpcode::kJSToNumberConvertBigInt == converted->opcode()");
        let _cmp = cmp_eq_impl_ptr_2::<Node>(val, Node::input_at(converted, 0));
        rt::check!(_cmp, v8_fatal, c"val == converted->InputAt(0)");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestNumberComparisonTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSTypedLoweringTesterTestNumberComparisonTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = JSTypedLoweringTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>), 0));
        let mut ops: [*const Operator; 8] = [
            JSOperatorBuilder::less_than(&raw mut (*r).javascript, CompareOperationHint::None),
            SimplifiedOperatorBuilder::number_less_than(&raw mut (*r).simplified),
            JSOperatorBuilder::less_than_or_equal(&raw mut (*r).javascript, CompareOperationHint::None),
            SimplifiedOperatorBuilder::number_less_than_or_equal(&raw mut (*r).simplified),
            JSOperatorBuilder::greater_than(&raw mut (*r).javascript, CompareOperationHint::None),
            SimplifiedOperatorBuilder::number_less_than(&raw mut (*r).simplified),
            JSOperatorBuilder::greater_than_or_equal(&raw mut (*r).javascript, CompareOperationHint::None),
            SimplifiedOperatorBuilder::number_less_than_or_equal(&raw mut (*r).simplified),
        ];
        let p0 = JSTypedLoweringTester::parameter(r, Type::number(), 0);
        let p1 = JSTypedLoweringTester::parameter(r, Type::number(), 1);
        let mut k: usize = 0;
        while k < arraysize!(ops) {
            let cmp = JSTypedLoweringTester::binop(r, *(&raw mut ops as *mut *const Operator).add(k), p0, p1);
            let r_2 = JSTypedLoweringTester::reduce(r, cmp);
            JSTypedLoweringTester::check_binop_operator(r, *(&raw mut ops as *mut *const Operator).add(k + 1), r_2);
            if k >= 4 {
                // GreaterThan and GreaterThanOrEqual commute the inputs
                // and use the LessThan and LessThanOrEqual operators.
                check_is_converted_to_number(p1, Node::input_at(r_2, 0));
                check_is_converted_to_number(p0, Node::input_at(r_2, 1));
            } else {
                check_is_converted_to_number(p0, Node::input_at(r_2, 0));
                check_is_converted_to_number(p1, Node::input_at(r_2, 1));
            }
            k += 2;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_NUMBER_COMPARISON_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_number_comparison_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_NUMBER_COMPARISON_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTesterTestNumberComparisonTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NumberComparison".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1079,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1079,
            ),
            UniquePtrJSTypedLoweringTesterTestNumberComparisonTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTesterTestNumberComparisonTest>>(TestFactoryImplVtable::<JSTypedLoweringTesterTestNumberComparisonTest>::new_js_typed_lowering_tester_test_number_comparison_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTestNumberComparisonTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TESTER_TEST_NUMBER_COMPARISON_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestNumberComparisonTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestNumberComparisonTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestNumberComparisonTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestNumberComparisonTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestNumberComparisonTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestNumberComparisonTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestNumberComparisonTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_NUMBER_COMPARISON_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestNumberComparisonTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTestNumberComparisonTestVtable {
        destroy: JSTypedLoweringTesterTestNumberComparisonTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTestNumberComparisonTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTesterTestNumberComparisonTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestMixedComparison1Test {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSTypedLoweringTesterTestMixedComparison1Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = JSTypedLoweringTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>), 0));
        let mut types: [Type; 3] = [
            Type::number(),
            Type::string(),
            Type::union_(Type::number(), Type::string(), JSTypedLoweringTester::main_zone(r)),
        ];
        let mut i: usize = 0;
        while i < arraysize!(types) {
            let p0 = JSTypedLoweringTester::parameter(r, *(&raw mut types as *mut Type).add(i), 0);
            let mut j: usize = 0;
            while j < arraysize!(types) {
                let p1 = JSTypedLoweringTester::parameter(r, *(&raw mut types as *mut Type).add(j), 1);
                let less_than = JSOperatorBuilder::less_than(&raw mut (*r).javascript, CompareOperationHint::None);
                let cmp = JSTypedLoweringTester::binop(r, less_than, p0, p1);
                let r_2 = JSTypedLoweringTester::reduce(r, cmp);
                if Type::is((&raw mut types as *mut Type).add(i), Type::string())
                    && Type::is((&raw mut types as *mut Type).add(j), Type::string())
                {
                    JSTypedLoweringTester::check_binop_operator(
                        r,
                        SimplifiedOperatorBuilder::string_less_than(&raw mut (*r).simplified),
                        r_2,
                    );
                } else if (Type::is((&raw mut types as *mut Type).add(i), Type::number())
                    && Type::is((&raw mut types as *mut Type).add(j), Type::number()))
                    || (!Type::maybe((&raw mut types as *mut Type).add(i), Type::string())
                        || !Type::maybe((&raw mut types as *mut Type).add(j), Type::string()))
                {
                    JSTypedLoweringTester::check_binop_operator(
                        r,
                        SimplifiedOperatorBuilder::number_less_than(&raw mut (*r).simplified),
                        r_2,
                    );
                } else {
                    // No reduction of mixed types.
                    let _cmp = cmp_eq_impl_5::<Operator>(Node::op(r_2), less_than);
                    rt::check!(_cmp, v8_fatal, c"r->op() == less_than");
                }
                j += 1;
            }
            i += 1;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_MIXED_COMPARISON1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_mixed_comparison1_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_MIXED_COMPARISON1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTesterTestMixedComparison1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MixedComparison1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1112,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1112,
            ),
            UniquePtrJSTypedLoweringTesterTestMixedComparison1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTesterTestMixedComparison1Test>>(TestFactoryImplVtable::<JSTypedLoweringTesterTestMixedComparison1Test>::new_js_typed_lowering_tester_test_mixed_comparison1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTestMixedComparison1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TESTER_TEST_MIXED_COMPARISON1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestMixedComparison1TestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestMixedComparison1Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestMixedComparison1Test),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestMixedComparison1Test),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestMixedComparison1Test),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestMixedComparison1Test),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestMixedComparison1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_MIXED_COMPARISON1_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestMixedComparison1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTestMixedComparison1TestVtable {
        destroy: JSTypedLoweringTesterTestMixedComparison1Test::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTestMixedComparison1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTesterTestMixedComparison1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestRemoveToNumberEffectsTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSTypedLoweringTesterTestRemoveToNumberEffectsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = JSTypedLoweringTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>), 0));
        let feedback_source = feedback_source_with_one_binary_slot_js_typed_lowering_tester(r);
        let feedback = JSTypedLoweringTester::undefined_constant(r);
        let mut effect_use: *mut Node = std::ptr::null_mut::<Node>();
        let zero =
            TFGraph::new_node_2(&raw mut (*r).graph, CommonOperatorBuilder::number_constant(&raw mut (*r).common, 0.0));
        for i in 0..10i32 {
            let p0 = JSTypedLoweringTester::parameter(r, Type::number(), 0);
            let ton = JSTypedLoweringTester::unop(r, JSOperatorBuilder::to_number(&raw mut (*r).javascript), p0);
            let frame_state = JSTypedLoweringTester::empty_frame_state(r, JSTypedLoweringTester::context(r));
            effect_use = std::ptr::null_mut::<Node>();
            match i {
                0 => {
                    check_eq!(
                        1,
                        OperatorProperties::get_frame_state_input_count(JSOperatorBuilder::to_number(
                            &raw mut (*r).javascript
                        )),
                        c"1 == OperatorProperties::GetFrameStateInputCount( R.javascript.ToNumber())"
                    );
                    effect_use = TFGraph::new_node_node_node_node_15(
                        &raw mut (*r).graph,
                        JSOperatorBuilder::to_number(&raw mut (*r).javascript),
                        p0,
                        JSTypedLoweringTester::context(r),
                        frame_state,
                        ton,
                        JSTypedLoweringTester::start(r),
                    );
                }
                1 => {
                    check_eq!(
                        1,
                        OperatorProperties::get_frame_state_input_count(JSOperatorBuilder::to_number(
                            &raw mut (*r).javascript
                        )),
                        c"1 == OperatorProperties::GetFrameStateInputCount( R.javascript.ToNumber())"
                    );
                    effect_use = TFGraph::new_node_node_node_node_15(
                        &raw mut (*r).graph,
                        JSOperatorBuilder::to_number(&raw mut (*r).javascript),
                        ton,
                        JSTypedLoweringTester::context(r),
                        frame_state,
                        ton,
                        JSTypedLoweringTester::start(r),
                    );
                }
                2 => {
                    effect_use = TFGraph::new_node_node_operator_node(
                        &raw mut (*r).graph,
                        CommonOperatorBuilder::effect_phi(&raw mut (*r).common, 1),
                        ton,
                        JSTypedLoweringTester::start(r),
                    );
                }
                3 => {
                    effect_use = TFGraph::new_node_node_node_node_13(
                        &raw mut (*r).graph,
                        JSOperatorBuilder::add(&raw mut (*r).javascript, &raw const feedback_source),
                        ton,
                        ton,
                        feedback,
                        JSTypedLoweringTester::context(r),
                        frame_state,
                        ton,
                        JSTypedLoweringTester::start(r),
                    );
                }
                4 => {
                    effect_use = TFGraph::new_node_node_node_node_13(
                        &raw mut (*r).graph,
                        JSOperatorBuilder::add(&raw mut (*r).javascript, &raw const feedback_source),
                        p0,
                        p0,
                        feedback,
                        JSTypedLoweringTester::context(r),
                        frame_state,
                        ton,
                        JSTypedLoweringTester::start(r),
                    );
                }
                5 => {
                    effect_use = TFGraph::new_node_node_node_node_16(
                        &raw mut (*r).graph,
                        CommonOperatorBuilder::return_(&raw mut (*r).common, 1),
                        zero,
                        p0,
                        ton,
                        JSTypedLoweringTester::start(r),
                    );
                }
                6 => {
                    effect_use = TFGraph::new_node_node_node_node_16(
                        &raw mut (*r).graph,
                        CommonOperatorBuilder::return_(&raw mut (*r).common, 1),
                        zero,
                        ton,
                        ton,
                        JSTypedLoweringTester::start(r),
                    );
                }
                _ => {}
            }
            JSTypedLoweringTester::check_effect_input(r, JSTypedLoweringTester::start(r), ton);
            if !effect_use.is_null() {
                JSTypedLoweringTester::check_effect_input(r, ton, effect_use);
            }
            let r_2 = JSTypedLoweringTester::reduce(r, ton);
            let _cmp = cmp_eq_impl_ptr_2::<Node>(p0, r_2);
            rt::check!(_cmp, v8_fatal, c"p0 == r");
            check_ne_2!(JSTypedLoweringTester::start(r), r_2, c"R.start() != r");
            if !effect_use.is_null() {
                JSTypedLoweringTester::check_effect_input(r, JSTypedLoweringTester::start(r), effect_use);
                // Check that value uses of ToNumber() do not go to start().
                for j in 0..Operator::value_input_count(Node::op(effect_use)) {
                    check_ne_2!(
                        JSTypedLoweringTester::start(r),
                        Node::input_at(effect_use, j),
                        c"R.start() != effect_use->InputAt(j)"
                    );
                }
            }
        }
        // should have done all cases above.
        rt::check!(effect_use.is_null(), v8_fatal, c"!effect_use");
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_REMOVE_TO_NUMBER_EFFECTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_remove_to_number_effects_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_REMOVE_TO_NUMBER_EFFECTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTesterTestRemoveToNumberEffectsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RemoveToNumberEffects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1144,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1144,
            ),
            UniquePtrJSTypedLoweringTesterTestRemoveToNumberEffectsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTesterTestRemoveToNumberEffectsTest>>(TestFactoryImplVtable::<JSTypedLoweringTesterTestRemoveToNumberEffectsTest>::new_js_typed_lowering_tester_test_remove_to_number_effects_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTestRemoveToNumberEffectsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TESTER_TEST_REMOVE_TO_NUMBER_EFFECTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestRemoveToNumberEffectsTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestRemoveToNumberEffectsTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestRemoveToNumberEffectsTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestRemoveToNumberEffectsTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestRemoveToNumberEffectsTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestRemoveToNumberEffectsTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestRemoveToNumberEffectsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_REMOVE_TO_NUMBER_EFFECTS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestRemoveToNumberEffectsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTestRemoveToNumberEffectsTestVtable {
        destroy: JSTypedLoweringTesterTestRemoveToNumberEffectsTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTestRemoveToNumberEffectsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTesterTestRemoveToNumberEffectsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Helper class for testing the reduction of a single binop.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinopEffectsTester {
    pub r: JSTypedLoweringTester,
    pub p0: *mut Node,
    pub p1: *mut Node,
    pub binop: *mut Node,
    pub effect_use: *mut Node,
    pub result: *mut Node,
}

impl BinopEffectsTester {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTypedLoweringTester::destroy(&raw mut (*this).r); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        op: *const Operator,
        t0: Type,
        t1: Type,
    ) {
        JSTypedLoweringTester::construct(&raw mut (*this).r, isolate, zone, 0);
        (*this).p0 = JSTypedLoweringTester::parameter(&raw mut (*this).r, t0, 0);
        (*this).p1 = JSTypedLoweringTester::parameter(&raw mut (*this).r, t1, 1);
        (*this).binop = JSTypedLoweringTester::binop(&raw mut (*this).r, op, (*this).p0, (*this).p1);
        (*this).effect_use = TFGraph::new_node_node_operator_node(
            &raw mut (*this).r.graph,
            CommonOperatorBuilder::effect_phi(&raw mut (*this).r.common, 1),
            (*this).binop,
            JSTypedLoweringTester::start(&raw mut (*this).r),
        );
        // Effects should be ordered start -> binop -> effect_use
        JSTypedLoweringTester::check_effect_input(
            &raw mut (*this).r,
            JSTypedLoweringTester::start(&raw mut (*this).r),
            (*this).binop,
        );
        JSTypedLoweringTester::check_effect_input(&raw mut (*this).r, (*this).binop, (*this).effect_use);
        (*this).result = JSTypedLoweringTester::reduce(&raw mut (*this).r, (*this).binop);
    }

    #[inline]
    pub unsafe fn check_effects_removed(this: *mut Self) {
        JSTypedLoweringTester::check_effect_input(
            &raw mut (*this).r,
            JSTypedLoweringTester::start(&raw mut (*this).r),
            (*this).effect_use,
        );
    }

    #[inline]
    pub unsafe fn check_converted_input(
        this: *mut Self,
        opcode: IrOpcodeValue,
        which: i32,
        effects: bool,
    ) -> *mut Node {
        Self::check_converted(this, opcode, Node::input_at((*this).result, which), effects)
    }

    #[inline]
    pub unsafe fn check_converted(this: *mut Self, opcode: IrOpcodeValue, node: *mut Node, effects: bool) -> *mut Node {
        let _cmp = cmp_eq_impl_ir_opcode_value(opcode, Node::opcode(node));
        rt::check!(_cmp, v8_fatal, c"opcode == node->opcode()");
        if effects {
            check_lt!(0, Operator::effect_input_count(Node::op(node)), c"0 < node->op()->EffectInputCount()");
        } else {
            check_eq!(0, Operator::effect_input_count(Node::op(node)), c"0 == node->op()->EffectInputCount()");
        }
        node
    }

    #[inline]
    pub unsafe fn check_no_op(this: *mut Self, which: i32) -> *mut Node {
        let _cmp = cmp_eq_impl_ptr_2::<Node>(
            if which == 0 { (*this).p0 } else { (*this).p1 },
            Node::input_at((*this).result, which),
        );
        rt::check!(_cmp, v8_fatal, c"which == 0 ? p0 : p1 == result->InputAt(which)");
        Node::input_at((*this).result, which)
    }
}

impl rt::Destroy for BinopEffectsTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut BinopEffectsTester) { BinopEffectsTester::destroy(this) }
}

/// Helper function for strict and non-strict equality reductions.
pub unsafe fn check_equality_reduction(
    r: *mut JSTypedLoweringTester,
    strict: bool,
    l: *mut Node,
    r_2: *mut Node,
    expected: IrOpcodeValue,
) {
    for j in 0..2i32 {
        let p0: *mut Node = if j == 0 { l } else { r_2 };
        let p1: *mut Node = if j == 1 { l } else { r_2 };
        let op: *const Operator = if strict {
            JSOperatorBuilder::strict_equal(&raw mut (*r).javascript, CompareOperationHint::None)
        } else {
            JSOperatorBuilder::equal(&raw mut (*r).javascript, CompareOperationHint::None)
        };
        let eq = JSTypedLoweringTester::binop(r, op, p0, p1);
        let reduced = JSTypedLoweringTester::reduce(r, eq);
        JSTypedLoweringTester::check_binop(r, expected, reduced);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestEqualityForNumbersTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSTypedLoweringTesterTestEqualityForNumbersTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = JSTypedLoweringTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>), 0));
        let mut simple_number_types: [Type; 5] =
            [Type::unsigned_small(), Type::signed_small(), Type::signed32(), Type::unsigned32(), Type::number()];
        let mut i: usize = 0;
        while i < arraysize!(simple_number_types) {
            let p0 = JSTypedLoweringTester::parameter(r, *(&raw mut simple_number_types as *mut Type).add(i), 0);
            let mut j: usize = 0;
            while j < arraysize!(simple_number_types) {
                let p1 = JSTypedLoweringTester::parameter(r, *(&raw mut simple_number_types as *mut Type).add(j), 1);
                check_equality_reduction(r, true, p0, p1, IrOpcodeValue::NumberEqual);
                check_equality_reduction(r, false, p0, p1, IrOpcodeValue::NumberEqual);
                j += 1;
            }
            i += 1;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_EQUALITY_FOR_NUMBERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_equality_for_numbers_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_EQUALITY_FOR_NUMBERS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTesterTestEqualityForNumbersTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EqualityForNumbers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1285,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1285,
            ),
            UniquePtrJSTypedLoweringTesterTestEqualityForNumbersTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTesterTestEqualityForNumbersTest>>(TestFactoryImplVtable::<JSTypedLoweringTesterTestEqualityForNumbersTest>::new_js_typed_lowering_tester_test_equality_for_numbers_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTestEqualityForNumbersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TESTER_TEST_EQUALITY_FOR_NUMBERS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestEqualityForNumbersTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestEqualityForNumbersTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestEqualityForNumbersTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestEqualityForNumbersTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestEqualityForNumbersTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestEqualityForNumbersTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestEqualityForNumbersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_EQUALITY_FOR_NUMBERS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestEqualityForNumbersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTestEqualityForNumbersTestVtable {
        destroy: JSTypedLoweringTesterTestEqualityForNumbersTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTestEqualityForNumbersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTesterTestEqualityForNumbersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = JSTypedLoweringTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>), 0));
        let mut types: [Type; 5] = [Type::undefined(), Type::null(), Type::boolean(), Type::object(), Type::receiver()];
        let p0 = JSTypedLoweringTester::parameter(r, Type::any(), 0);
        let mut i: usize = 0;
        while i < arraysize!(types) {
            let p1 = JSTypedLoweringTester::parameter(r, *(&raw mut types as *mut Type).add(i), 0);
            check_equality_reduction(r, true, p0, p1, IrOpcodeValue::ReferenceEqual);
            i += 1;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_STRICT_EQUALITY_FOR_REF_EQUAL_TYPES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_strict_equality_for_ref_equal_types_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_STRICT_EQUALITY_FOR_REF_EQUAL_TYPES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StrictEqualityForRefEqualTypes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1304,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1304,
            ),
            UniquePtrJSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTest>>(TestFactoryImplVtable::<JSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTest>::new_js_typed_lowering_tester_test_strict_equality_for_ref_equal_types_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TESTER_TEST_STRICT_EQUALITY_FOR_REF_EQUAL_TYPES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTest),
    pub setup: unsafe fn(
        *mut JSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_STRICT_EQUALITY_FOR_REF_EQUAL_TYPES_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTestVtable {
        destroy: JSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestStrictEqualityForUniqueTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSTypedLoweringTesterTestStrictEqualityForUniqueTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = JSTypedLoweringTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>), 0));
        let p0 = JSTypedLoweringTester::parameter(r, Type::unique(), 0);
        let p1 = JSTypedLoweringTester::parameter(r, Type::unique(), 0);
        check_equality_reduction(r, true, p0, p1, IrOpcodeValue::ReferenceEqual);
        check_equality_reduction(r, true, p1, p0, IrOpcodeValue::ReferenceEqual);
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_STRICT_EQUALITY_FOR_UNIQUE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_strict_equality_for_unique_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_STRICT_EQUALITY_FOR_UNIQUE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTesterTestStrictEqualityForUniqueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StrictEqualityForUnique".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1317,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1317,
            ),
            UniquePtrJSTypedLoweringTesterTestStrictEqualityForUniqueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTesterTestStrictEqualityForUniqueTest>>(TestFactoryImplVtable::<JSTypedLoweringTesterTestStrictEqualityForUniqueTest>::new_js_typed_lowering_tester_test_strict_equality_for_unique_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTestStrictEqualityForUniqueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TESTER_TEST_STRICT_EQUALITY_FOR_UNIQUE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestStrictEqualityForUniqueTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestStrictEqualityForUniqueTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestStrictEqualityForUniqueTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestStrictEqualityForUniqueTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestStrictEqualityForUniqueTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestStrictEqualityForUniqueTest),
    pub setup:
        unsafe fn(*mut JSTypedLoweringTesterTestStrictEqualityForUniqueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_STRICT_EQUALITY_FOR_UNIQUE_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestStrictEqualityForUniqueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTestStrictEqualityForUniqueTestVtable {
        destroy: JSTypedLoweringTesterTestStrictEqualityForUniqueTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTestStrictEqualityForUniqueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTesterTestStrictEqualityForUniqueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestStringEqualityTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSTypedLoweringTesterTestStringEqualityTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = JSTypedLoweringTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>), 0));
        let p0 = JSTypedLoweringTester::parameter(r, Type::string(), 0);
        let p1 = JSTypedLoweringTester::parameter(r, Type::string(), 0);
        check_equality_reduction(r, true, p0, p1, IrOpcodeValue::StringEqual);
        check_equality_reduction(r, false, p0, p1, IrOpcodeValue::StringEqual);
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_STRING_EQUALITY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_string_equality_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_STRING_EQUALITY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTesterTestStringEqualityTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StringEquality".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1326,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1326,
            ),
            UniquePtrJSTypedLoweringTesterTestStringEqualityTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTesterTestStringEqualityTest>>(TestFactoryImplVtable::<JSTypedLoweringTesterTestStringEqualityTest>::new_js_typed_lowering_tester_test_string_equality_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTestStringEqualityTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TESTER_TEST_STRING_EQUALITY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestStringEqualityTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestStringEqualityTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestStringEqualityTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestStringEqualityTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestStringEqualityTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestStringEqualityTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestStringEqualityTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_STRING_EQUALITY_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestStringEqualityTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTestStringEqualityTestVtable {
        destroy: JSTypedLoweringTesterTestStringEqualityTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTestStringEqualityTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTesterTestStringEqualityTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestRemovePureNumberBinopEffectsTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSTypedLoweringTesterTestRemovePureNumberBinopEffectsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = JSTypedLoweringTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>), 0));
        let binary_source = feedback_source_with_one_binary_slot_js_typed_lowering_tester(r);
        let mut ops: [*const Operator; 16] = [
            JSOperatorBuilder::equal(&raw mut (*r).javascript, CompareOperationHint::None),
            SimplifiedOperatorBuilder::number_equal(&raw mut (*r).simplified),
            JSOperatorBuilder::add(&raw mut (*r).javascript, &raw const binary_source),
            SimplifiedOperatorBuilder::number_add(&raw mut (*r).simplified),
            JSOperatorBuilder::subtract(&raw mut (*r).javascript, &raw const binary_source),
            SimplifiedOperatorBuilder::number_subtract(&raw mut (*r).simplified),
            JSOperatorBuilder::multiply(&raw mut (*r).javascript, &raw const binary_source),
            SimplifiedOperatorBuilder::number_multiply(&raw mut (*r).simplified),
            JSOperatorBuilder::divide(&raw mut (*r).javascript, &raw const binary_source),
            SimplifiedOperatorBuilder::number_divide(&raw mut (*r).simplified),
            JSOperatorBuilder::modulus(&raw mut (*r).javascript, &raw const binary_source),
            SimplifiedOperatorBuilder::number_modulus(&raw mut (*r).simplified),
            JSOperatorBuilder::less_than(&raw mut (*r).javascript, CompareOperationHint::None),
            SimplifiedOperatorBuilder::number_less_than(&raw mut (*r).simplified),
            JSOperatorBuilder::less_than_or_equal(&raw mut (*r).javascript, CompareOperationHint::None),
            SimplifiedOperatorBuilder::number_less_than_or_equal(&raw mut (*r).simplified),
        ];
        let mut j: usize = 0;
        while j < arraysize!(ops) {
            {
                rt::object!(
                    b =
                        BinopEffectsTester::construct(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                            ),
                            *(&raw mut ops as *mut *const Operator).add(j),
                            Type::number(),
                            Type::number()
                        )
                );
                let _cmp = cmp_eq_impl(
                    Operator::opcode(*(&raw mut ops as *mut *const Operator).add(j + 1)),
                    Operator::opcode(Node::op((*b).result)),
                );
                rt::check!(_cmp, v8_fatal, c"ops[j + 1]->opcode() == B.result->op()->opcode()");
                JSTypedLoweringTester::check_binop(&raw mut (*b).r, Node::opcode((*b).result), (*b).result);
                BinopEffectsTester::check_no_op(b, 0);
                BinopEffectsTester::check_no_op(b, 1);
                BinopEffectsTester::check_effects_removed(b);
            }
            j += 2;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_REMOVE_PURE_NUMBER_BINOP_EFFECTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_remove_pure_number_binop_effects_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_REMOVE_PURE_NUMBER_BINOP_EFFECTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTesterTestRemovePureNumberBinopEffectsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RemovePureNumberBinopEffects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1335,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1335,
            ),
            UniquePtrJSTypedLoweringTesterTestRemovePureNumberBinopEffectsTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<JSTypedLoweringTesterTestRemovePureNumberBinopEffectsTest>,
                >(TestFactoryImplVtable::<
                    JSTypedLoweringTesterTestRemovePureNumberBinopEffectsTest,
                >::new_js_typed_lowering_tester_test_remove_pure_number_binop_effects_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTestRemovePureNumberBinopEffectsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TESTER_TEST_REMOVE_PURE_NUMBER_BINOP_EFFECTS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestRemovePureNumberBinopEffectsTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestRemovePureNumberBinopEffectsTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestRemovePureNumberBinopEffectsTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestRemovePureNumberBinopEffectsTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestRemovePureNumberBinopEffectsTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestRemovePureNumberBinopEffectsTest),
    pub setup:
        unsafe fn(*mut JSTypedLoweringTesterTestRemovePureNumberBinopEffectsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_REMOVE_PURE_NUMBER_BINOP_EFFECTS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestRemovePureNumberBinopEffectsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTestRemovePureNumberBinopEffectsTestVtable {
        destroy: JSTypedLoweringTesterTestRemovePureNumberBinopEffectsTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTestRemovePureNumberBinopEffectsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTesterTestRemovePureNumberBinopEffectsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestInt32BinopEffectsTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSTypedLoweringTesterTestInt32BinopEffectsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = JSBitwiseTypedLoweringTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>)));
        let mut j: i32 = 0;
        while j < JSBitwiseTypedLoweringTester::NUMBER_OPS {
            {
                let signed_left = *(&raw mut (*r).signedness as *mut bool).offset(j as isize);
                let signed_right = *(&raw mut (*r).signedness as *mut bool).offset((j + 1) as isize);
                rt::object!(
                    b =
                        BinopEffectsTester::construct(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                            ),
                            *(&raw mut (*r).ops as *mut *const Operator).offset(j as isize),
                            i32_type(signed_left),
                            i32_type(signed_right)
                        )
                );
                let _cmp = cmp_eq_impl(
                    Operator::opcode(*(&raw mut (*r).ops as *mut *const Operator).offset((j + 1) as isize)),
                    Operator::opcode(Node::op((*b).result)),
                );
                rt::check!(_cmp, v8_fatal, c"R.ops[j + 1]->opcode() == B.result->op()->opcode()");
                JSTypedLoweringTester::check_binop(&raw mut (*b).r, Node::opcode((*b).result), (*b).result);
                BinopEffectsTester::check_no_op(b, 0);
                BinopEffectsTester::check_no_op(b, 1);
                BinopEffectsTester::check_effects_removed(b);
            }
            j += 2;
        }
        let mut j: i32 = 0;
        while j < JSBitwiseTypedLoweringTester::NUMBER_OPS {
            {
                let signed_left = *(&raw mut (*r).signedness as *mut bool).offset(j as isize);
                let signed_right = *(&raw mut (*r).signedness as *mut bool).offset((j + 1) as isize);
                rt::object!(
                    b =
                        BinopEffectsTester::construct(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                            ),
                            *(&raw mut (*r).ops as *mut *const Operator).offset(j as isize),
                            Type::number(),
                            Type::number()
                        )
                );
                let _cmp = cmp_eq_impl(
                    Operator::opcode(*(&raw mut (*r).ops as *mut *const Operator).offset((j + 1) as isize)),
                    Operator::opcode(Node::op((*b).result)),
                );
                rt::check!(_cmp, v8_fatal, c"R.ops[j + 1]->opcode() == B.result->op()->opcode()");
                JSTypedLoweringTester::check_binop(&raw mut (*b).r, Node::opcode((*b).result), (*b).result);
                BinopEffectsTester::check_converted_input(b, number_to_i32(signed_left), 0, false);
                BinopEffectsTester::check_converted_input(b, number_to_i32(signed_right), 1, false);
                BinopEffectsTester::check_effects_removed(b);
            }
            j += 2;
        }
        let mut j: i32 = 0;
        while j < JSBitwiseTypedLoweringTester::NUMBER_OPS {
            {
                let signed_left = *(&raw mut (*r).signedness as *mut bool).offset(j as isize);
                rt::object!(
                    b =
                        BinopEffectsTester::construct(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                            ),
                            *(&raw mut (*r).ops as *mut *const Operator).offset(j as isize),
                            Type::number(),
                            Type::boolean()
                        )
                );
                JSTypedLoweringTester::check_binop(&raw mut (*b).r, Node::opcode((*b).result), (*b).result);
                BinopEffectsTester::check_converted_input(b, number_to_i32(signed_left), 0, false);
                BinopEffectsTester::check_converted_input(b, IrOpcodeValue::PlainPrimitiveToNumber, 1, false);
                BinopEffectsTester::check_effects_removed(b);
            }
            j += 2;
        }
        let mut j: i32 = 0;
        while j < JSBitwiseTypedLoweringTester::NUMBER_OPS {
            {
                let signed_right = *(&raw mut (*r).signedness as *mut bool).offset((j + 1) as isize);
                rt::object!(
                    b =
                        BinopEffectsTester::construct(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                            ),
                            *(&raw mut (*r).ops as *mut *const Operator).offset(j as isize),
                            Type::boolean(),
                            Type::number()
                        )
                );
                JSTypedLoweringTester::check_binop(&raw mut (*b).r, Node::opcode((*b).result), (*b).result);
                BinopEffectsTester::check_converted_input(b, IrOpcodeValue::PlainPrimitiveToNumber, 0, false);
                BinopEffectsTester::check_converted_input(b, number_to_i32(signed_right), 1, false);
                BinopEffectsTester::check_effects_removed(b);
            }
            j += 2;
        }
        let mut j: i32 = 0;
        while j < JSBitwiseTypedLoweringTester::NUMBER_OPS {
            {
                rt::object!(
                    b =
                        BinopEffectsTester::construct(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                            ),
                            *(&raw mut (*r).ops as *mut *const Operator).offset(j as isize),
                            Type::boolean(),
                            Type::boolean()
                        )
                );
                JSTypedLoweringTester::check_binop(&raw mut (*b).r, Node::opcode((*b).result), (*b).result);
                BinopEffectsTester::check_converted_input(b, IrOpcodeValue::PlainPrimitiveToNumber, 0, false);
                BinopEffectsTester::check_converted_input(b, IrOpcodeValue::PlainPrimitiveToNumber, 1, false);
                BinopEffectsTester::check_effects_removed(b);
            }
            j += 2;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_INT32_BINOP_EFFECTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_int32_binop_effects_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_INT32_BINOP_EFFECTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTesterTestInt32BinopEffectsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Int32BinopEffects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1372,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1372,
            ),
            UniquePtrJSTypedLoweringTesterTestInt32BinopEffectsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTesterTestInt32BinopEffectsTest>>(TestFactoryImplVtable::<JSTypedLoweringTesterTestInt32BinopEffectsTest>::new_js_typed_lowering_tester_test_int32_binop_effects_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTestInt32BinopEffectsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TESTER_TEST_INT32_BINOP_EFFECTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestInt32BinopEffectsTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestInt32BinopEffectsTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestInt32BinopEffectsTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestInt32BinopEffectsTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestInt32BinopEffectsTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestInt32BinopEffectsTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestInt32BinopEffectsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_INT32_BINOP_EFFECTS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestInt32BinopEffectsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTestInt32BinopEffectsTestVtable {
        destroy: JSTypedLoweringTesterTestInt32BinopEffectsTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTestInt32BinopEffectsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTesterTestInt32BinopEffectsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestInt32AddNarrowingTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSTypedLoweringTesterTestInt32AddNarrowingTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::object!(r = JSBitwiseTypedLoweringTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>)));
            let mut o: i32 = 0;
            while o < JSBitwiseTypedLoweringTester::NUMBER_OPS {
                let mut i: usize = 0;
                while i < rt::len(INT32_TYPES.p()) {
                    let n0 = JSTypedLoweringTester::parameter(
                        r as *mut JSTypedLoweringTester,
                        *(INT32_TYPES.p() as *mut Type).add(i),
                        0,
                    );
                    let mut j: usize = 0;
                    while j < rt::len(INT32_TYPES.p()) {
                        let n1 = JSTypedLoweringTester::parameter(
                            r as *mut JSTypedLoweringTester,
                            *(INT32_TYPES.p() as *mut Type).add(j),
                            0,
                        );
                        let one = TFGraph::new_node_2(
                            &raw mut (*r).base.graph,
                            CommonOperatorBuilder::number_constant(&raw mut (*r).base.common, 1.0),
                        );
                        for l in 0..2i32 {
                            let add_node = JSTypedLoweringTester::binop(
                                r as *mut JSTypedLoweringTester,
                                SimplifiedOperatorBuilder::number_add(&raw mut (*r).base.simplified),
                                n0,
                                n1,
                            );
                            let or_node = JSTypedLoweringTester::binop(
                                r as *mut JSTypedLoweringTester,
                                *(&raw mut (*r).ops as *mut *const Operator).offset(o as isize),
                                if l != 0 { add_node } else { one },
                                if l != 0 { one } else { add_node },
                            );
                            let r_2 = JSTypedLoweringTester::reduce(r as *mut JSTypedLoweringTester, or_node);
                            let _cmp = cmp_eq_impl(
                                Operator::opcode(*(&raw mut (*r).ops as *mut *const Operator).offset((o + 1) as isize)),
                                Operator::opcode(Node::op(r_2)),
                            );
                            rt::check!(_cmp, v8_fatal, c"R.ops[o + 1]->opcode() == r->op()->opcode()");
                            let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::NumberAdd, Node::opcode(add_node));
                            rt::check!(_cmp, v8_fatal, c"IrOpcode::kNumberAdd == add_node->opcode()");
                        }
                        j += 1;
                    }
                    i += 1;
                }
                o += 2;
            }
        }
        {
            rt::object!(r = JSBitwiseShiftTypedLoweringTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>)));
            let mut o: i32 = 0;
            while o < JSBitwiseShiftTypedLoweringTester::NUMBER_OPS {
                let mut i: usize = 0;
                while i < rt::len(INT32_TYPES.p()) {
                    let n0 = JSTypedLoweringTester::parameter(
                        r as *mut JSTypedLoweringTester,
                        *(INT32_TYPES.p() as *mut Type).add(i),
                        0,
                    );
                    let mut j: usize = 0;
                    while j < rt::len(INT32_TYPES.p()) {
                        let n1 = JSTypedLoweringTester::parameter(
                            r as *mut JSTypedLoweringTester,
                            *(INT32_TYPES.p() as *mut Type).add(j),
                            0,
                        );
                        let one = TFGraph::new_node_2(
                            &raw mut (*r).base.graph,
                            CommonOperatorBuilder::number_constant(&raw mut (*r).base.common, 1.0),
                        );
                        for l in 0..2i32 {
                            let add_node = JSTypedLoweringTester::binop(
                                r as *mut JSTypedLoweringTester,
                                SimplifiedOperatorBuilder::number_add(&raw mut (*r).base.simplified),
                                n0,
                                n1,
                            );
                            let or_node = JSTypedLoweringTester::binop(
                                r as *mut JSTypedLoweringTester,
                                *(&raw mut (*r).ops as *mut *const Operator).offset(o as isize),
                                if l != 0 { add_node } else { one },
                                if l != 0 { one } else { add_node },
                            );
                            let r_2 = JSTypedLoweringTester::reduce(r as *mut JSTypedLoweringTester, or_node);
                            let _cmp = cmp_eq_impl(
                                Operator::opcode(*(&raw mut (*r).ops as *mut *const Operator).offset((o + 1) as isize)),
                                Operator::opcode(Node::op(r_2)),
                            );
                            rt::check!(_cmp, v8_fatal, c"R.ops[o + 1]->opcode() == r->op()->opcode()");
                            let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::NumberAdd, Node::opcode(add_node));
                            rt::check!(_cmp, v8_fatal, c"IrOpcode::kNumberAdd == add_node->opcode()");
                        }
                        j += 1;
                    }
                    i += 1;
                }
                o += 2;
            }
        }
        {
            rt::object!(r = JSBitwiseTypedLoweringTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>)));
            let mut o: i32 = 0;
            while o < JSBitwiseTypedLoweringTester::NUMBER_OPS {
                let n0 = JSTypedLoweringTester::parameter(
                    r as *mut JSTypedLoweringTester,
                    i32_type(*(&raw mut (*r).signedness as *mut bool).offset(o as isize)),
                    0,
                );
                let n1 = JSTypedLoweringTester::parameter(
                    r as *mut JSTypedLoweringTester,
                    i32_type(*(&raw mut (*r).signedness as *mut bool).offset((o + 1) as isize)),
                    0,
                );
                let one = TFGraph::new_node_2(
                    &raw mut (*r).base.graph,
                    CommonOperatorBuilder::number_constant(&raw mut (*r).base.common, 1.0),
                );
                let add_node = JSTypedLoweringTester::binop(
                    r as *mut JSTypedLoweringTester,
                    SimplifiedOperatorBuilder::number_add(&raw mut (*r).base.simplified),
                    n0,
                    n1,
                );
                let or_node = JSTypedLoweringTester::binop(
                    r as *mut JSTypedLoweringTester,
                    *(&raw mut (*r).ops as *mut *const Operator).offset(o as isize),
                    add_node,
                    one,
                );
                let other_use = JSTypedLoweringTester::binop(
                    r as *mut JSTypedLoweringTester,
                    SimplifiedOperatorBuilder::number_add(&raw mut (*r).base.simplified),
                    add_node,
                    one,
                );
                let r_2 = JSTypedLoweringTester::reduce(r as *mut JSTypedLoweringTester, or_node);
                let _cmp = cmp_eq_impl(
                    Operator::opcode(*(&raw mut (*r).ops as *mut *const Operator).offset((o + 1) as isize)),
                    Operator::opcode(Node::op(r_2)),
                );
                rt::check!(_cmp, v8_fatal, c"R.ops[o + 1]->opcode() == r->op()->opcode()");
                let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::NumberAdd, Node::opcode(add_node));
                rt::check!(_cmp, v8_fatal, c"IrOpcode::kNumberAdd == add_node->opcode()");
                // Conversion to int32 should be done.
                check_to_i32(
                    add_node,
                    Node::input_at(r_2, 0),
                    *(&raw mut (*r).signedness as *mut bool).offset(o as isize),
                );
                check_to_i32(
                    one,
                    Node::input_at(r_2, 1),
                    *(&raw mut (*r).signedness as *mut bool).offset((o + 1) as isize),
                );
                // The other use should also not be touched.
                let _cmp = cmp_eq_impl_ptr_2::<Node>(add_node, Node::input_at(other_use, 0));
                rt::check!(_cmp, v8_fatal, c"add_node == other_use->InputAt(0)");
                let _cmp = cmp_eq_impl_ptr_2::<Node>(one, Node::input_at(other_use, 1));
                rt::check!(_cmp, v8_fatal, c"one == other_use->InputAt(1)");
                o += 2;
            }
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_INT32_ADD_NARROWING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_int32_add_narrowing_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_INT32_ADD_NARROWING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTesterTestInt32AddNarrowingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Int32AddNarrowing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1441,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1441,
            ),
            UniquePtrJSTypedLoweringTesterTestInt32AddNarrowingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTesterTestInt32AddNarrowingTest>>(TestFactoryImplVtable::<JSTypedLoweringTesterTestInt32AddNarrowingTest>::new_js_typed_lowering_tester_test_int32_add_narrowing_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSTypedLoweringTesterTestInt32AddNarrowingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TESTER_TEST_INT32_ADD_NARROWING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestInt32AddNarrowingTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestInt32AddNarrowingTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestInt32AddNarrowingTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestInt32AddNarrowingTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestInt32AddNarrowingTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestInt32AddNarrowingTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestInt32AddNarrowingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_INT32_ADD_NARROWING_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestInt32AddNarrowingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTestInt32AddNarrowingTestVtable {
        destroy: JSTypedLoweringTesterTestInt32AddNarrowingTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTestInt32AddNarrowingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTesterTestInt32AddNarrowingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestInt32ComparisonsTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSTypedLoweringTesterTestInt32ComparisonsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = JSTypedLoweringTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>), 0));
        let mut ops: [TestBodyEntry; 4] = [
            TestBodyEntry {
                js_op: JSOperatorBuilder::less_than(&raw mut (*r).javascript, CompareOperationHint::None),
                num_op: SimplifiedOperatorBuilder::number_less_than(&raw mut (*r).simplified),
                commute: false,
            },
            TestBodyEntry {
                js_op: JSOperatorBuilder::less_than_or_equal(&raw mut (*r).javascript, CompareOperationHint::None),
                num_op: SimplifiedOperatorBuilder::number_less_than_or_equal(&raw mut (*r).simplified),
                commute: false,
            },
            TestBodyEntry {
                js_op: JSOperatorBuilder::greater_than(&raw mut (*r).javascript, CompareOperationHint::None),
                num_op: SimplifiedOperatorBuilder::number_less_than(&raw mut (*r).simplified),
                commute: true,
            },
            TestBodyEntry {
                js_op: JSOperatorBuilder::greater_than_or_equal(&raw mut (*r).javascript, CompareOperationHint::None),
                num_op: SimplifiedOperatorBuilder::number_less_than_or_equal(&raw mut (*r).simplified),
                commute: true,
            },
        ];
        let mut o: usize = 0;
        while o < arraysize!(ops) {
            let mut i: usize = 0;
            while i < rt::len(NUMBER_TYPES.p()) {
                let t0 = *(NUMBER_TYPES.p() as *mut Type).add(i);
                let p0 = JSTypedLoweringTester::parameter(r, t0, 0);
                let mut j: usize = 0;
                while j < rt::len(NUMBER_TYPES.p()) {
                    let t1 = *(NUMBER_TYPES.p() as *mut Type).add(j);
                    let p1 = JSTypedLoweringTester::parameter(r, t1, 1);
                    let cmp =
                        JSTypedLoweringTester::binop(r, (*(&raw mut ops as *mut TestBodyEntry).add(o)).js_op, p0, p1);
                    let r_2 = JSTypedLoweringTester::reduce(r, cmp);
                    JSTypedLoweringTester::check_binop_operator(
                        r,
                        (*(&raw mut ops as *mut TestBodyEntry).add(o)).num_op,
                        r_2,
                    );
                    if (*(&raw mut ops as *mut TestBodyEntry).add(o)).commute {
                        let _cmp = cmp_eq_impl_ptr_2::<Node>(p1, Node::input_at(r_2, 0));
                        rt::check!(_cmp, v8_fatal, c"p1 == r->InputAt(0)");
                        let _cmp = cmp_eq_impl_ptr_2::<Node>(p0, Node::input_at(r_2, 1));
                        rt::check!(_cmp, v8_fatal, c"p0 == r->InputAt(1)");
                    } else {
                        let _cmp = cmp_eq_impl_ptr_2::<Node>(p0, Node::input_at(r_2, 0));
                        rt::check!(_cmp, v8_fatal, c"p0 == r->InputAt(0)");
                        let _cmp = cmp_eq_impl_ptr_2::<Node>(p1, Node::input_at(r_2, 1));
                        rt::check!(_cmp, v8_fatal, c"p1 == r->InputAt(1)");
                    }
                    j += 1;
                }
                i += 1;
            }
            o += 1;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_INT32_COMPARISONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_int32_comparisons_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_INT32_COMPARISONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSTypedLoweringTesterTestInt32ComparisonsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSTypedLoweringTesterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Int32Comparisons".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1512,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".as_ptr(),
                1512,
            ),
            UniquePtrJSTypedLoweringTesterTestInt32ComparisonsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSTypedLoweringTesterTestInt32ComparisonsTest>>(TestFactoryImplVtable::<JSTypedLoweringTesterTestInt32ComparisonsTest>::new_js_typed_lowering_tester_test_int32_comparisons_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestBodyEntry {
    pub js_op: *const Operator,
    pub num_op: *const Operator,
    pub commute: bool,
}

impl JSTypedLoweringTesterTestInt32ComparisonsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_TYPED_LOWERING_TESTER_TEST_INT32_COMPARISONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestInt32ComparisonsTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestInt32ComparisonsTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestInt32ComparisonsTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestInt32ComparisonsTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestInt32ComparisonsTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestInt32ComparisonsTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestInt32ComparisonsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_INT32_COMPARISONS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestInt32ComparisonsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLoweringTesterTestInt32ComparisonsTestVtable {
        destroy: JSTypedLoweringTesterTestInt32ComparisonsTest::destroy,
        delete: |p0| unsafe {
            JSTypedLoweringTesterTestInt32ComparisonsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSTypedLoweringTesterTestInt32ComparisonsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
