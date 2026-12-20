// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/typer-unittest.cc

use crate::experimental::redline::commands::minimize_command::Call;
use crate::experimental::redline::core_::tunable;
use crate::lib::functional::{equal_to, function_3, function_68, greater, less, plus};
use crate::lib::math::isnan_f64;
use crate::lib::memory::{
    UniquePtrTyperTestManualOperationNumberMaxTest, UniquePtrTyperTestManualOperationNumberMinTest,
    UniquePtrTyperTestMonotonicityAddTest, UniquePtrTyperTestMonotonicityBitwiseAndTest,
    UniquePtrTyperTestMonotonicityBitwiseOrTest, UniquePtrTyperTestMonotonicityBitwiseXorTest,
    UniquePtrTyperTestMonotonicityDivideTest, UniquePtrTyperTestMonotonicityEqualTest,
    UniquePtrTyperTestMonotonicityGreaterThanOrEqualTest, UniquePtrTyperTestMonotonicityGreaterThanTest,
    UniquePtrTyperTestMonotonicityInstanceOfTest, UniquePtrTyperTestMonotonicityLessThanOrEqualTest,
    UniquePtrTyperTestMonotonicityLessThanTest, UniquePtrTyperTestMonotonicityModulusTest,
    UniquePtrTyperTestMonotonicityMultiplyTest, UniquePtrTyperTestMonotonicityNumberAddTest,
    UniquePtrTyperTestMonotonicityNumberAtan2Test, UniquePtrTyperTestMonotonicityNumberBitwiseAndTest,
    UniquePtrTyperTestMonotonicityNumberBitwiseOrTest, UniquePtrTyperTestMonotonicityNumberBitwiseXorTest,
    UniquePtrTyperTestMonotonicityNumberDivideTest, UniquePtrTyperTestMonotonicityNumberEqualTest,
    UniquePtrTyperTestMonotonicityNumberImulTest, UniquePtrTyperTestMonotonicityNumberLessThanOrEqualTest,
    UniquePtrTyperTestMonotonicityNumberLessThanTest, UniquePtrTyperTestMonotonicityNumberMaxTest,
    UniquePtrTyperTestMonotonicityNumberMinTest, UniquePtrTyperTestMonotonicityNumberModulusTest,
    UniquePtrTyperTestMonotonicityNumberMultiplyTest, UniquePtrTyperTestMonotonicityNumberPowTest,
    UniquePtrTyperTestMonotonicityNumberShiftLeftTest, UniquePtrTyperTestMonotonicityNumberShiftRightLogicalTest,
    UniquePtrTyperTestMonotonicityNumberShiftRightTest, UniquePtrTyperTestMonotonicityNumberSubtractTest,
    UniquePtrTyperTestMonotonicityObjectIsDetectableCallableTest, UniquePtrTyperTestMonotonicityObjectIsNaNTest,
    UniquePtrTyperTestMonotonicityObjectIsNonCallableTest, UniquePtrTyperTestMonotonicityObjectIsNumberTest,
    UniquePtrTyperTestMonotonicityObjectIsReceiverTest, UniquePtrTyperTestMonotonicityObjectIsSmiTest,
    UniquePtrTyperTestMonotonicityObjectIsStringTest, UniquePtrTyperTestMonotonicityObjectIsSymbolTest,
    UniquePtrTyperTestMonotonicityObjectIsUndetectableTest,
    UniquePtrTyperTestMonotonicityOperationIntegral32OrMinusZeroToBigIntTest,
    UniquePtrTyperTestMonotonicityOperationNumberAbsTest, UniquePtrTyperTestMonotonicityOperationNumberAcosTest,
    UniquePtrTyperTestMonotonicityOperationNumberAcoshTest, UniquePtrTyperTestMonotonicityOperationNumberAddTest,
    UniquePtrTyperTestMonotonicityOperationNumberAsinTest, UniquePtrTyperTestMonotonicityOperationNumberAsinhTest,
    UniquePtrTyperTestMonotonicityOperationNumberAtan2Test, UniquePtrTyperTestMonotonicityOperationNumberAtanTest,
    UniquePtrTyperTestMonotonicityOperationNumberAtanhTest,
    UniquePtrTyperTestMonotonicityOperationNumberBitwiseAndTest,
    UniquePtrTyperTestMonotonicityOperationNumberBitwiseOrTest,
    UniquePtrTyperTestMonotonicityOperationNumberBitwiseXorTest, UniquePtrTyperTestMonotonicityOperationNumberCbrtTest,
    UniquePtrTyperTestMonotonicityOperationNumberCeilTest, UniquePtrTyperTestMonotonicityOperationNumberClz32Test,
    UniquePtrTyperTestMonotonicityOperationNumberCosTest, UniquePtrTyperTestMonotonicityOperationNumberCoshTest,
    UniquePtrTyperTestMonotonicityOperationNumberDivideTest, UniquePtrTyperTestMonotonicityOperationNumberExpTest,
    UniquePtrTyperTestMonotonicityOperationNumberExpm1Test, UniquePtrTyperTestMonotonicityOperationNumberFloorTest,
    UniquePtrTyperTestMonotonicityOperationNumberFroundTest, UniquePtrTyperTestMonotonicityOperationNumberImulTest,
    UniquePtrTyperTestMonotonicityOperationNumberLog10Test, UniquePtrTyperTestMonotonicityOperationNumberLog1pTest,
    UniquePtrTyperTestMonotonicityOperationNumberLog2Test, UniquePtrTyperTestMonotonicityOperationNumberLogTest,
    UniquePtrTyperTestMonotonicityOperationNumberMaxTest, UniquePtrTyperTestMonotonicityOperationNumberMinTest,
    UniquePtrTyperTestMonotonicityOperationNumberModulusTest,
    UniquePtrTyperTestMonotonicityOperationNumberMultiplyTest, UniquePtrTyperTestMonotonicityOperationNumberPowTest,
    UniquePtrTyperTestMonotonicityOperationNumberRoundTest, UniquePtrTyperTestMonotonicityOperationNumberShiftLeftTest,
    UniquePtrTyperTestMonotonicityOperationNumberShiftRightLogicalTest,
    UniquePtrTyperTestMonotonicityOperationNumberShiftRightTest, UniquePtrTyperTestMonotonicityOperationNumberSignTest,
    UniquePtrTyperTestMonotonicityOperationNumberSilenceNaNTest, UniquePtrTyperTestMonotonicityOperationNumberSinTest,
    UniquePtrTyperTestMonotonicityOperationNumberSinhTest, UniquePtrTyperTestMonotonicityOperationNumberSqrtTest,
    UniquePtrTyperTestMonotonicityOperationNumberSubtractTest, UniquePtrTyperTestMonotonicityOperationNumberTanTest,
    UniquePtrTyperTestMonotonicityOperationNumberTanhTest, UniquePtrTyperTestMonotonicityOperationNumberToBooleanTest,
    UniquePtrTyperTestMonotonicityOperationNumberToInt32Test,
    UniquePtrTyperTestMonotonicityOperationNumberToStringTest,
    UniquePtrTyperTestMonotonicityOperationNumberToUint32Test,
    UniquePtrTyperTestMonotonicityOperationNumberToUint8ClampedTest,
    UniquePtrTyperTestMonotonicityOperationNumberTruncTest,
    UniquePtrTyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerAddTest,
    UniquePtrTyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerSubtractTest,
    UniquePtrTyperTestMonotonicityOperationSpeculativeNumberAddTest,
    UniquePtrTyperTestMonotonicityOperationSpeculativeNumberBitwiseAndTest,
    UniquePtrTyperTestMonotonicityOperationSpeculativeNumberBitwiseOrTest,
    UniquePtrTyperTestMonotonicityOperationSpeculativeNumberBitwiseXorTest,
    UniquePtrTyperTestMonotonicityOperationSpeculativeNumberDivideTest,
    UniquePtrTyperTestMonotonicityOperationSpeculativeNumberModulusTest,
    UniquePtrTyperTestMonotonicityOperationSpeculativeNumberMultiplyTest,
    UniquePtrTyperTestMonotonicityOperationSpeculativeNumberPowTest,
    UniquePtrTyperTestMonotonicityOperationSpeculativeNumberShiftLeftTest,
    UniquePtrTyperTestMonotonicityOperationSpeculativeNumberShiftRightLogicalTest,
    UniquePtrTyperTestMonotonicityOperationSpeculativeNumberShiftRightTest,
    UniquePtrTyperTestMonotonicityOperationSpeculativeNumberSubtractTest,
    UniquePtrTyperTestMonotonicityOperationSpeculativeSmallIntegerAddTest,
    UniquePtrTyperTestMonotonicityOperationSpeculativeSmallIntegerSubtractTest,
    UniquePtrTyperTestMonotonicityOrdinaryHasInstanceTest, UniquePtrTyperTestMonotonicityReferenceEqualTest,
    UniquePtrTyperTestMonotonicityShiftLeftTest, UniquePtrTyperTestMonotonicityShiftRightLogicalTest,
    UniquePtrTyperTestMonotonicityShiftRightTest, UniquePtrTyperTestMonotonicitySpeculativeAdditiveSafeIntegerAddTest,
    UniquePtrTyperTestMonotonicitySpeculativeAdditiveSafeIntegerSubtractTest,
    UniquePtrTyperTestMonotonicitySpeculativeNumberAddTest,
    UniquePtrTyperTestMonotonicitySpeculativeNumberBitwiseAndTest,
    UniquePtrTyperTestMonotonicitySpeculativeNumberBitwiseOrTest,
    UniquePtrTyperTestMonotonicitySpeculativeNumberBitwiseXorTest,
    UniquePtrTyperTestMonotonicitySpeculativeNumberDivideTest,
    UniquePtrTyperTestMonotonicitySpeculativeNumberEqualTest,
    UniquePtrTyperTestMonotonicitySpeculativeNumberLessThanOrEqualTest,
    UniquePtrTyperTestMonotonicitySpeculativeNumberLessThanTest,
    UniquePtrTyperTestMonotonicitySpeculativeNumberModulusTest,
    UniquePtrTyperTestMonotonicitySpeculativeNumberMultiplyTest,
    UniquePtrTyperTestMonotonicitySpeculativeNumberPowTest,
    UniquePtrTyperTestMonotonicitySpeculativeNumberShiftLeftTest,
    UniquePtrTyperTestMonotonicitySpeculativeNumberShiftRightLogicalTest,
    UniquePtrTyperTestMonotonicitySpeculativeNumberShiftRightTest,
    UniquePtrTyperTestMonotonicitySpeculativeNumberSubtractTest,
    UniquePtrTyperTestMonotonicitySpeculativeSmallIntegerAddTest,
    UniquePtrTyperTestMonotonicitySpeculativeSmallIntegerSubtractTest, UniquePtrTyperTestMonotonicityStrictEqualTest,
    UniquePtrTyperTestMonotonicityStringEqualTest, UniquePtrTyperTestMonotonicityStringLessThanOrEqualTest,
    UniquePtrTyperTestMonotonicityStringLessThanTest, UniquePtrTyperTestMonotonicitySubtractTest,
    UniquePtrTyperTestMonotonicityToBooleanTest, UniquePtrTyperTestMonotonicityToLengthTest,
    UniquePtrTyperTestMonotonicityToNameTest, UniquePtrTyperTestMonotonicityToNumberTest,
    UniquePtrTyperTestMonotonicityToObjectTest, UniquePtrTyperTestMonotonicityToStringTest,
    UniquePtrTyperTestMonotonicityTypeOfTest, UniquePtrTyperTestTypeJSAddTest, UniquePtrTyperTestTypeJSBitwiseAndTest,
    UniquePtrTyperTestTypeJSBitwiseOrTest, UniquePtrTyperTestTypeJSBitwiseXorTest, UniquePtrTyperTestTypeJSDivideTest,
    UniquePtrTyperTestTypeJSEqualTest, UniquePtrTyperTestTypeJSGreaterThanOrEqualTest,
    UniquePtrTyperTestTypeJSGreaterThanTest, UniquePtrTyperTestTypeJSLessThanOrEqualTest,
    UniquePtrTyperTestTypeJSLessThanTest, UniquePtrTyperTestTypeJSModulusTest, UniquePtrTyperTestTypeJSMultiplyTest,
    UniquePtrTyperTestTypeJSShiftLeftTest, UniquePtrTyperTestTypeJSShiftRightTest,
    UniquePtrTyperTestTypeJSStrictEqualTest, UniquePtrTyperTestTypeJSSubtractTest,
    UniquePtrTyperTestTypeNumberEqualTest, UniquePtrTyperTestTypeNumberLessThanOrEqualTest,
    UniquePtrTyperTestTypeNumberLessThanTest, UniquePtrTyperTestTypeSpeculativeNumberEqualTest,
    UniquePtrTyperTestTypeSpeculativeNumberLessThanOrEqualTest, UniquePtrTyperTestTypeSpeculativeNumberLessThanTest,
    allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::swap_ref;
use crate::lib::vector::{VectorF64Allocator, VectorNodePtrAllocator_2};
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::overflowing_math::divide_f64;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::common::globals::{MAX_INT, MIN_INT};
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::js_heap_broker::{CurrentHeapBrokerScope, JSHeapBroker};
use crate::src::compiler::js_operator::{JSOperator, JSOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::operation_typer::OperationTyper;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::simplified_operator::{NumberOperationHint, SimplifiedOperatorBuilder};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::{RangeType, Type};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::is_minus_zero;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::type_hints::CompareOperationHint;
use crate::src::utils::utils::{FeedbackSlot, modulo};
use crate::test_::common::types_fuzz::Types;
use crate::test_::unittests::compiler::graph_unittest::{GraphTest, TypedGraphTest};
use crate::test_::unittests::copies::lib::functional::{greater_equal, less_equal, minus, multiplies};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_typer_test;
use crate::test_::unittests::test_utils::{WithInternalIsolateMixinTestWithContext, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_true_4,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

/// TODO(titzer): generate a large set of deterministic inputs for these tests.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest {
    pub base: TypedGraphTest,
    pub repetitions: i32,
    pub current_broker: CurrentHeapBrokerScope,
    pub operation_typer: OperationTyper,
    pub types: Types,
    pub javascript: JSOperatorBuilder,
    pub simplified: SimplifiedOperatorBuilder,
    pub context_node: *mut Node,
    pub rng: *mut RandomNumberGenerator,
    pub integers: VectorF64Allocator,
    pub int32s: VectorF64Allocator,
}

impl TyperTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const TYPER_TEST_VTABLE.0.0.slots as *const rt::Table;
        VectorF64Allocator::destroy(&raw mut (*this).int32s);
        VectorF64Allocator::destroy(&raw mut (*this).integers);
        Types::destroy(&raw mut (*this).types);
        TypedGraphTest::destroy(this as *mut TypedGraphTest);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypedGraphTest::construct(this as *mut TypedGraphTest, 3);
        *(this as *mut *const rt::Table) = &raw const TYPER_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).repetitions = 50;
        _ = CurrentHeapBrokerScope::new(GraphTest::broker(this as *mut GraphTest));
        OperationTyper::construct(
            &raw mut (*this).operation_typer,
            GraphTest::broker(this as *mut GraphTest),
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        Types::construct(
            &raw mut (*this).types,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
            WithInternalIsolateMixinTestWithContext::random_number_generator(
                this as *const WithInternalIsolateMixinTestWithContext,
            ),
        );
        JSOperatorBuilder::construct(
            &raw mut (*this).javascript,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        SimplifiedOperatorBuilder::construct(
            &raw mut (*this).simplified,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        (*this).integers = VectorF64Allocator::new();
        (*this).int32s = VectorF64Allocator::new();
        (*this).context_node = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::parameter(GraphTest::common(this as *mut GraphTest), 2, std::ptr::null::<i8>()),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        (*this).rng = WithInternalIsolateMixinTestWithContext::random_number_generator(
            this as *const WithInternalIsolateMixinTestWithContext,
        );
        VectorF64Allocator::push_back_move_move(&raw mut (*this).integers, 0.0);
        VectorF64Allocator::push_back_move_move(&raw mut (*this).integers, 0.0);
        VectorF64Allocator::push_back_move_move(&raw mut (*this).integers, -1.0);
        VectorF64Allocator::push_back_move_move(&raw mut (*this).integers, 1.0);
        VectorF64Allocator::push_back_move_move(&raw mut (*this).integers, -f64::INFINITY);
        VectorF64Allocator::push_back_move_move(&raw mut (*this).integers, f64::INFINITY);
        for _ in 0..5i32 {
            let mut x = RandomNumberGenerator::next_int((*this).rng) as f64;
            VectorF64Allocator::push_back(&raw mut (*this).integers, x);
            x *= RandomNumberGenerator::next_int((*this).rng) as f64;
            if !is_minus_zero(x) {
                VectorF64Allocator::push_back(&raw mut (*this).integers, x);
            }
        }
        VectorF64Allocator::push_back_move_move(&raw mut (*this).int32s, 0.0);
        VectorF64Allocator::push_back_move_move(&raw mut (*this).int32s, 0.0);
        VectorF64Allocator::push_back_move_move(&raw mut (*this).int32s, -1.0);
        VectorF64Allocator::push_back_move_move(&raw mut (*this).int32s, 1.0);
        VectorF64Allocator::push_back_move_move(&raw mut (*this).int32s, MIN_INT as f64);
        VectorF64Allocator::push_back_move_move(&raw mut (*this).int32s, MAX_INT as f64);
        for _ in 0..10i32 {
            VectorF64Allocator::push_back_move_move(
                &raw mut (*this).int32s,
                RandomNumberGenerator::next_int((*this).rng) as f64,
            );
        }
    }

    #[inline]
    pub unsafe fn type_unary_op(this: *mut Self, op: *const Operator, type0: Type) -> Type {
        let p0 = GraphTest::parameter(this as *mut GraphTest, 0);
        NodeProperties::set_type(p0, type0);
        rt::scoped!(VectorNodePtrAllocator_2, inputs = VectorNodePtrAllocator_2::new());
        VectorNodePtrAllocator_2::push_back(&raw mut inputs, p0);
        if OperatorProperties::has_context_input(op) {
            VectorNodePtrAllocator_2::push_back(&raw mut inputs, (*this).context_node);
        }
        let mut i: i32 = 0;
        while i < OperatorProperties::get_frame_state_input_count(op) {
            VectorNodePtrAllocator_2::push_back_move_move(
                &raw mut inputs,
                GraphTest::empty_frame_state(this as *mut GraphTest),
            );
            i += 1;
        }
        let mut i: i32 = 0;
        while i < Operator::effect_input_count(op) {
            VectorNodePtrAllocator_2::push_back_move_move(
                &raw mut inputs,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            i += 1;
        }
        let mut i: i32 = 0;
        while i < Operator::control_input_count(op) {
            VectorNodePtrAllocator_2::push_back_move_move(
                &raw mut inputs,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            i += 1;
        }
        let n = TFGraph::new_node_with_input_count(
            GraphTest::graph(this as *mut GraphTest),
            op,
            VectorNodePtrAllocator_2::size(&raw const inputs) as i32,
            VectorNodePtrAllocator_2::front(&raw mut inputs),
            false,
        );
        NodeProperties::get_type(n)
    }

    #[inline]
    pub unsafe fn undefined_constant(this: *mut Self) -> *mut Node {
        let value = Handle::<HeapObject>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(WithInternalIsolateMixinTestWithContext::isolate(
                this as *const WithInternalIsolateMixinTestWithContext,
            )) as *mut FactoryBase<Factory>,
        ));
        TFGraph::new_node_2(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::heap_constant(GraphTest::common(this as *mut GraphTest), &raw const value),
        )
    }

    #[inline]
    pub unsafe fn type_binary_op(this: *mut Self, op: *const Operator, lhs: Type, rhs: Type) -> Type {
        let p0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let p1 = GraphTest::parameter(this as *mut GraphTest, 1);
        NodeProperties::set_type(p0, lhs);
        NodeProperties::set_type(p1, rhs);
        rt::scoped!(VectorNodePtrAllocator_2, inputs = VectorNodePtrAllocator_2::new());
        VectorNodePtrAllocator_2::push_back(&raw mut inputs, p0);
        VectorNodePtrAllocator_2::push_back(&raw mut inputs, p1);
        if JSOperator::is_binary_with_feedback(Operator::opcode(op)) {
            VectorNodePtrAllocator_2::push_back_move_move(&raw mut inputs, Self::undefined_constant(this)); // Feedback vector.
        }
        if OperatorProperties::has_context_input(op) {
            VectorNodePtrAllocator_2::push_back(&raw mut inputs, (*this).context_node);
        }
        let mut i: i32 = 0;
        while i < OperatorProperties::get_frame_state_input_count(op) {
            VectorNodePtrAllocator_2::push_back_move_move(
                &raw mut inputs,
                GraphTest::empty_frame_state(this as *mut GraphTest),
            );
            i += 1;
        }
        let mut i: i32 = 0;
        while i < Operator::effect_input_count(op) {
            VectorNodePtrAllocator_2::push_back_move_move(
                &raw mut inputs,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            i += 1;
        }
        let mut i: i32 = 0;
        while i < Operator::control_input_count(op) {
            VectorNodePtrAllocator_2::push_back_move_move(
                &raw mut inputs,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            i += 1;
        }
        let n = TFGraph::new_node_with_input_count(
            GraphTest::graph(this as *mut GraphTest),
            op,
            VectorNodePtrAllocator_2::size(&raw const inputs) as i32,
            VectorNodePtrAllocator_2::front(&raw mut inputs),
            false,
        );
        NodeProperties::get_type(n)
    }

    #[inline]
    pub unsafe fn random_range(this: *mut Self, int32: bool) -> Type {
        let numbers: *mut VectorF64Allocator = if int32 { &raw mut (*this).int32s } else { &raw mut (*this).integers };
        let i = *VectorF64Allocator::index(
            numbers,
            RandomNumberGenerator::next_int_with_max((*this).rng, VectorF64Allocator::size(numbers) as i32) as usize,
        );
        let j = *VectorF64Allocator::index(
            numbers,
            RandomNumberGenerator::next_int_with_max((*this).rng, VectorF64Allocator::size(numbers) as i32) as usize,
        );
        Self::new_range(this, i, j)
    }

    #[inline]
    pub unsafe fn new_range(this: *mut Self, mut i: f64, mut j: f64) -> Type {
        if i > j {
            swap_ref::<f64>(&raw mut i, &raw mut j);
        }
        Type::range_f64(
            i,
            j,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        )
    }

    #[inline]
    pub unsafe fn random_int_f64(this: *mut Self, min: f64, max: f64) -> f64 {
        match RandomNumberGenerator::next_int_with_max((*this).rng, 4) {
            0 => return min,
            1 => return max,
            _ => {}
        }
        if min == f64::INFINITY {
            return f64::INFINITY;
        }
        if max == -f64::INFINITY {
            return -f64::INFINITY;
        }
        if min == -f64::INFINITY && max == f64::INFINITY {
            return RandomNumberGenerator::next_int((*this).rng) as f64
                * RandomNumberGenerator::next_int((*this).rng) as f64;
        }
        let result: f64 = rt::math::nearbyint(min + (max - min) * RandomNumberGenerator::next_double((*this).rng));
        if is_minus_zero(result) {
            return 0.0;
        }
        if isnan_f64(result) {
            return if RandomNumberGenerator::next_int_with_max((*this).rng, 2) != 0 { min } else { max };
        }
        result
    }

    #[inline]
    pub unsafe fn random_int(this: *mut Self, range: *const RangeType) -> f64 {
        Self::random_int_f64(this, RangeType::min(range), RangeType::max(range))
    }

    #[inline]
    pub unsafe fn random_subtype(this: *mut Self, type_: Type) -> Type {
        let mut subtype = Type::new();
        loop {
            subtype = Types::fuzz(&raw mut (*this).types, 4);
            if Type::is(&raw const subtype, type_) {
                break;
            }
        }
        subtype
    }

    /// Careful, this function runs O(max_width^5) trials.
    #[inline]
    pub unsafe fn test_binary_arith_op_close_to_zero_fn(
        this: *mut Self,
        op: *const Operator,
        opfun: Option<unsafe fn(f64, f64) -> f64>,
        max_width: i32,
    ) {
        let min_min: i32 = -2 - max_width / 2;
        let max_min: i32 = 2 + max_width / 2;
        for width in 0..max_width {
            let mut lmin = min_min;
            while lmin <= max_min {
                let mut rmin = min_min;
                while rmin <= max_min {
                    let r1 = Self::new_range(this, lmin as f64, lmin.wrapping_add(width) as f64);
                    let r2 = Self::new_range(this, rmin as f64, rmin.wrapping_add(width) as f64);
                    let expected_type = Self::type_binary_op(this, op, r1, r2);
                    for x1 in lmin..lmin.wrapping_add(width) {
                        for x2 in rmin..rmin.wrapping_add(width) {
                            let result_value: f64 = rt::known(opfun)(x1 as f64, x2 as f64);
                            let result_type = Type::constant(
                                result_value,
                                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                                ),
                            );
                            {
                                rt::scoped!(
                                    AssertionResultExpectation,
                                    gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::from_bool(Type::is(
                                            &raw const result_type,
                                            expected_type
                                        )),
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
                                            TestPartResultType::NonFatalFailure,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                                                __size: 47,
                                                _of: std::marker::PhantomData,
                                            },
                                            187,
                                            <basic_string<i8>>::to_string_view({
                                                get_bool_assertion_failure_message(
                                                    t_2.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"result_type.Is(expected_type)".as_ptr(),
                                                    c"false".as_ptr(),
                                                    c"true".as_ptr(),
                                                );
                                                t_2.live()
                                            }),
                                        );
                                        AssertHelper::assign(t_3.live(), a);
                                    }
                                }
                            }
                        }
                    }
                    rmin += 1;
                }
                lmin += 1;
            }
        }
    }

    #[inline]
    pub unsafe fn test_binary_arith_op_close_to_zero_f64_minus(
        this: *mut Self,
        op: *const Operator,
        opfun: minus,
        max_width: i32,
    ) {
        let min_min: i32 = -2 - max_width / 2;
        let max_min: i32 = 2 + max_width / 2;
        for width in 0..max_width {
            let mut lmin = min_min;
            while lmin <= max_min {
                let mut rmin = min_min;
                while rmin <= max_min {
                    let r1 = Self::new_range(this, lmin as f64, lmin.wrapping_add(width) as f64);
                    let r2 = Self::new_range(this, rmin as f64, rmin.wrapping_add(width) as f64);
                    let expected_type = Self::type_binary_op(this, op, r1, r2);
                    for x1 in lmin..lmin.wrapping_add(width) {
                        for x2 in rmin..rmin.wrapping_add(width) {
                            let result_value = opfun.call(x1 as f64, x2 as f64);
                            let result_type = Type::constant(
                                result_value,
                                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                                ),
                            );
                            {
                                rt::scoped!(
                                    AssertionResultExpectation,
                                    gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::from_bool(Type::is(
                                            &raw const result_type,
                                            expected_type
                                        )),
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
                                            TestPartResultType::NonFatalFailure,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                                                __size: 47,
                                                _of: std::marker::PhantomData,
                                            },
                                            187,
                                            <basic_string<i8>>::to_string_view({
                                                get_bool_assertion_failure_message(
                                                    t_2.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"result_type.Is(expected_type)".as_ptr(),
                                                    c"false".as_ptr(),
                                                    c"true".as_ptr(),
                                                );
                                                t_2.live()
                                            }),
                                        );
                                        AssertHelper::assign(t_3.live(), a);
                                    }
                                }
                            }
                        }
                    }
                    rmin += 1;
                }
                lmin += 1;
            }
        }
    }

    #[inline]
    pub unsafe fn test_binary_arith_op_close_to_zero_f64_multiplies(
        this: *mut Self,
        op: *const Operator,
        opfun: multiplies,
        max_width: i32,
    ) {
        let min_min: i32 = -2 - max_width / 2;
        let max_min: i32 = 2 + max_width / 2;
        for width in 0..max_width {
            let mut lmin = min_min;
            while lmin <= max_min {
                let mut rmin = min_min;
                while rmin <= max_min {
                    let r1 = Self::new_range(this, lmin as f64, lmin.wrapping_add(width) as f64);
                    let r2 = Self::new_range(this, rmin as f64, rmin.wrapping_add(width) as f64);
                    let expected_type = Self::type_binary_op(this, op, r1, r2);
                    for x1 in lmin..lmin.wrapping_add(width) {
                        for x2 in rmin..rmin.wrapping_add(width) {
                            let result_value = opfun.call(x1 as f64, x2 as f64);
                            let result_type = Type::constant(
                                result_value,
                                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                                ),
                            );
                            {
                                rt::scoped!(
                                    AssertionResultExpectation,
                                    gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::from_bool(Type::is(
                                            &raw const result_type,
                                            expected_type
                                        )),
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
                                            TestPartResultType::NonFatalFailure,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                                                __size: 47,
                                                _of: std::marker::PhantomData,
                                            },
                                            187,
                                            <basic_string<i8>>::to_string_view({
                                                get_bool_assertion_failure_message(
                                                    t_2.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"result_type.Is(expected_type)".as_ptr(),
                                                    c"false".as_ptr(),
                                                    c"true".as_ptr(),
                                                );
                                                t_2.live()
                                            }),
                                        );
                                        AssertHelper::assign(t_3.live(), a);
                                    }
                                }
                            }
                        }
                    }
                    rmin += 1;
                }
                lmin += 1;
            }
        }
    }

    #[inline]
    pub unsafe fn test_binary_arith_op_close_to_zero_f64_plus(
        this: *mut Self,
        op: *const Operator,
        opfun: plus<f64>,
        max_width: i32,
    ) {
        let min_min: i32 = -2 - max_width / 2;
        let max_min: i32 = 2 + max_width / 2;
        for width in 0..max_width {
            let mut lmin = min_min;
            while lmin <= max_min {
                let mut rmin = min_min;
                while rmin <= max_min {
                    let r1 = Self::new_range(this, lmin as f64, lmin.wrapping_add(width) as f64);
                    let r2 = Self::new_range(this, rmin as f64, rmin.wrapping_add(width) as f64);
                    let expected_type = Self::type_binary_op(this, op, r1, r2);
                    for x1 in lmin..lmin.wrapping_add(width) {
                        for x2 in rmin..rmin.wrapping_add(width) {
                            let result_value = opfun.call(x1 as f64, x2 as f64);
                            let result_type = Type::constant(
                                result_value,
                                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                                ),
                            );
                            {
                                rt::scoped!(
                                    AssertionResultExpectation,
                                    gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::from_bool(Type::is(
                                            &raw const result_type,
                                            expected_type
                                        )),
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
                                            TestPartResultType::NonFatalFailure,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                                                __size: 47,
                                                _of: std::marker::PhantomData,
                                            },
                                            187,
                                            <basic_string<i8>>::to_string_view({
                                                get_bool_assertion_failure_message(
                                                    t_2.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"result_type.Is(expected_type)".as_ptr(),
                                                    c"false".as_ptr(),
                                                    c"true".as_ptr(),
                                                );
                                                t_2.live()
                                            }),
                                        );
                                        AssertHelper::assign(t_3.live(), a);
                                    }
                                }
                            }
                        }
                    }
                    rmin += 1;
                }
                lmin += 1;
            }
        }
    }

    #[inline]
    pub unsafe fn test_binary_arith_op_fn(
        this: *mut Self,
        op: *const Operator,
        opfun: Option<unsafe fn(f64, f64) -> f64>,
    ) {
        Self::test_binary_arith_op_close_to_zero_fn(this, op, opfun, 8);
        for _ in 0..100i32 {
            let r1 = Self::random_range(this, false);
            let r2 = Self::random_range(this, false);
            let expected_type = Self::type_binary_op(this, op, r1, r2);
            for _ in 0..10i32 {
                let x1 = Self::random_int(this, Type::as_range(&raw const r1));
                let x2 = Self::random_int(this, Type::as_range(&raw const r2));
                let result_value: f64 = rt::known(opfun)(x1, x2);
                let result_type = Type::constant(
                    result_value,
                    WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                    ),
                );
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(Type::is(
                                &raw const result_type,
                                expected_type
                            )),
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
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                                    __size: 47,
                                    _of: std::marker::PhantomData,
                                },
                                207,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"result_type.Is(expected_type)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
            }
        }
        // Test extreme cases.
        let x1: f64 = 1e-308;
        let x2: f64 = -1e-308;
        let r1 = Type::constant(
            x1,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        let r2 = Type::constant(
            x2,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        let expected_type = Self::type_binary_op(this, op, r1, r2);
        let result_value: f64 = rt::known(opfun)(x1, x2);
        let result_type = Type::constant(
            result_value,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Type::is(&raw const result_type, expected_type)),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        218,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result_type.Is(expected_type)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn test_binary_arith_op_f64_minus(this: *mut Self, op: *const Operator, opfun: minus) {
        Self::test_binary_arith_op_close_to_zero_f64_minus(this, op, opfun, 8);
        for _ in 0..100i32 {
            let r1 = Self::random_range(this, false);
            let r2 = Self::random_range(this, false);
            let expected_type = Self::type_binary_op(this, op, r1, r2);
            for _ in 0..10i32 {
                let x1 = Self::random_int(this, Type::as_range(&raw const r1));
                let x2 = Self::random_int(this, Type::as_range(&raw const r2));
                let result_value = opfun.call(x1, x2);
                let result_type = Type::constant(
                    result_value,
                    WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                    ),
                );
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(Type::is(
                                &raw const result_type,
                                expected_type
                            )),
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
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                                    __size: 47,
                                    _of: std::marker::PhantomData,
                                },
                                207,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"result_type.Is(expected_type)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
            }
        }
        // Test extreme cases.
        let x1: f64 = 1e-308;
        let x2: f64 = -1e-308;
        let r1 = Type::constant(
            x1,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        let r2 = Type::constant(
            x2,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        let expected_type = Self::type_binary_op(this, op, r1, r2);
        let result_value = opfun.call(x1, x2);
        let result_type = Type::constant(
            result_value,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Type::is(&raw const result_type, expected_type)),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        218,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result_type.Is(expected_type)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn test_binary_arith_op_f64_multiplies(this: *mut Self, op: *const Operator, opfun: multiplies) {
        Self::test_binary_arith_op_close_to_zero_f64_multiplies(this, op, opfun, 8);
        for _ in 0..100i32 {
            let r1 = Self::random_range(this, false);
            let r2 = Self::random_range(this, false);
            let expected_type = Self::type_binary_op(this, op, r1, r2);
            for _ in 0..10i32 {
                let x1 = Self::random_int(this, Type::as_range(&raw const r1));
                let x2 = Self::random_int(this, Type::as_range(&raw const r2));
                let result_value = opfun.call(x1, x2);
                let result_type = Type::constant(
                    result_value,
                    WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                    ),
                );
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(Type::is(
                                &raw const result_type,
                                expected_type
                            )),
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
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                                    __size: 47,
                                    _of: std::marker::PhantomData,
                                },
                                207,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"result_type.Is(expected_type)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
            }
        }
        // Test extreme cases.
        let x1: f64 = 1e-308;
        let x2: f64 = -1e-308;
        let r1 = Type::constant(
            x1,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        let r2 = Type::constant(
            x2,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        let expected_type = Self::type_binary_op(this, op, r1, r2);
        let result_value = opfun.call(x1, x2);
        let result_type = Type::constant(
            result_value,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Type::is(&raw const result_type, expected_type)),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        218,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result_type.Is(expected_type)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn test_binary_arith_op_f64_plus(this: *mut Self, op: *const Operator, opfun: plus<f64>) {
        Self::test_binary_arith_op_close_to_zero_f64_plus(this, op, opfun, 8);
        for _ in 0..100i32 {
            let r1 = Self::random_range(this, false);
            let r2 = Self::random_range(this, false);
            let expected_type = Self::type_binary_op(this, op, r1, r2);
            for _ in 0..10i32 {
                let x1 = Self::random_int(this, Type::as_range(&raw const r1));
                let x2 = Self::random_int(this, Type::as_range(&raw const r2));
                let result_value = opfun.call(x1, x2);
                let result_type = Type::constant(
                    result_value,
                    WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                    ),
                );
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(Type::is(
                                &raw const result_type,
                                expected_type
                            )),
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
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                                    __size: 47,
                                    _of: std::marker::PhantomData,
                                },
                                207,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"result_type.Is(expected_type)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
            }
        }
        // Test extreme cases.
        let x1: f64 = 1e-308;
        let x2: f64 = -1e-308;
        let r1 = Type::constant(
            x1,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        let r2 = Type::constant(
            x2,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        let expected_type = Self::type_binary_op(this, op, r1, r2);
        let result_value = opfun.call(x1, x2);
        let result_type = Type::constant(
            result_value,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Type::is(&raw const result_type, expected_type)),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        218,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result_type.Is(expected_type)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn test_binary_compare_op_f64_equal_to(this: *mut Self, op: *const Operator, opfun: equal_to<f64>) {
        for _ in 0..100i32 {
            let r1 = Self::random_range(this, false);
            let r2 = Self::random_range(this, false);
            let expected_type = Self::type_binary_op(this, op, r1, r2);
            for _ in 0..10i32 {
                let x1 = Self::random_int(this, Type::as_range(&raw const r1));
                let x2 = Self::random_int(this, Type::as_range(&raw const r2));
                let result_value = opfun.call_f64(x1, x2);
                let result_type = Type::constant_js_heap_broker_object_ref(
                    GraphTest::broker(this as *mut GraphTest),
                    (if result_value {
                        JSHeapBroker::true_value(GraphTest::broker(this as *mut GraphTest))
                    } else {
                        JSHeapBroker::false_value(GraphTest::broker(this as *mut GraphTest))
                    })
                    .base,
                    WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                    ),
                );
                expect_true_4!(Type::is(&raw const result_type, expected_type));
            }
        }
    }

    #[inline]
    pub unsafe fn test_binary_compare_op_f64_greater(this: *mut Self, op: *const Operator, opfun: greater<f64>) {
        for _ in 0..100i32 {
            let r1 = Self::random_range(this, false);
            let r2 = Self::random_range(this, false);
            let expected_type = Self::type_binary_op(this, op, r1, r2);
            for _ in 0..10i32 {
                let x1 = Self::random_int(this, Type::as_range(&raw const r1));
                let x2 = Self::random_int(this, Type::as_range(&raw const r2));
                let result_value = opfun.call(x1, x2);
                let result_type = Type::constant_js_heap_broker_object_ref(
                    GraphTest::broker(this as *mut GraphTest),
                    (if result_value {
                        JSHeapBroker::true_value(GraphTest::broker(this as *mut GraphTest))
                    } else {
                        JSHeapBroker::false_value(GraphTest::broker(this as *mut GraphTest))
                    })
                    .base,
                    WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                    ),
                );
                expect_true_4!(Type::is(&raw const result_type, expected_type));
            }
        }
    }

    #[inline]
    pub unsafe fn test_binary_compare_op_f64_greater_equal(this: *mut Self, op: *const Operator, opfun: greater_equal) {
        for _ in 0..100i32 {
            let r1 = Self::random_range(this, false);
            let r2 = Self::random_range(this, false);
            let expected_type = Self::type_binary_op(this, op, r1, r2);
            for _ in 0..10i32 {
                let x1 = Self::random_int(this, Type::as_range(&raw const r1));
                let x2 = Self::random_int(this, Type::as_range(&raw const r2));
                let result_value = opfun.call(x1, x2);
                let result_type = Type::constant_js_heap_broker_object_ref(
                    GraphTest::broker(this as *mut GraphTest),
                    (if result_value {
                        JSHeapBroker::true_value(GraphTest::broker(this as *mut GraphTest))
                    } else {
                        JSHeapBroker::false_value(GraphTest::broker(this as *mut GraphTest))
                    })
                    .base,
                    WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                    ),
                );
                expect_true_4!(Type::is(&raw const result_type, expected_type));
            }
        }
    }

    #[inline]
    pub unsafe fn test_binary_compare_op_f64_less(this: *mut Self, op: *const Operator, opfun: less<f64>) {
        for _ in 0..100i32 {
            let r1 = Self::random_range(this, false);
            let r2 = Self::random_range(this, false);
            let expected_type = Self::type_binary_op(this, op, r1, r2);
            for _ in 0..10i32 {
                let x1 = Self::random_int(this, Type::as_range(&raw const r1));
                let x2 = Self::random_int(this, Type::as_range(&raw const r2));
                let result_value = opfun.call_f64(x1, x2);
                let result_type = Type::constant_js_heap_broker_object_ref(
                    GraphTest::broker(this as *mut GraphTest),
                    (if result_value {
                        JSHeapBroker::true_value(GraphTest::broker(this as *mut GraphTest))
                    } else {
                        JSHeapBroker::false_value(GraphTest::broker(this as *mut GraphTest))
                    })
                    .base,
                    WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                    ),
                );
                expect_true_4!(Type::is(&raw const result_type, expected_type));
            }
        }
    }

    #[inline]
    pub unsafe fn test_binary_compare_op_f64_less_equal(this: *mut Self, op: *const Operator, opfun: less_equal) {
        for _ in 0..100i32 {
            let r1 = Self::random_range(this, false);
            let r2 = Self::random_range(this, false);
            let expected_type = Self::type_binary_op(this, op, r1, r2);
            for _ in 0..10i32 {
                let x1 = Self::random_int(this, Type::as_range(&raw const r1));
                let x2 = Self::random_int(this, Type::as_range(&raw const r2));
                let result_value = opfun.call(x1, x2);
                let result_type = Type::constant_js_heap_broker_object_ref(
                    GraphTest::broker(this as *mut GraphTest),
                    (if result_value {
                        JSHeapBroker::true_value(GraphTest::broker(this as *mut GraphTest))
                    } else {
                        JSHeapBroker::false_value(GraphTest::broker(this as *mut GraphTest))
                    })
                    .base,
                    WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                    ),
                );
                expect_true_4!(Type::is(&raw const result_type, expected_type));
            }
        }
    }

    #[inline]
    pub unsafe fn test_binary_bit_op(this: *mut Self, op: *const Operator, opfun: Option<unsafe fn(i32, i32) -> i32>) {
        for _ in 0..100i32 {
            let r1 = Self::random_range(this, true);
            let r2 = Self::random_range(this, true);
            let expected_type = Self::type_binary_op(this, op, r1, r2);
            for _ in 0..10i32 {
                let x1: i32 = rt::f64_to_i32(Self::random_int(this, Type::as_range(&raw const r1)));
                let x2: i32 = rt::f64_to_i32(Self::random_int(this, Type::as_range(&raw const r2)));
                let result_value = rt::known(opfun)(x1, x2) as f64;
                let result_type = Type::constant(
                    result_value,
                    WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                    ),
                );
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(Type::is(
                                &raw const result_type,
                                expected_type
                            )),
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
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                                    __size: 47,
                                    _of: std::marker::PhantomData,
                                },
                                251,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"result_type.Is(expected_type)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn test_unary_monotonicity(this: *mut Self, typer: *mut function_3<*mut Type, Type>, upper1: Type) {
        let type1 = Type::intersect(
            Types::fuzz(&raw mut (*this).types, 4),
            upper1,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        let type_ = function_3::<*mut Type, Type>::call_2(typer, type1);
        let subtype1 = Self::random_subtype(this, type1);
        let subtype = function_3::<*mut Type, Type>::call_2(typer, subtype1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Type::is(&raw const subtype, type_)),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        267,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtype.Is(type)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn test_binary_monotonicity(this: *mut Self, typer: *mut function_68, upper1: Type, upper2: Type) {
        let type1 = Type::intersect(
            Types::fuzz(&raw mut (*this).types, 4),
            upper1,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        let type2 = Type::intersect(
            Types::fuzz(&raw mut (*this).types, 4),
            upper2,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        let type_ = function_68::call(typer, type1, type2);
        let subtype1 = Self::random_subtype(this, type1);
        let subtype2 = Self::random_subtype(this, type2);
        let subtype = function_68::call(typer, subtype1, subtype2);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Type::is(&raw const subtype, type_)),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        282,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtype.Is(type)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn test_unary_monotonicity_operator(this: *mut Self, mut op: *const Operator, upper1: Type) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<TestUnaryMonotonicityClosure>(
                TestUnaryMonotonicityClosure { this_: this, op: &raw mut op }
            )
        );
        for _ in 0..(*this).repetitions {
            Self::test_unary_monotonicity(
                this,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                upper1,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestUnaryMonotonicityClosure {
    pub this_: *mut TyperTest,
    pub op: *mut *const Operator,
}

impl TestUnaryMonotonicityClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTest::type_unary_op((*this).this_, *(*this).op, type1)
    }
}

impl TyperTest {
    #[inline]
    pub unsafe fn test_binary_monotonicity_operator(
        this: *mut Self,
        mut op: *const Operator,
        upper1: Type,
        upper2: Type,
    ) {
        rt::object!(
            function_68,
            typer = function_68::construct::<TestBinaryMonotonicityClosure>(TestBinaryMonotonicityClosure {
                this_: this,
                op: &raw mut op
            })
        );
        for _ in 0..(*this).repetitions {
            Self::test_binary_monotonicity(this, &mut rt::scoped(function_68::new_copy(typer)).0, upper1, upper2);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestBinaryMonotonicityClosure {
    pub this_: *mut TyperTest,
    pub op: *mut *const Operator,
}

impl TestBinaryMonotonicityClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTest::type_binary_op((*this).this_, *(*this).op, type1, type2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestVtable {
    pub destroy: unsafe fn(*mut TyperTest),
    pub delete: unsafe fn(*mut TyperTest),
    pub set_up: unsafe fn(*mut TyperTest),
    pub tear_down: unsafe fn(*mut TyperTest),
    pub test_body: unsafe fn(*mut TyperTest),
    pub setup: unsafe fn(*mut TyperTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_VTABLE: rt::Const<(rt::VTable<TyperTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestVtable {
        destroy: TyperTest::destroy,
        delete: |p0| unsafe {
            TyperTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call<Type, Type, 0, (), 0> for TestUnaryMonotonicityClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type { TestUnaryMonotonicityClosure::call(this, type1) }
}

impl tunable::Call<Type, Type, Type> for TestBinaryMonotonicityClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TestBinaryMonotonicityClosure::call(this, type1, type2)
    }
}

pub unsafe fn shift_left(x: i32, y: i32) -> i32 { ((x as u32) << (y & 0x1F)) as i32 }

pub unsafe fn shift_right(x: i32, y: i32) -> i32 { x >> (y & 0x1F) }

pub unsafe fn bit_or(x: i32, y: i32) -> i32 { x | y }

pub unsafe fn bit_and(x: i32, y: i32) -> i32 { x & y }

pub unsafe fn bit_xor(x: i32, y: i32) -> i32 { x ^ y }

pub unsafe fn divide_double_double(x: f64, y: f64) -> f64 { divide_f64(x, y) }

pub unsafe fn modulo_double_double(x: f64, y: f64) -> f64 { modulo(x, y) }

pub unsafe fn feedback_source_with_one_binary_slot(r: *mut TyperTest) -> FeedbackSource {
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

// ------------------------------------------------------------------------------
// Soundness
//   For simplicity, we currently only test soundness on expression operators
//   that have a direct equivalent in C++.  Also, testing is currently limited
//   to ranges as input types.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSAddTest {
    pub base: TyperTest,
}

impl TyperTestTypeJSAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_arith_op_f64_plus(
            this as *mut TyperTest,
            JSOperatorBuilder::add(
                &raw mut (*this).base.javascript,
                &feedback_source_with_one_binary_slot(this as *mut TyperTest),
            ),
            rt::zeroed!(plus<f64>),
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestTypeJSAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TypeJSAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    331,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                331,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                331,
            ),
            UniquePtrTyperTestTypeJSAddTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<TyperTestTypeJSAddTest>>(TestFactoryImplVtable::<
                        TyperTestTypeJSAddTest,
                    >::new_typer_test_type_js_add_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestTypeJSAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) = &raw const TYPER_TEST_TYPE_JS_ADD_TEST_VTABLE.0.0.slots as *const rt::Table;
        // ------------------------------------------------------------------------------
        // Soundness
        //   For simplicity, we currently only test soundness on expression operators
        //   that have a direct equivalent in C++.  Also, testing is currently limited
        //   to ranges as input types.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSAddTestVtable {
    pub destroy: unsafe fn(*mut TyperTestTypeJSAddTest),
    pub delete: unsafe fn(*mut TyperTestTypeJSAddTest),
    pub set_up: unsafe fn(*mut TyperTestTypeJSAddTest),
    pub tear_down: unsafe fn(*mut TyperTestTypeJSAddTest),
    pub test_body: unsafe fn(*mut TyperTestTypeJSAddTest),
    pub setup: unsafe fn(*mut TyperTestTypeJSAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_TYPE_JS_ADD_TEST_VTABLE: rt::Const<(rt::VTable<TyperTestTypeJSAddTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTestTypeJSAddTestVtable {
            destroy: TyperTestTypeJSAddTest::destroy,
            delete: |p0| unsafe {
                TyperTestTypeJSAddTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TyperTestTypeJSAddTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSSubtractTest {
    pub base: TyperTest,
}

impl TyperTestTypeJSSubtractTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_arith_op_f64_minus(
            this as *mut TyperTest,
            JSOperatorBuilder::subtract(
                &raw mut (*this).base.javascript,
                &feedback_source_with_one_binary_slot(this as *mut TyperTest),
            ),
            rt::zeroed!(minus),
        );
    }
}

pub static TYPER_TEST_TYPE_JS_SUBTRACT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_js_subtract_test_test_info() {
    *TYPER_TEST_TYPE_JS_SUBTRACT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestTypeJSSubtractTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TypeJSSubtract".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    336,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                336,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                336,
            ),
            UniquePtrTyperTestTypeJSSubtractTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestTypeJSSubtractTest>>(
                    TestFactoryImplVtable::<TyperTestTypeJSSubtractTest>::new_typer_test_type_js_subtract_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestTypeJSSubtractTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_TYPE_JS_SUBTRACT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSSubtractTestVtable {
    pub destroy: unsafe fn(*mut TyperTestTypeJSSubtractTest),
    pub delete: unsafe fn(*mut TyperTestTypeJSSubtractTest),
    pub set_up: unsafe fn(*mut TyperTestTypeJSSubtractTest),
    pub tear_down: unsafe fn(*mut TyperTestTypeJSSubtractTest),
    pub test_body: unsafe fn(*mut TyperTestTypeJSSubtractTest),
    pub setup: unsafe fn(*mut TyperTestTypeJSSubtractTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_TYPE_JS_SUBTRACT_TEST_VTABLE: rt::Const<(rt::VTable<TyperTestTypeJSSubtractTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTestTypeJSSubtractTestVtable {
            destroy: TyperTestTypeJSSubtractTest::destroy,
            delete: |p0| unsafe {
                TyperTestTypeJSSubtractTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TyperTestTypeJSSubtractTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSMultiplyTest {
    pub base: TyperTest,
}

impl TyperTestTypeJSMultiplyTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_arith_op_f64_multiplies(
            this as *mut TyperTest,
            JSOperatorBuilder::multiply(
                &raw mut (*this).base.javascript,
                &feedback_source_with_one_binary_slot(this as *mut TyperTest),
            ),
            rt::zeroed!(multiplies),
        );
    }
}

pub static TYPER_TEST_TYPE_JS_MULTIPLY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_js_multiply_test_test_info() {
    *TYPER_TEST_TYPE_JS_MULTIPLY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestTypeJSMultiplyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TypeJSMultiply".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    341,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                341,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                341,
            ),
            UniquePtrTyperTestTypeJSMultiplyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestTypeJSMultiplyTest>>(
                    TestFactoryImplVtable::<TyperTestTypeJSMultiplyTest>::new_typer_test_type_js_multiply_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestTypeJSMultiplyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_TYPE_JS_MULTIPLY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSMultiplyTestVtable {
    pub destroy: unsafe fn(*mut TyperTestTypeJSMultiplyTest),
    pub delete: unsafe fn(*mut TyperTestTypeJSMultiplyTest),
    pub set_up: unsafe fn(*mut TyperTestTypeJSMultiplyTest),
    pub tear_down: unsafe fn(*mut TyperTestTypeJSMultiplyTest),
    pub test_body: unsafe fn(*mut TyperTestTypeJSMultiplyTest),
    pub setup: unsafe fn(*mut TyperTestTypeJSMultiplyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_TYPE_JS_MULTIPLY_TEST_VTABLE: rt::Const<(rt::VTable<TyperTestTypeJSMultiplyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTestTypeJSMultiplyTestVtable {
            destroy: TyperTestTypeJSMultiplyTest::destroy,
            delete: |p0| unsafe {
                TyperTestTypeJSMultiplyTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TyperTestTypeJSMultiplyTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSDivideTest {
    pub base: TyperTest,
}

impl TyperTestTypeJSDivideTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_arith_op_fn(
            this as *mut TyperTest,
            JSOperatorBuilder::divide(
                &raw mut (*this).base.javascript,
                &feedback_source_with_one_binary_slot(this as *mut TyperTest),
            ),
            Some(divide_double_double),
        );
    }
}

pub static TYPER_TEST_TYPE_JS_DIVIDE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_js_divide_test_test_info() {
    *TYPER_TEST_TYPE_JS_DIVIDE_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrTyperTestTypeJSDivideTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"TypeJSDivide".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        346,
                    );
                    t_2.live()
                },
                get_type_id_typer_test(),
                SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    346,
                ),
                SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    346,
                ),
                UniquePtrTyperTestTypeJSDivideTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestTypeJSDivideTest>>(
                        TestFactoryImplVtable::<TyperTestTypeJSDivideTest>::new_typer_test_type_js_divide_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TyperTestTypeJSDivideTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_TYPE_JS_DIVIDE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSDivideTestVtable {
    pub destroy: unsafe fn(*mut TyperTestTypeJSDivideTest),
    pub delete: unsafe fn(*mut TyperTestTypeJSDivideTest),
    pub set_up: unsafe fn(*mut TyperTestTypeJSDivideTest),
    pub tear_down: unsafe fn(*mut TyperTestTypeJSDivideTest),
    pub test_body: unsafe fn(*mut TyperTestTypeJSDivideTest),
    pub setup: unsafe fn(*mut TyperTestTypeJSDivideTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_TYPE_JS_DIVIDE_TEST_VTABLE: rt::Const<(rt::VTable<TyperTestTypeJSDivideTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTestTypeJSDivideTestVtable {
            destroy: TyperTestTypeJSDivideTest::destroy,
            delete: |p0| unsafe {
                TyperTestTypeJSDivideTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TyperTestTypeJSDivideTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSModulusTest {
    pub base: TyperTest,
}

impl TyperTestTypeJSModulusTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_arith_op_fn(
            this as *mut TyperTest,
            JSOperatorBuilder::modulus(
                &raw mut (*this).base.javascript,
                &feedback_source_with_one_binary_slot(this as *mut TyperTest),
            ),
            Some(modulo_double_double),
        );
    }
}

pub static TYPER_TEST_TYPE_JS_MODULUS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_js_modulus_test_test_info() {
    *TYPER_TEST_TYPE_JS_MODULUS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestTypeJSModulusTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TypeJSModulus".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    351,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                351,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                351,
            ),
            UniquePtrTyperTestTypeJSModulusTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestTypeJSModulusTest>>(
                    TestFactoryImplVtable::<TyperTestTypeJSModulusTest>::new_typer_test_type_js_modulus_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestTypeJSModulusTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_TYPE_JS_MODULUS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSModulusTestVtable {
    pub destroy: unsafe fn(*mut TyperTestTypeJSModulusTest),
    pub delete: unsafe fn(*mut TyperTestTypeJSModulusTest),
    pub set_up: unsafe fn(*mut TyperTestTypeJSModulusTest),
    pub tear_down: unsafe fn(*mut TyperTestTypeJSModulusTest),
    pub test_body: unsafe fn(*mut TyperTestTypeJSModulusTest),
    pub setup: unsafe fn(*mut TyperTestTypeJSModulusTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_TYPE_JS_MODULUS_TEST_VTABLE: rt::Const<(rt::VTable<TyperTestTypeJSModulusTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTestTypeJSModulusTestVtable {
            destroy: TyperTestTypeJSModulusTest::destroy,
            delete: |p0| unsafe {
                TyperTestTypeJSModulusTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TyperTestTypeJSModulusTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSBitwiseOrTest {
    pub base: TyperTest,
}

impl TyperTestTypeJSBitwiseOrTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_bit_op(
            this as *mut TyperTest,
            JSOperatorBuilder::bitwise_or(
                &raw mut (*this).base.javascript,
                &feedback_source_with_one_binary_slot(this as *mut TyperTest),
            ),
            Some(bit_or),
        );
    }
}

pub static TYPER_TEST_TYPE_JS_BITWISE_OR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_js_bitwise_or_test_test_info() {
    *TYPER_TEST_TYPE_JS_BITWISE_OR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestTypeJSBitwiseOrTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TypeJSBitwiseOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    356,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                356,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                356,
            ),
            UniquePtrTyperTestTypeJSBitwiseOrTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestTypeJSBitwiseOrTest>>(
                    TestFactoryImplVtable::<TyperTestTypeJSBitwiseOrTest>::new_typer_test_type_js_bitwise_or_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestTypeJSBitwiseOrTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_TYPE_JS_BITWISE_OR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSBitwiseOrTestVtable {
    pub destroy: unsafe fn(*mut TyperTestTypeJSBitwiseOrTest),
    pub delete: unsafe fn(*mut TyperTestTypeJSBitwiseOrTest),
    pub set_up: unsafe fn(*mut TyperTestTypeJSBitwiseOrTest),
    pub tear_down: unsafe fn(*mut TyperTestTypeJSBitwiseOrTest),
    pub test_body: unsafe fn(*mut TyperTestTypeJSBitwiseOrTest),
    pub setup: unsafe fn(*mut TyperTestTypeJSBitwiseOrTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_TYPE_JS_BITWISE_OR_TEST_VTABLE: rt::Const<(rt::VTable<TyperTestTypeJSBitwiseOrTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTestTypeJSBitwiseOrTestVtable {
            destroy: TyperTestTypeJSBitwiseOrTest::destroy,
            delete: |p0| unsafe {
                TyperTestTypeJSBitwiseOrTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TyperTestTypeJSBitwiseOrTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSBitwiseAndTest {
    pub base: TyperTest,
}

impl TyperTestTypeJSBitwiseAndTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_bit_op(
            this as *mut TyperTest,
            JSOperatorBuilder::bitwise_and(
                &raw mut (*this).base.javascript,
                &feedback_source_with_one_binary_slot(this as *mut TyperTest),
            ),
            Some(bit_and),
        );
    }
}

pub static TYPER_TEST_TYPE_JS_BITWISE_AND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_js_bitwise_and_test_test_info() {
    *TYPER_TEST_TYPE_JS_BITWISE_AND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestTypeJSBitwiseAndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TypeJSBitwiseAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    361,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                361,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                361,
            ),
            UniquePtrTyperTestTypeJSBitwiseAndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestTypeJSBitwiseAndTest>>(
                    TestFactoryImplVtable::<TyperTestTypeJSBitwiseAndTest>::new_typer_test_type_js_bitwise_and_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestTypeJSBitwiseAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_TYPE_JS_BITWISE_AND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSBitwiseAndTestVtable {
    pub destroy: unsafe fn(*mut TyperTestTypeJSBitwiseAndTest),
    pub delete: unsafe fn(*mut TyperTestTypeJSBitwiseAndTest),
    pub set_up: unsafe fn(*mut TyperTestTypeJSBitwiseAndTest),
    pub tear_down: unsafe fn(*mut TyperTestTypeJSBitwiseAndTest),
    pub test_body: unsafe fn(*mut TyperTestTypeJSBitwiseAndTest),
    pub setup: unsafe fn(*mut TyperTestTypeJSBitwiseAndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_TYPE_JS_BITWISE_AND_TEST_VTABLE: rt::Const<(rt::VTable<TyperTestTypeJSBitwiseAndTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTestTypeJSBitwiseAndTestVtable {
            destroy: TyperTestTypeJSBitwiseAndTest::destroy,
            delete: |p0| unsafe {
                TyperTestTypeJSBitwiseAndTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TyperTestTypeJSBitwiseAndTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSBitwiseXorTest {
    pub base: TyperTest,
}

impl TyperTestTypeJSBitwiseXorTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_bit_op(
            this as *mut TyperTest,
            JSOperatorBuilder::bitwise_xor(
                &raw mut (*this).base.javascript,
                &feedback_source_with_one_binary_slot(this as *mut TyperTest),
            ),
            Some(bit_xor),
        );
    }
}

pub static TYPER_TEST_TYPE_JS_BITWISE_XOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_js_bitwise_xor_test_test_info() {
    *TYPER_TEST_TYPE_JS_BITWISE_XOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestTypeJSBitwiseXorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TypeJSBitwiseXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    366,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                366,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                366,
            ),
            UniquePtrTyperTestTypeJSBitwiseXorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestTypeJSBitwiseXorTest>>(
                    TestFactoryImplVtable::<TyperTestTypeJSBitwiseXorTest>::new_typer_test_type_js_bitwise_xor_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestTypeJSBitwiseXorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_TYPE_JS_BITWISE_XOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSBitwiseXorTestVtable {
    pub destroy: unsafe fn(*mut TyperTestTypeJSBitwiseXorTest),
    pub delete: unsafe fn(*mut TyperTestTypeJSBitwiseXorTest),
    pub set_up: unsafe fn(*mut TyperTestTypeJSBitwiseXorTest),
    pub tear_down: unsafe fn(*mut TyperTestTypeJSBitwiseXorTest),
    pub test_body: unsafe fn(*mut TyperTestTypeJSBitwiseXorTest),
    pub setup: unsafe fn(*mut TyperTestTypeJSBitwiseXorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_TYPE_JS_BITWISE_XOR_TEST_VTABLE: rt::Const<(rt::VTable<TyperTestTypeJSBitwiseXorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTestTypeJSBitwiseXorTestVtable {
            destroy: TyperTestTypeJSBitwiseXorTest::destroy,
            delete: |p0| unsafe {
                TyperTestTypeJSBitwiseXorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TyperTestTypeJSBitwiseXorTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSShiftLeftTest {
    pub base: TyperTest,
}

impl TyperTestTypeJSShiftLeftTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_bit_op(
            this as *mut TyperTest,
            JSOperatorBuilder::shift_left(
                &raw mut (*this).base.javascript,
                &feedback_source_with_one_binary_slot(this as *mut TyperTest),
            ),
            Some(shift_left),
        );
    }
}

pub static TYPER_TEST_TYPE_JS_SHIFT_LEFT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_js_shift_left_test_test_info() {
    *TYPER_TEST_TYPE_JS_SHIFT_LEFT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestTypeJSShiftLeftTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TypeJSShiftLeft".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    371,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                371,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                371,
            ),
            UniquePtrTyperTestTypeJSShiftLeftTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestTypeJSShiftLeftTest>>(
                    TestFactoryImplVtable::<TyperTestTypeJSShiftLeftTest>::new_typer_test_type_js_shift_left_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestTypeJSShiftLeftTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_TYPE_JS_SHIFT_LEFT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSShiftLeftTestVtable {
    pub destroy: unsafe fn(*mut TyperTestTypeJSShiftLeftTest),
    pub delete: unsafe fn(*mut TyperTestTypeJSShiftLeftTest),
    pub set_up: unsafe fn(*mut TyperTestTypeJSShiftLeftTest),
    pub tear_down: unsafe fn(*mut TyperTestTypeJSShiftLeftTest),
    pub test_body: unsafe fn(*mut TyperTestTypeJSShiftLeftTest),
    pub setup: unsafe fn(*mut TyperTestTypeJSShiftLeftTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_TYPE_JS_SHIFT_LEFT_TEST_VTABLE: rt::Const<(rt::VTable<TyperTestTypeJSShiftLeftTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTestTypeJSShiftLeftTestVtable {
            destroy: TyperTestTypeJSShiftLeftTest::destroy,
            delete: |p0| unsafe {
                TyperTestTypeJSShiftLeftTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TyperTestTypeJSShiftLeftTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSShiftRightTest {
    pub base: TyperTest,
}

impl TyperTestTypeJSShiftRightTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_bit_op(
            this as *mut TyperTest,
            JSOperatorBuilder::shift_right(
                &raw mut (*this).base.javascript,
                &feedback_source_with_one_binary_slot(this as *mut TyperTest),
            ),
            Some(shift_right),
        );
    }
}

pub static TYPER_TEST_TYPE_JS_SHIFT_RIGHT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_js_shift_right_test_test_info() {
    *TYPER_TEST_TYPE_JS_SHIFT_RIGHT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestTypeJSShiftRightTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TypeJSShiftRight".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    376,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                376,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                376,
            ),
            UniquePtrTyperTestTypeJSShiftRightTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestTypeJSShiftRightTest>>(
                    TestFactoryImplVtable::<TyperTestTypeJSShiftRightTest>::new_typer_test_type_js_shift_right_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestTypeJSShiftRightTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_TYPE_JS_SHIFT_RIGHT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSShiftRightTestVtable {
    pub destroy: unsafe fn(*mut TyperTestTypeJSShiftRightTest),
    pub delete: unsafe fn(*mut TyperTestTypeJSShiftRightTest),
    pub set_up: unsafe fn(*mut TyperTestTypeJSShiftRightTest),
    pub tear_down: unsafe fn(*mut TyperTestTypeJSShiftRightTest),
    pub test_body: unsafe fn(*mut TyperTestTypeJSShiftRightTest),
    pub setup: unsafe fn(*mut TyperTestTypeJSShiftRightTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_TYPE_JS_SHIFT_RIGHT_TEST_VTABLE: rt::Const<(rt::VTable<TyperTestTypeJSShiftRightTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTestTypeJSShiftRightTestVtable {
            destroy: TyperTestTypeJSShiftRightTest::destroy,
            delete: |p0| unsafe {
                TyperTestTypeJSShiftRightTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TyperTestTypeJSShiftRightTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSLessThanTest {
    pub base: TyperTest,
}

impl TyperTestTypeJSLessThanTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_compare_op_f64_less(
            this as *mut TyperTest,
            JSOperatorBuilder::less_than(&raw mut (*this).base.javascript, CompareOperationHint::None),
            rt::zeroed!(less<f64>),
        );
    }
}

pub static TYPER_TEST_TYPE_JS_LESS_THAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_js_less_than_test_test_info() {
    *TYPER_TEST_TYPE_JS_LESS_THAN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestTypeJSLessThanTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TypeJSLessThan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    381,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                381,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                381,
            ),
            UniquePtrTyperTestTypeJSLessThanTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestTypeJSLessThanTest>>(
                    TestFactoryImplVtable::<TyperTestTypeJSLessThanTest>::new_typer_test_type_js_less_than_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestTypeJSLessThanTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_TYPE_JS_LESS_THAN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSLessThanTestVtable {
    pub destroy: unsafe fn(*mut TyperTestTypeJSLessThanTest),
    pub delete: unsafe fn(*mut TyperTestTypeJSLessThanTest),
    pub set_up: unsafe fn(*mut TyperTestTypeJSLessThanTest),
    pub tear_down: unsafe fn(*mut TyperTestTypeJSLessThanTest),
    pub test_body: unsafe fn(*mut TyperTestTypeJSLessThanTest),
    pub setup: unsafe fn(*mut TyperTestTypeJSLessThanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_TYPE_JS_LESS_THAN_TEST_VTABLE: rt::Const<(rt::VTable<TyperTestTypeJSLessThanTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTestTypeJSLessThanTestVtable {
            destroy: TyperTestTypeJSLessThanTest::destroy,
            delete: |p0| unsafe {
                TyperTestTypeJSLessThanTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TyperTestTypeJSLessThanTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeNumberLessThanTest {
    pub base: TyperTest,
}

impl TyperTestTypeNumberLessThanTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_compare_op_f64_less(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::number_less_than(&raw mut (*this).base.simplified),
            rt::zeroed!(less<f64>),
        );
    }
}

pub static TYPER_TEST_TYPE_NUMBER_LESS_THAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_number_less_than_test_test_info() {
    *TYPER_TEST_TYPE_NUMBER_LESS_THAN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestTypeNumberLessThanTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TypeNumberLessThan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    386,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                386,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                386,
            ),
            UniquePtrTyperTestTypeNumberLessThanTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestTypeNumberLessThanTest>>(
                    TestFactoryImplVtable::<TyperTestTypeNumberLessThanTest>::new_typer_test_type_number_less_than_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestTypeNumberLessThanTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_TYPE_NUMBER_LESS_THAN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeNumberLessThanTestVtable {
    pub destroy: unsafe fn(*mut TyperTestTypeNumberLessThanTest),
    pub delete: unsafe fn(*mut TyperTestTypeNumberLessThanTest),
    pub set_up: unsafe fn(*mut TyperTestTypeNumberLessThanTest),
    pub tear_down: unsafe fn(*mut TyperTestTypeNumberLessThanTest),
    pub test_body: unsafe fn(*mut TyperTestTypeNumberLessThanTest),
    pub setup: unsafe fn(*mut TyperTestTypeNumberLessThanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_TYPE_NUMBER_LESS_THAN_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestTypeNumberLessThanTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestTypeNumberLessThanTestVtable {
        destroy: TyperTestTypeNumberLessThanTest::destroy,
        delete: |p0| unsafe {
            TyperTestTypeNumberLessThanTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestTypeNumberLessThanTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeSpeculativeNumberLessThanTest {
    pub base: TyperTest,
}

impl TyperTestTypeSpeculativeNumberLessThanTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_compare_op_f64_less(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::speculative_number_less_than(
                &raw mut (*this).base.simplified,
                NumberOperationHint::NumberOrOddball,
            ),
            rt::zeroed!(less<f64>),
        );
    }
}

pub static TYPER_TEST_TYPE_SPECULATIVE_NUMBER_LESS_THAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_speculative_number_less_than_test_test_info() {
    *TYPER_TEST_TYPE_SPECULATIVE_NUMBER_LESS_THAN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestTypeSpeculativeNumberLessThanTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TypeSpeculativeNumberLessThan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    390,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                390,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                390,
            ),
            UniquePtrTyperTestTypeSpeculativeNumberLessThanTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestTypeSpeculativeNumberLessThanTest>>(TestFactoryImplVtable::<TyperTestTypeSpeculativeNumberLessThanTest>::new_typer_test_type_speculative_number_less_than_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestTypeSpeculativeNumberLessThanTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_TYPE_SPECULATIVE_NUMBER_LESS_THAN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeSpeculativeNumberLessThanTestVtable {
    pub destroy: unsafe fn(*mut TyperTestTypeSpeculativeNumberLessThanTest),
    pub delete: unsafe fn(*mut TyperTestTypeSpeculativeNumberLessThanTest),
    pub set_up: unsafe fn(*mut TyperTestTypeSpeculativeNumberLessThanTest),
    pub tear_down: unsafe fn(*mut TyperTestTypeSpeculativeNumberLessThanTest),
    pub test_body: unsafe fn(*mut TyperTestTypeSpeculativeNumberLessThanTest),
    pub setup: unsafe fn(*mut TyperTestTypeSpeculativeNumberLessThanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_TYPE_SPECULATIVE_NUMBER_LESS_THAN_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestTypeSpeculativeNumberLessThanTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestTypeSpeculativeNumberLessThanTestVtable {
        destroy: TyperTestTypeSpeculativeNumberLessThanTest::destroy,
        delete: |p0| unsafe {
            TyperTestTypeSpeculativeNumberLessThanTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestTypeSpeculativeNumberLessThanTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSLessThanOrEqualTest {
    pub base: TyperTest,
}

impl TyperTestTypeJSLessThanOrEqualTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_compare_op_f64_less_equal(
            this as *mut TyperTest,
            JSOperatorBuilder::less_than_or_equal(&raw mut (*this).base.javascript, CompareOperationHint::None),
            rt::zeroed!(less_equal),
        );
    }
}

pub static TYPER_TEST_TYPE_JS_LESS_THAN_OR_EQUAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_js_less_than_or_equal_test_test_info() {
    *TYPER_TEST_TYPE_JS_LESS_THAN_OR_EQUAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestTypeJSLessThanOrEqualTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TypeJSLessThanOrEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    396,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                396,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                396,
            ),
            UniquePtrTyperTestTypeJSLessThanOrEqualTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestTypeJSLessThanOrEqualTest>>(TestFactoryImplVtable::<TyperTestTypeJSLessThanOrEqualTest>::new_typer_test_type_js_less_than_or_equal_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestTypeJSLessThanOrEqualTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_TYPE_JS_LESS_THAN_OR_EQUAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSLessThanOrEqualTestVtable {
    pub destroy: unsafe fn(*mut TyperTestTypeJSLessThanOrEqualTest),
    pub delete: unsafe fn(*mut TyperTestTypeJSLessThanOrEqualTest),
    pub set_up: unsafe fn(*mut TyperTestTypeJSLessThanOrEqualTest),
    pub tear_down: unsafe fn(*mut TyperTestTypeJSLessThanOrEqualTest),
    pub test_body: unsafe fn(*mut TyperTestTypeJSLessThanOrEqualTest),
    pub setup: unsafe fn(*mut TyperTestTypeJSLessThanOrEqualTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_TYPE_JS_LESS_THAN_OR_EQUAL_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestTypeJSLessThanOrEqualTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestTypeJSLessThanOrEqualTestVtable {
        destroy: TyperTestTypeJSLessThanOrEqualTest::destroy,
        delete: |p0| unsafe {
            TyperTestTypeJSLessThanOrEqualTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestTypeJSLessThanOrEqualTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeNumberLessThanOrEqualTest {
    pub base: TyperTest,
}

impl TyperTestTypeNumberLessThanOrEqualTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_compare_op_f64_less_equal(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::number_less_than_or_equal(&raw mut (*this).base.simplified),
            rt::zeroed!(less_equal),
        );
    }
}

pub static TYPER_TEST_TYPE_NUMBER_LESS_THAN_OR_EQUAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_number_less_than_or_equal_test_test_info() {
    *TYPER_TEST_TYPE_NUMBER_LESS_THAN_OR_EQUAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestTypeNumberLessThanOrEqualTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TypeNumberLessThanOrEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    401,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                401,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                401,
            ),
            UniquePtrTyperTestTypeNumberLessThanOrEqualTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestTypeNumberLessThanOrEqualTest>>(TestFactoryImplVtable::<TyperTestTypeNumberLessThanOrEqualTest>::new_typer_test_type_number_less_than_or_equal_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestTypeNumberLessThanOrEqualTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_TYPE_NUMBER_LESS_THAN_OR_EQUAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeNumberLessThanOrEqualTestVtable {
    pub destroy: unsafe fn(*mut TyperTestTypeNumberLessThanOrEqualTest),
    pub delete: unsafe fn(*mut TyperTestTypeNumberLessThanOrEqualTest),
    pub set_up: unsafe fn(*mut TyperTestTypeNumberLessThanOrEqualTest),
    pub tear_down: unsafe fn(*mut TyperTestTypeNumberLessThanOrEqualTest),
    pub test_body: unsafe fn(*mut TyperTestTypeNumberLessThanOrEqualTest),
    pub setup: unsafe fn(*mut TyperTestTypeNumberLessThanOrEqualTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_TYPE_NUMBER_LESS_THAN_OR_EQUAL_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestTypeNumberLessThanOrEqualTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestTypeNumberLessThanOrEqualTestVtable {
        destroy: TyperTestTypeNumberLessThanOrEqualTest::destroy,
        delete: |p0| unsafe {
            TyperTestTypeNumberLessThanOrEqualTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestTypeNumberLessThanOrEqualTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeSpeculativeNumberLessThanOrEqualTest {
    pub base: TyperTest,
}

impl TyperTestTypeSpeculativeNumberLessThanOrEqualTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_compare_op_f64_less_equal(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::speculative_number_less_than_or_equal(
                &raw mut (*this).base.simplified,
                NumberOperationHint::NumberOrOddball,
            ),
            rt::zeroed!(less_equal),
        );
    }
}

pub static TYPER_TEST_TYPE_SPECULATIVE_NUMBER_LESS_THAN_OR_EQUAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_type_speculative_number_less_than_or_equal_test_test_info() {
    *TYPER_TEST_TYPE_SPECULATIVE_NUMBER_LESS_THAN_OR_EQUAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestTypeSpeculativeNumberLessThanOrEqualTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TypeSpeculativeNumberLessThanOrEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    406,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                406,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                406,
            ),
            UniquePtrTyperTestTypeSpeculativeNumberLessThanOrEqualTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestTypeSpeculativeNumberLessThanOrEqualTest>>(TestFactoryImplVtable::<TyperTestTypeSpeculativeNumberLessThanOrEqualTest>::new_typer_test_type_speculative_number_less_than_or_equal_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestTypeSpeculativeNumberLessThanOrEqualTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_TYPE_SPECULATIVE_NUMBER_LESS_THAN_OR_EQUAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeSpeculativeNumberLessThanOrEqualTestVtable {
    pub destroy: unsafe fn(*mut TyperTestTypeSpeculativeNumberLessThanOrEqualTest),
    pub delete: unsafe fn(*mut TyperTestTypeSpeculativeNumberLessThanOrEqualTest),
    pub set_up: unsafe fn(*mut TyperTestTypeSpeculativeNumberLessThanOrEqualTest),
    pub tear_down: unsafe fn(*mut TyperTestTypeSpeculativeNumberLessThanOrEqualTest),
    pub test_body: unsafe fn(*mut TyperTestTypeSpeculativeNumberLessThanOrEqualTest),
    pub setup: unsafe fn(*mut TyperTestTypeSpeculativeNumberLessThanOrEqualTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_TYPE_SPECULATIVE_NUMBER_LESS_THAN_OR_EQUAL_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestTypeSpeculativeNumberLessThanOrEqualTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestTypeSpeculativeNumberLessThanOrEqualTestVtable {
        destroy: TyperTestTypeSpeculativeNumberLessThanOrEqualTest::destroy,
        delete: |p0| unsafe {
            TyperTestTypeSpeculativeNumberLessThanOrEqualTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestTypeSpeculativeNumberLessThanOrEqualTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSGreaterThanTest {
    pub base: TyperTest,
}

impl TyperTestTypeJSGreaterThanTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_compare_op_f64_greater(
            this as *mut TyperTest,
            JSOperatorBuilder::greater_than(&raw mut (*this).base.javascript, CompareOperationHint::None),
            rt::zeroed!(greater<f64>),
        );
    }
}

pub static TYPER_TEST_TYPE_JS_GREATER_THAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_js_greater_than_test_test_info() {
    *TYPER_TEST_TYPE_JS_GREATER_THAN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestTypeJSGreaterThanTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TypeJSGreaterThan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    412,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                412,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                412,
            ),
            UniquePtrTyperTestTypeJSGreaterThanTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestTypeJSGreaterThanTest>>(
                    TestFactoryImplVtable::<TyperTestTypeJSGreaterThanTest>::new_typer_test_type_js_greater_than_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestTypeJSGreaterThanTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_TYPE_JS_GREATER_THAN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSGreaterThanTestVtable {
    pub destroy: unsafe fn(*mut TyperTestTypeJSGreaterThanTest),
    pub delete: unsafe fn(*mut TyperTestTypeJSGreaterThanTest),
    pub set_up: unsafe fn(*mut TyperTestTypeJSGreaterThanTest),
    pub tear_down: unsafe fn(*mut TyperTestTypeJSGreaterThanTest),
    pub test_body: unsafe fn(*mut TyperTestTypeJSGreaterThanTest),
    pub setup: unsafe fn(*mut TyperTestTypeJSGreaterThanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_TYPE_JS_GREATER_THAN_TEST_VTABLE: rt::Const<(rt::VTable<TyperTestTypeJSGreaterThanTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTestTypeJSGreaterThanTestVtable {
            destroy: TyperTestTypeJSGreaterThanTest::destroy,
            delete: |p0| unsafe {
                TyperTestTypeJSGreaterThanTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TyperTestTypeJSGreaterThanTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSGreaterThanOrEqualTest {
    pub base: TyperTest,
}

impl TyperTestTypeJSGreaterThanOrEqualTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_compare_op_f64_greater_equal(
            this as *mut TyperTest,
            JSOperatorBuilder::greater_than_or_equal(&raw mut (*this).base.javascript, CompareOperationHint::None),
            rt::zeroed!(greater_equal),
        );
    }
}

pub static TYPER_TEST_TYPE_JS_GREATER_THAN_OR_EQUAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_js_greater_than_or_equal_test_test_info() {
    *TYPER_TEST_TYPE_JS_GREATER_THAN_OR_EQUAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestTypeJSGreaterThanOrEqualTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TypeJSGreaterThanOrEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    418,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                418,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                418,
            ),
            UniquePtrTyperTestTypeJSGreaterThanOrEqualTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestTypeJSGreaterThanOrEqualTest>>(TestFactoryImplVtable::<TyperTestTypeJSGreaterThanOrEqualTest>::new_typer_test_type_js_greater_than_or_equal_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestTypeJSGreaterThanOrEqualTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_TYPE_JS_GREATER_THAN_OR_EQUAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSGreaterThanOrEqualTestVtable {
    pub destroy: unsafe fn(*mut TyperTestTypeJSGreaterThanOrEqualTest),
    pub delete: unsafe fn(*mut TyperTestTypeJSGreaterThanOrEqualTest),
    pub set_up: unsafe fn(*mut TyperTestTypeJSGreaterThanOrEqualTest),
    pub tear_down: unsafe fn(*mut TyperTestTypeJSGreaterThanOrEqualTest),
    pub test_body: unsafe fn(*mut TyperTestTypeJSGreaterThanOrEqualTest),
    pub setup: unsafe fn(*mut TyperTestTypeJSGreaterThanOrEqualTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_TYPE_JS_GREATER_THAN_OR_EQUAL_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestTypeJSGreaterThanOrEqualTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestTypeJSGreaterThanOrEqualTestVtable {
        destroy: TyperTestTypeJSGreaterThanOrEqualTest::destroy,
        delete: |p0| unsafe {
            TyperTestTypeJSGreaterThanOrEqualTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestTypeJSGreaterThanOrEqualTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSEqualTest {
    pub base: TyperTest,
}

impl TyperTestTypeJSEqualTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_compare_op_f64_equal_to(
            this as *mut TyperTest,
            JSOperatorBuilder::equal(&raw mut (*this).base.javascript, CompareOperationHint::None),
            rt::zeroed!(equal_to<f64>),
        );
    }
}

pub static TYPER_TEST_TYPE_JS_EQUAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_js_equal_test_test_info() {
    *TYPER_TEST_TYPE_JS_EQUAL_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrTyperTestTypeJSEqualTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"TypeJSEqual".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        424,
                    );
                    t_2.live()
                },
                get_type_id_typer_test(),
                SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    424,
                ),
                SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    424,
                ),
                UniquePtrTyperTestTypeJSEqualTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestTypeJSEqualTest>>(
                        TestFactoryImplVtable::<TyperTestTypeJSEqualTest>::new_typer_test_type_js_equal_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TyperTestTypeJSEqualTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_TYPE_JS_EQUAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSEqualTestVtable {
    pub destroy: unsafe fn(*mut TyperTestTypeJSEqualTest),
    pub delete: unsafe fn(*mut TyperTestTypeJSEqualTest),
    pub set_up: unsafe fn(*mut TyperTestTypeJSEqualTest),
    pub tear_down: unsafe fn(*mut TyperTestTypeJSEqualTest),
    pub test_body: unsafe fn(*mut TyperTestTypeJSEqualTest),
    pub setup: unsafe fn(*mut TyperTestTypeJSEqualTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_TYPE_JS_EQUAL_TEST_VTABLE: rt::Const<(rt::VTable<TyperTestTypeJSEqualTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTestTypeJSEqualTestVtable {
            destroy: TyperTestTypeJSEqualTest::destroy,
            delete: |p0| unsafe {
                TyperTestTypeJSEqualTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TyperTestTypeJSEqualTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeNumberEqualTest {
    pub base: TyperTest,
}

impl TyperTestTypeNumberEqualTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_compare_op_f64_equal_to(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::number_equal(&raw mut (*this).base.simplified),
            rt::zeroed!(equal_to<f64>),
        );
    }
}

pub static TYPER_TEST_TYPE_NUMBER_EQUAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_number_equal_test_test_info() {
    *TYPER_TEST_TYPE_NUMBER_EQUAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestTypeNumberEqualTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TypeNumberEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    429,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                429,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                429,
            ),
            UniquePtrTyperTestTypeNumberEqualTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestTypeNumberEqualTest>>(
                    TestFactoryImplVtable::<TyperTestTypeNumberEqualTest>::new_typer_test_type_number_equal_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestTypeNumberEqualTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_TYPE_NUMBER_EQUAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeNumberEqualTestVtable {
    pub destroy: unsafe fn(*mut TyperTestTypeNumberEqualTest),
    pub delete: unsafe fn(*mut TyperTestTypeNumberEqualTest),
    pub set_up: unsafe fn(*mut TyperTestTypeNumberEqualTest),
    pub tear_down: unsafe fn(*mut TyperTestTypeNumberEqualTest),
    pub test_body: unsafe fn(*mut TyperTestTypeNumberEqualTest),
    pub setup: unsafe fn(*mut TyperTestTypeNumberEqualTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_TYPE_NUMBER_EQUAL_TEST_VTABLE: rt::Const<(rt::VTable<TyperTestTypeNumberEqualTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTestTypeNumberEqualTestVtable {
            destroy: TyperTestTypeNumberEqualTest::destroy,
            delete: |p0| unsafe {
                TyperTestTypeNumberEqualTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TyperTestTypeNumberEqualTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeSpeculativeNumberEqualTest {
    pub base: TyperTest,
}

impl TyperTestTypeSpeculativeNumberEqualTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_compare_op_f64_equal_to(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::speculative_number_equal(
                &raw mut (*this).base.simplified,
                NumberOperationHint::NumberOrOddball,
            ),
            rt::zeroed!(equal_to<f64>),
        );
    }
}

pub static TYPER_TEST_TYPE_SPECULATIVE_NUMBER_EQUAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_speculative_number_equal_test_test_info() {
    *TYPER_TEST_TYPE_SPECULATIVE_NUMBER_EQUAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestTypeSpeculativeNumberEqualTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TypeSpeculativeNumberEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    433,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                433,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                433,
            ),
            UniquePtrTyperTestTypeSpeculativeNumberEqualTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestTypeSpeculativeNumberEqualTest>>(TestFactoryImplVtable::<TyperTestTypeSpeculativeNumberEqualTest>::new_typer_test_type_speculative_number_equal_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestTypeSpeculativeNumberEqualTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_TYPE_SPECULATIVE_NUMBER_EQUAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeSpeculativeNumberEqualTestVtable {
    pub destroy: unsafe fn(*mut TyperTestTypeSpeculativeNumberEqualTest),
    pub delete: unsafe fn(*mut TyperTestTypeSpeculativeNumberEqualTest),
    pub set_up: unsafe fn(*mut TyperTestTypeSpeculativeNumberEqualTest),
    pub tear_down: unsafe fn(*mut TyperTestTypeSpeculativeNumberEqualTest),
    pub test_body: unsafe fn(*mut TyperTestTypeSpeculativeNumberEqualTest),
    pub setup: unsafe fn(*mut TyperTestTypeSpeculativeNumberEqualTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_TYPE_SPECULATIVE_NUMBER_EQUAL_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestTypeSpeculativeNumberEqualTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestTypeSpeculativeNumberEqualTestVtable {
        destroy: TyperTestTypeSpeculativeNumberEqualTest::destroy,
        delete: |p0| unsafe {
            TyperTestTypeSpeculativeNumberEqualTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestTypeSpeculativeNumberEqualTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// For numbers there's no difference between strict and non-strict equality.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSStrictEqualTest {
    pub base: TyperTest,
}

impl TyperTestTypeJSStrictEqualTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_compare_op_f64_equal_to(
            this as *mut TyperTest,
            JSOperatorBuilder::strict_equal(&raw mut (*this).base.javascript, CompareOperationHint::None),
            rt::zeroed!(equal_to<f64>),
        );
    }
}

pub static TYPER_TEST_TYPE_JS_STRICT_EQUAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_js_strict_equal_test_test_info() {
    *TYPER_TEST_TYPE_JS_STRICT_EQUAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestTypeJSStrictEqualTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TypeJSStrictEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    440,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                440,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                440,
            ),
            UniquePtrTyperTestTypeJSStrictEqualTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestTypeJSStrictEqualTest>>(
                    TestFactoryImplVtable::<TyperTestTypeJSStrictEqualTest>::new_typer_test_type_js_strict_equal_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestTypeJSStrictEqualTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_TYPE_JS_STRICT_EQUAL_TEST_VTABLE.0.0.slots as *const rt::Table;
        // For numbers there's no difference between strict and non-strict equality.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSStrictEqualTestVtable {
    pub destroy: unsafe fn(*mut TyperTestTypeJSStrictEqualTest),
    pub delete: unsafe fn(*mut TyperTestTypeJSStrictEqualTest),
    pub set_up: unsafe fn(*mut TyperTestTypeJSStrictEqualTest),
    pub tear_down: unsafe fn(*mut TyperTestTypeJSStrictEqualTest),
    pub test_body: unsafe fn(*mut TyperTestTypeJSStrictEqualTest),
    pub setup: unsafe fn(*mut TyperTestTypeJSStrictEqualTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_TYPE_JS_STRICT_EQUAL_TEST_VTABLE: rt::Const<(rt::VTable<TyperTestTypeJSStrictEqualTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTestTypeJSStrictEqualTestVtable {
            destroy: TyperTestTypeJSStrictEqualTest::destroy,
            delete: |p0| unsafe {
                TyperTestTypeJSStrictEqualTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TyperTestTypeJSStrictEqualTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityToLengthTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityToLengthTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_unary_monotonicity_operator(
            this as *mut TyperTest,
            JSOperatorBuilder::to_length(&raw mut (*this).base.javascript),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_TO_LENGTH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_to_length_test_test_info() {
    *TYPER_TEST_MONOTONICITY_TO_LENGTH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityToLengthTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_ToLength".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    453,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                453,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                453,
            ),
            UniquePtrTyperTestMonotonicityToLengthTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityToLengthTest>>(TestFactoryImplVtable::<TyperTestMonotonicityToLengthTest>::new_typer_test_monotonicity_to_length_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityToLengthTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_TO_LENGTH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityToLengthTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityToLengthTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityToLengthTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityToLengthTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityToLengthTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityToLengthTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityToLengthTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_TO_LENGTH_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityToLengthTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityToLengthTestVtable {
        destroy: TyperTestMonotonicityToLengthTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityToLengthTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityToLengthTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityToNameTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityToNameTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_unary_monotonicity_operator(
            this as *mut TyperTest,
            JSOperatorBuilder::to_name(&raw mut (*this).base.javascript),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_TO_NAME_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_to_name_test_test_info() {
    *TYPER_TEST_MONOTONICITY_TO_NAME_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityToNameTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_ToName".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    454,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                454,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                454,
            ),
            UniquePtrTyperTestMonotonicityToNameTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityToNameTest>>(
                    TestFactoryImplVtable::<TyperTestMonotonicityToNameTest>::new_typer_test_monotonicity_to_name_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityToNameTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_TO_NAME_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityToNameTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityToNameTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityToNameTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityToNameTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityToNameTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityToNameTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityToNameTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_TO_NAME_TEST_VTABLE: rt::Const<
    (rt::VTable<TyperTestMonotonicityToNameTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityToNameTestVtable {
        destroy: TyperTestMonotonicityToNameTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityToNameTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityToNameTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityToNumberTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityToNumberTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_unary_monotonicity_operator(
            this as *mut TyperTest,
            JSOperatorBuilder::to_number(&raw mut (*this).base.javascript),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_TO_NUMBER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_to_number_test_test_info() {
    *TYPER_TEST_MONOTONICITY_TO_NUMBER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityToNumberTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_ToNumber".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    455,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                455,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                455,
            ),
            UniquePtrTyperTestMonotonicityToNumberTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityToNumberTest>>(TestFactoryImplVtable::<TyperTestMonotonicityToNumberTest>::new_typer_test_monotonicity_to_number_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityToNumberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_TO_NUMBER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityToNumberTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityToNumberTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityToNumberTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityToNumberTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityToNumberTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityToNumberTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityToNumberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_TO_NUMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityToNumberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityToNumberTestVtable {
        destroy: TyperTestMonotonicityToNumberTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityToNumberTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityToNumberTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityToObjectTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityToObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_unary_monotonicity_operator(
            this as *mut TyperTest,
            JSOperatorBuilder::to_object(&raw mut (*this).base.javascript),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_TO_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_to_object_test_test_info() {
    *TYPER_TEST_MONOTONICITY_TO_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityToObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_ToObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    456,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                456,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                456,
            ),
            UniquePtrTyperTestMonotonicityToObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityToObjectTest>>(TestFactoryImplVtable::<TyperTestMonotonicityToObjectTest>::new_typer_test_monotonicity_to_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityToObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_TO_OBJECT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityToObjectTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityToObjectTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityToObjectTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityToObjectTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityToObjectTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityToObjectTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityToObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_TO_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityToObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityToObjectTestVtable {
        destroy: TyperTestMonotonicityToObjectTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityToObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityToObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityToStringTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityToStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_unary_monotonicity_operator(
            this as *mut TyperTest,
            JSOperatorBuilder::to_string(&raw mut (*this).base.javascript),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_TO_STRING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_to_string_test_test_info() {
    *TYPER_TEST_MONOTONICITY_TO_STRING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityToStringTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_ToString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    457,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                457,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                457,
            ),
            UniquePtrTyperTestMonotonicityToStringTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityToStringTest>>(TestFactoryImplVtable::<TyperTestMonotonicityToStringTest>::new_typer_test_monotonicity_to_string_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityToStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_TO_STRING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityToStringTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityToStringTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityToStringTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityToStringTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityToStringTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityToStringTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityToStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_TO_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityToStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityToStringTestVtable {
        destroy: TyperTestMonotonicityToStringTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityToStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityToStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityEqualTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityEqualTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            JSOperatorBuilder::equal(&raw mut (*this).base.javascript, CompareOperationHint::None),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_EQUAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_equal_test_test_info() {
    *TYPER_TEST_MONOTONICITY_EQUAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityEqualTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Equal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    465,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                465,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                465,
            ),
            UniquePtrTyperTestMonotonicityEqualTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityEqualTest>>(
                    TestFactoryImplVtable::<TyperTestMonotonicityEqualTest>::new_typer_test_monotonicity_equal_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityEqualTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_EQUAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityEqualTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityEqualTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityEqualTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityEqualTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityEqualTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityEqualTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityEqualTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_EQUAL_TEST_VTABLE: rt::Const<(rt::VTable<TyperTestMonotonicityEqualTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTestMonotonicityEqualTestVtable {
            destroy: TyperTestMonotonicityEqualTest::destroy,
            delete: |p0| unsafe {
                TyperTestMonotonicityEqualTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TyperTestMonotonicityEqualTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityStrictEqualTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityStrictEqualTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            JSOperatorBuilder::strict_equal(&raw mut (*this).base.javascript, CompareOperationHint::None),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_STRICT_EQUAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_strict_equal_test_test_info() {
    *TYPER_TEST_MONOTONICITY_STRICT_EQUAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityStrictEqualTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_StrictEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    466,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                466,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                466,
            ),
            UniquePtrTyperTestMonotonicityStrictEqualTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityStrictEqualTest>>(TestFactoryImplVtable::<TyperTestMonotonicityStrictEqualTest>::new_typer_test_monotonicity_strict_equal_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityStrictEqualTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_STRICT_EQUAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityStrictEqualTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityStrictEqualTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityStrictEqualTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityStrictEqualTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityStrictEqualTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityStrictEqualTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityStrictEqualTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_STRICT_EQUAL_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityStrictEqualTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityStrictEqualTestVtable {
        destroy: TyperTestMonotonicityStrictEqualTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityStrictEqualTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityStrictEqualTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityLessThanTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityLessThanTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            JSOperatorBuilder::less_than(&raw mut (*this).base.javascript, CompareOperationHint::None),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_LESS_THAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_less_than_test_test_info() {
    *TYPER_TEST_MONOTONICITY_LESS_THAN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityLessThanTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_LessThan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    467,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                467,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                467,
            ),
            UniquePtrTyperTestMonotonicityLessThanTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityLessThanTest>>(TestFactoryImplVtable::<TyperTestMonotonicityLessThanTest>::new_typer_test_monotonicity_less_than_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityLessThanTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_LESS_THAN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityLessThanTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityLessThanTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityLessThanTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityLessThanTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityLessThanTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityLessThanTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityLessThanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_LESS_THAN_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityLessThanTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityLessThanTestVtable {
        destroy: TyperTestMonotonicityLessThanTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityLessThanTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityLessThanTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityGreaterThanTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityGreaterThanTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            JSOperatorBuilder::greater_than(&raw mut (*this).base.javascript, CompareOperationHint::None),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_GREATER_THAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_greater_than_test_test_info() {
    *TYPER_TEST_MONOTONICITY_GREATER_THAN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityGreaterThanTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_GreaterThan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    468,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                468,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                468,
            ),
            UniquePtrTyperTestMonotonicityGreaterThanTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityGreaterThanTest>>(TestFactoryImplVtable::<TyperTestMonotonicityGreaterThanTest>::new_typer_test_monotonicity_greater_than_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityGreaterThanTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_GREATER_THAN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityGreaterThanTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityGreaterThanTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityGreaterThanTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityGreaterThanTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityGreaterThanTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityGreaterThanTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityGreaterThanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_GREATER_THAN_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityGreaterThanTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityGreaterThanTestVtable {
        destroy: TyperTestMonotonicityGreaterThanTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityGreaterThanTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityGreaterThanTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityLessThanOrEqualTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityLessThanOrEqualTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            JSOperatorBuilder::less_than_or_equal(&raw mut (*this).base.javascript, CompareOperationHint::None),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_LESS_THAN_OR_EQUAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_less_than_or_equal_test_test_info() {
    *TYPER_TEST_MONOTONICITY_LESS_THAN_OR_EQUAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityLessThanOrEqualTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_LessThanOrEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    469,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                469,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                469,
            ),
            UniquePtrTyperTestMonotonicityLessThanOrEqualTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityLessThanOrEqualTest>>(TestFactoryImplVtable::<TyperTestMonotonicityLessThanOrEqualTest>::new_typer_test_monotonicity_less_than_or_equal_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityLessThanOrEqualTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_LESS_THAN_OR_EQUAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityLessThanOrEqualTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityLessThanOrEqualTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityLessThanOrEqualTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityLessThanOrEqualTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityLessThanOrEqualTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityLessThanOrEqualTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityLessThanOrEqualTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_LESS_THAN_OR_EQUAL_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityLessThanOrEqualTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityLessThanOrEqualTestVtable {
        destroy: TyperTestMonotonicityLessThanOrEqualTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityLessThanOrEqualTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityLessThanOrEqualTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityGreaterThanOrEqualTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityGreaterThanOrEqualTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            JSOperatorBuilder::greater_than_or_equal(&raw mut (*this).base.javascript, CompareOperationHint::None),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_GREATER_THAN_OR_EQUAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_greater_than_or_equal_test_test_info() {
    *TYPER_TEST_MONOTONICITY_GREATER_THAN_OR_EQUAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityGreaterThanOrEqualTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_GreaterThanOrEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    470,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                470,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                470,
            ),
            UniquePtrTyperTestMonotonicityGreaterThanOrEqualTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityGreaterThanOrEqualTest>>(TestFactoryImplVtable::<TyperTestMonotonicityGreaterThanOrEqualTest>::new_typer_test_monotonicity_greater_than_or_equal_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityGreaterThanOrEqualTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_GREATER_THAN_OR_EQUAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityGreaterThanOrEqualTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityGreaterThanOrEqualTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityGreaterThanOrEqualTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityGreaterThanOrEqualTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityGreaterThanOrEqualTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityGreaterThanOrEqualTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityGreaterThanOrEqualTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_GREATER_THAN_OR_EQUAL_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityGreaterThanOrEqualTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityGreaterThanOrEqualTestVtable {
        destroy: TyperTestMonotonicityGreaterThanOrEqualTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityGreaterThanOrEqualTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityGreaterThanOrEqualTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityAddTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            JSOperatorBuilder::add(
                &raw mut (*this).base.javascript,
                &feedback_source_with_one_binary_slot(this as *mut TyperTest),
            ),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_add_test_test_info() {
    *TYPER_TEST_MONOTONICITY_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Add".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    479,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                479,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                479,
            ),
            UniquePtrTyperTestMonotonicityAddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityAddTest>>(
                    TestFactoryImplVtable::<TyperTestMonotonicityAddTest>::new_typer_test_monotonicity_add_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_ADD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityAddTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityAddTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityAddTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityAddTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityAddTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityAddTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_ADD_TEST_VTABLE: rt::Const<(rt::VTable<TyperTestMonotonicityAddTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTestMonotonicityAddTestVtable {
            destroy: TyperTestMonotonicityAddTest::destroy,
            delete: |p0| unsafe {
                TyperTestMonotonicityAddTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TyperTestMonotonicityAddTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityBitwiseAndTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityBitwiseAndTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            JSOperatorBuilder::bitwise_and(
                &raw mut (*this).base.javascript,
                &feedback_source_with_one_binary_slot(this as *mut TyperTest),
            ),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_BITWISE_AND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_bitwise_and_test_test_info() {
    *TYPER_TEST_MONOTONICITY_BITWISE_AND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityBitwiseAndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_BitwiseAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    480,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                480,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                480,
            ),
            UniquePtrTyperTestMonotonicityBitwiseAndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityBitwiseAndTest>>(TestFactoryImplVtable::<TyperTestMonotonicityBitwiseAndTest>::new_typer_test_monotonicity_bitwise_and_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityBitwiseAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_BITWISE_AND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityBitwiseAndTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityBitwiseAndTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityBitwiseAndTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityBitwiseAndTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityBitwiseAndTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityBitwiseAndTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityBitwiseAndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_BITWISE_AND_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityBitwiseAndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityBitwiseAndTestVtable {
        destroy: TyperTestMonotonicityBitwiseAndTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityBitwiseAndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityBitwiseAndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityBitwiseOrTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityBitwiseOrTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            JSOperatorBuilder::bitwise_or(
                &raw mut (*this).base.javascript,
                &feedback_source_with_one_binary_slot(this as *mut TyperTest),
            ),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_BITWISE_OR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_bitwise_or_test_test_info() {
    *TYPER_TEST_MONOTONICITY_BITWISE_OR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityBitwiseOrTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_BitwiseOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                481,
            ),
            UniquePtrTyperTestMonotonicityBitwiseOrTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityBitwiseOrTest>>(TestFactoryImplVtable::<TyperTestMonotonicityBitwiseOrTest>::new_typer_test_monotonicity_bitwise_or_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityBitwiseOrTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_BITWISE_OR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityBitwiseOrTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityBitwiseOrTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityBitwiseOrTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityBitwiseOrTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityBitwiseOrTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityBitwiseOrTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityBitwiseOrTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_BITWISE_OR_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityBitwiseOrTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityBitwiseOrTestVtable {
        destroy: TyperTestMonotonicityBitwiseOrTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityBitwiseOrTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityBitwiseOrTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityBitwiseXorTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityBitwiseXorTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            JSOperatorBuilder::bitwise_xor(
                &raw mut (*this).base.javascript,
                &feedback_source_with_one_binary_slot(this as *mut TyperTest),
            ),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_BITWISE_XOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_bitwise_xor_test_test_info() {
    *TYPER_TEST_MONOTONICITY_BITWISE_XOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityBitwiseXorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_BitwiseXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    482,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                482,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                482,
            ),
            UniquePtrTyperTestMonotonicityBitwiseXorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityBitwiseXorTest>>(TestFactoryImplVtable::<TyperTestMonotonicityBitwiseXorTest>::new_typer_test_monotonicity_bitwise_xor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityBitwiseXorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_BITWISE_XOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityBitwiseXorTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityBitwiseXorTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityBitwiseXorTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityBitwiseXorTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityBitwiseXorTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityBitwiseXorTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityBitwiseXorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_BITWISE_XOR_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityBitwiseXorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityBitwiseXorTestVtable {
        destroy: TyperTestMonotonicityBitwiseXorTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityBitwiseXorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityBitwiseXorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityDivideTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityDivideTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            JSOperatorBuilder::divide(
                &raw mut (*this).base.javascript,
                &feedback_source_with_one_binary_slot(this as *mut TyperTest),
            ),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_DIVIDE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_divide_test_test_info() {
    *TYPER_TEST_MONOTONICITY_DIVIDE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityDivideTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Divide".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    483,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                483,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                483,
            ),
            UniquePtrTyperTestMonotonicityDivideTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityDivideTest>>(
                    TestFactoryImplVtable::<TyperTestMonotonicityDivideTest>::new_typer_test_monotonicity_divide_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityDivideTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_DIVIDE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityDivideTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityDivideTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityDivideTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityDivideTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityDivideTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityDivideTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityDivideTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_DIVIDE_TEST_VTABLE: rt::Const<(rt::VTable<TyperTestMonotonicityDivideTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTestMonotonicityDivideTestVtable {
            destroy: TyperTestMonotonicityDivideTest::destroy,
            delete: |p0| unsafe {
                TyperTestMonotonicityDivideTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TyperTestMonotonicityDivideTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityModulusTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityModulusTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            JSOperatorBuilder::modulus(
                &raw mut (*this).base.javascript,
                &feedback_source_with_one_binary_slot(this as *mut TyperTest),
            ),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_MODULUS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_modulus_test_test_info() {
    *TYPER_TEST_MONOTONICITY_MODULUS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityModulusTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Modulus".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    484,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                484,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                484,
            ),
            UniquePtrTyperTestMonotonicityModulusTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityModulusTest>>(
                    TestFactoryImplVtable::<TyperTestMonotonicityModulusTest>::new_typer_test_monotonicity_modulus_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityModulusTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_MODULUS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityModulusTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityModulusTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityModulusTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityModulusTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityModulusTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityModulusTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityModulusTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_MODULUS_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityModulusTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityModulusTestVtable {
        destroy: TyperTestMonotonicityModulusTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityModulusTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityModulusTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityMultiplyTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityMultiplyTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            JSOperatorBuilder::multiply(
                &raw mut (*this).base.javascript,
                &feedback_source_with_one_binary_slot(this as *mut TyperTest),
            ),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_MULTIPLY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_multiply_test_test_info() {
    *TYPER_TEST_MONOTONICITY_MULTIPLY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityMultiplyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Multiply".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    485,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                485,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                485,
            ),
            UniquePtrTyperTestMonotonicityMultiplyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityMultiplyTest>>(TestFactoryImplVtable::<TyperTestMonotonicityMultiplyTest>::new_typer_test_monotonicity_multiply_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityMultiplyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_MULTIPLY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityMultiplyTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityMultiplyTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityMultiplyTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityMultiplyTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityMultiplyTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityMultiplyTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityMultiplyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_MULTIPLY_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityMultiplyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityMultiplyTestVtable {
        destroy: TyperTestMonotonicityMultiplyTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityMultiplyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityMultiplyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityShiftLeftTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityShiftLeftTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            JSOperatorBuilder::shift_left(
                &raw mut (*this).base.javascript,
                &feedback_source_with_one_binary_slot(this as *mut TyperTest),
            ),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SHIFT_LEFT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_shift_left_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SHIFT_LEFT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityShiftLeftTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_ShiftLeft".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    486,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                486,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                486,
            ),
            UniquePtrTyperTestMonotonicityShiftLeftTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityShiftLeftTest>>(TestFactoryImplVtable::<TyperTestMonotonicityShiftLeftTest>::new_typer_test_monotonicity_shift_left_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityShiftLeftTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_SHIFT_LEFT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityShiftLeftTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityShiftLeftTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityShiftLeftTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityShiftLeftTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityShiftLeftTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityShiftLeftTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityShiftLeftTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_SHIFT_LEFT_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityShiftLeftTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityShiftLeftTestVtable {
        destroy: TyperTestMonotonicityShiftLeftTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityShiftLeftTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityShiftLeftTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityShiftRightTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityShiftRightTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            JSOperatorBuilder::shift_right(
                &raw mut (*this).base.javascript,
                &feedback_source_with_one_binary_slot(this as *mut TyperTest),
            ),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SHIFT_RIGHT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_shift_right_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SHIFT_RIGHT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityShiftRightTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_ShiftRight".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    487,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                487,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                487,
            ),
            UniquePtrTyperTestMonotonicityShiftRightTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityShiftRightTest>>(TestFactoryImplVtable::<TyperTestMonotonicityShiftRightTest>::new_typer_test_monotonicity_shift_right_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityShiftRightTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_SHIFT_RIGHT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityShiftRightTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityShiftRightTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityShiftRightTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityShiftRightTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityShiftRightTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityShiftRightTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityShiftRightTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_SHIFT_RIGHT_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityShiftRightTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityShiftRightTestVtable {
        destroy: TyperTestMonotonicityShiftRightTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityShiftRightTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityShiftRightTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityShiftRightLogicalTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityShiftRightLogicalTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            JSOperatorBuilder::shift_right_logical(
                &raw mut (*this).base.javascript,
                &feedback_source_with_one_binary_slot(this as *mut TyperTest),
            ),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SHIFT_RIGHT_LOGICAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_shift_right_logical_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SHIFT_RIGHT_LOGICAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityShiftRightLogicalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_ShiftRightLogical".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    488,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                488,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                488,
            ),
            UniquePtrTyperTestMonotonicityShiftRightLogicalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityShiftRightLogicalTest>>(TestFactoryImplVtable::<TyperTestMonotonicityShiftRightLogicalTest>::new_typer_test_monotonicity_shift_right_logical_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityShiftRightLogicalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_SHIFT_RIGHT_LOGICAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityShiftRightLogicalTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityShiftRightLogicalTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityShiftRightLogicalTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityShiftRightLogicalTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityShiftRightLogicalTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityShiftRightLogicalTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityShiftRightLogicalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_SHIFT_RIGHT_LOGICAL_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityShiftRightLogicalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityShiftRightLogicalTestVtable {
        destroy: TyperTestMonotonicityShiftRightLogicalTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityShiftRightLogicalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityShiftRightLogicalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySubtractTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicitySubtractTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            JSOperatorBuilder::subtract(
                &raw mut (*this).base.javascript,
                &feedback_source_with_one_binary_slot(this as *mut TyperTest),
            ),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SUBTRACT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_subtract_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SUBTRACT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicitySubtractTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Subtract".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    489,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                489,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                489,
            ),
            UniquePtrTyperTestMonotonicitySubtractTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicitySubtractTest>>(TestFactoryImplVtable::<TyperTestMonotonicitySubtractTest>::new_typer_test_monotonicity_subtract_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicitySubtractTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_SUBTRACT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySubtractTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicitySubtractTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicitySubtractTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicitySubtractTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicitySubtractTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicitySubtractTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicitySubtractTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_SUBTRACT_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicitySubtractTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicitySubtractTestVtable {
        destroy: TyperTestMonotonicitySubtractTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicitySubtractTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicitySubtractTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityInstanceOfTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityInstanceOfTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            JSOperatorBuilder::instance_of(&raw mut (*this).base.javascript, &FeedbackSource::new()),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_INSTANCE_OF_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_instance_of_test_test_info() {
    *TYPER_TEST_MONOTONICITY_INSTANCE_OF_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityInstanceOfTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_InstanceOf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    492,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                492,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                492,
            ),
            UniquePtrTyperTestMonotonicityInstanceOfTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityInstanceOfTest>>(TestFactoryImplVtable::<TyperTestMonotonicityInstanceOfTest>::new_typer_test_monotonicity_instance_of_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityInstanceOfTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_INSTANCE_OF_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityInstanceOfTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityInstanceOfTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityInstanceOfTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityInstanceOfTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityInstanceOfTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityInstanceOfTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityInstanceOfTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_INSTANCE_OF_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityInstanceOfTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityInstanceOfTestVtable {
        destroy: TyperTestMonotonicityInstanceOfTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityInstanceOfTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityInstanceOfTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOrdinaryHasInstanceTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOrdinaryHasInstanceTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            JSOperatorBuilder::ordinary_has_instance(&raw mut (*this).base.javascript),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_ORDINARY_HAS_INSTANCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_ordinary_has_instance_test_test_info() {
    *TYPER_TEST_MONOTONICITY_ORDINARY_HAS_INSTANCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOrdinaryHasInstanceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_OrdinaryHasInstance".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    496,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                496,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                496,
            ),
            UniquePtrTyperTestMonotonicityOrdinaryHasInstanceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOrdinaryHasInstanceTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOrdinaryHasInstanceTest>::new_typer_test_monotonicity_ordinary_has_instance_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityOrdinaryHasInstanceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_ORDINARY_HAS_INSTANCE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOrdinaryHasInstanceTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOrdinaryHasInstanceTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOrdinaryHasInstanceTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOrdinaryHasInstanceTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOrdinaryHasInstanceTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOrdinaryHasInstanceTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOrdinaryHasInstanceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_ORDINARY_HAS_INSTANCE_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOrdinaryHasInstanceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOrdinaryHasInstanceTestVtable {
        destroy: TyperTestMonotonicityOrdinaryHasInstanceTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOrdinaryHasInstanceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOrdinaryHasInstanceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityObjectIsDetectableCallableTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityObjectIsDetectableCallableTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_unary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::object_is_detectable_callable(&raw mut (*this).base.simplified),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_OBJECT_IS_DETECTABLE_CALLABLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_object_is_detectable_callable_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OBJECT_IS_DETECTABLE_CALLABLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityObjectIsDetectableCallableTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_ObjectIsDetectableCallable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    505,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                505,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                505,
            ),
            UniquePtrTyperTestMonotonicityObjectIsDetectableCallableTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityObjectIsDetectableCallableTest>>(TestFactoryImplVtable::<TyperTestMonotonicityObjectIsDetectableCallableTest>::new_typer_test_monotonicity_object_is_detectable_callable_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityObjectIsDetectableCallableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OBJECT_IS_DETECTABLE_CALLABLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityObjectIsDetectableCallableTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityObjectIsDetectableCallableTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityObjectIsDetectableCallableTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityObjectIsDetectableCallableTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityObjectIsDetectableCallableTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityObjectIsDetectableCallableTest),
    pub setup:
        unsafe fn(*mut TyperTestMonotonicityObjectIsDetectableCallableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OBJECT_IS_DETECTABLE_CALLABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityObjectIsDetectableCallableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityObjectIsDetectableCallableTestVtable {
        destroy: TyperTestMonotonicityObjectIsDetectableCallableTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityObjectIsDetectableCallableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityObjectIsDetectableCallableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityObjectIsNaNTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityObjectIsNaNTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_unary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::object_is_nan(&raw mut (*this).base.simplified),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_OBJECT_IS_NAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_object_is_nan_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OBJECT_IS_NAN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityObjectIsNaNTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_ObjectIsNaN".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    506,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                506,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                506,
            ),
            UniquePtrTyperTestMonotonicityObjectIsNaNTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityObjectIsNaNTest>>(TestFactoryImplVtable::<TyperTestMonotonicityObjectIsNaNTest>::new_typer_test_monotonicity_object_is_nan_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityObjectIsNaNTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OBJECT_IS_NAN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityObjectIsNaNTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityObjectIsNaNTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityObjectIsNaNTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityObjectIsNaNTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityObjectIsNaNTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityObjectIsNaNTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityObjectIsNaNTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OBJECT_IS_NAN_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityObjectIsNaNTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityObjectIsNaNTestVtable {
        destroy: TyperTestMonotonicityObjectIsNaNTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityObjectIsNaNTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityObjectIsNaNTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityObjectIsNonCallableTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityObjectIsNonCallableTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_unary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::object_is_non_callable(&raw mut (*this).base.simplified),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_OBJECT_IS_NON_CALLABLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_object_is_non_callable_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OBJECT_IS_NON_CALLABLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityObjectIsNonCallableTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_ObjectIsNonCallable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    507,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                507,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                507,
            ),
            UniquePtrTyperTestMonotonicityObjectIsNonCallableTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityObjectIsNonCallableTest>>(TestFactoryImplVtable::<TyperTestMonotonicityObjectIsNonCallableTest>::new_typer_test_monotonicity_object_is_non_callable_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityObjectIsNonCallableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OBJECT_IS_NON_CALLABLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityObjectIsNonCallableTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityObjectIsNonCallableTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityObjectIsNonCallableTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityObjectIsNonCallableTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityObjectIsNonCallableTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityObjectIsNonCallableTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityObjectIsNonCallableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OBJECT_IS_NON_CALLABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityObjectIsNonCallableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityObjectIsNonCallableTestVtable {
        destroy: TyperTestMonotonicityObjectIsNonCallableTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityObjectIsNonCallableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityObjectIsNonCallableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityObjectIsNumberTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityObjectIsNumberTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_unary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::object_is_number(&raw mut (*this).base.simplified),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_OBJECT_IS_NUMBER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_object_is_number_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OBJECT_IS_NUMBER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityObjectIsNumberTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_ObjectIsNumber".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    508,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                508,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                508,
            ),
            UniquePtrTyperTestMonotonicityObjectIsNumberTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityObjectIsNumberTest>>(TestFactoryImplVtable::<TyperTestMonotonicityObjectIsNumberTest>::new_typer_test_monotonicity_object_is_number_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityObjectIsNumberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OBJECT_IS_NUMBER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityObjectIsNumberTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityObjectIsNumberTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityObjectIsNumberTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityObjectIsNumberTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityObjectIsNumberTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityObjectIsNumberTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityObjectIsNumberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OBJECT_IS_NUMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityObjectIsNumberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityObjectIsNumberTestVtable {
        destroy: TyperTestMonotonicityObjectIsNumberTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityObjectIsNumberTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityObjectIsNumberTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityObjectIsReceiverTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityObjectIsReceiverTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_unary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::object_is_receiver(&raw mut (*this).base.simplified),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_OBJECT_IS_RECEIVER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_object_is_receiver_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OBJECT_IS_RECEIVER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityObjectIsReceiverTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_ObjectIsReceiver".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    509,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                509,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                509,
            ),
            UniquePtrTyperTestMonotonicityObjectIsReceiverTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityObjectIsReceiverTest>>(TestFactoryImplVtable::<TyperTestMonotonicityObjectIsReceiverTest>::new_typer_test_monotonicity_object_is_receiver_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityObjectIsReceiverTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OBJECT_IS_RECEIVER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityObjectIsReceiverTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityObjectIsReceiverTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityObjectIsReceiverTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityObjectIsReceiverTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityObjectIsReceiverTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityObjectIsReceiverTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityObjectIsReceiverTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OBJECT_IS_RECEIVER_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityObjectIsReceiverTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityObjectIsReceiverTestVtable {
        destroy: TyperTestMonotonicityObjectIsReceiverTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityObjectIsReceiverTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityObjectIsReceiverTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityObjectIsSmiTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityObjectIsSmiTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_unary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::object_is_smi(&raw mut (*this).base.simplified),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_OBJECT_IS_SMI_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_object_is_smi_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OBJECT_IS_SMI_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityObjectIsSmiTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_ObjectIsSmi".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    510,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                510,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                510,
            ),
            UniquePtrTyperTestMonotonicityObjectIsSmiTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityObjectIsSmiTest>>(TestFactoryImplVtable::<TyperTestMonotonicityObjectIsSmiTest>::new_typer_test_monotonicity_object_is_smi_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityObjectIsSmiTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OBJECT_IS_SMI_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityObjectIsSmiTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityObjectIsSmiTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityObjectIsSmiTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityObjectIsSmiTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityObjectIsSmiTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityObjectIsSmiTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityObjectIsSmiTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OBJECT_IS_SMI_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityObjectIsSmiTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityObjectIsSmiTestVtable {
        destroy: TyperTestMonotonicityObjectIsSmiTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityObjectIsSmiTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityObjectIsSmiTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityObjectIsStringTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityObjectIsStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_unary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::object_is_string(&raw mut (*this).base.simplified),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_OBJECT_IS_STRING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_object_is_string_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OBJECT_IS_STRING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityObjectIsStringTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_ObjectIsString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    511,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                511,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                511,
            ),
            UniquePtrTyperTestMonotonicityObjectIsStringTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityObjectIsStringTest>>(TestFactoryImplVtable::<TyperTestMonotonicityObjectIsStringTest>::new_typer_test_monotonicity_object_is_string_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityObjectIsStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OBJECT_IS_STRING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityObjectIsStringTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityObjectIsStringTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityObjectIsStringTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityObjectIsStringTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityObjectIsStringTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityObjectIsStringTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityObjectIsStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OBJECT_IS_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityObjectIsStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityObjectIsStringTestVtable {
        destroy: TyperTestMonotonicityObjectIsStringTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityObjectIsStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityObjectIsStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityObjectIsSymbolTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityObjectIsSymbolTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_unary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::object_is_symbol(&raw mut (*this).base.simplified),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_OBJECT_IS_SYMBOL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_object_is_symbol_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OBJECT_IS_SYMBOL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityObjectIsSymbolTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_ObjectIsSymbol".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    512,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                512,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                512,
            ),
            UniquePtrTyperTestMonotonicityObjectIsSymbolTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityObjectIsSymbolTest>>(TestFactoryImplVtable::<TyperTestMonotonicityObjectIsSymbolTest>::new_typer_test_monotonicity_object_is_symbol_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityObjectIsSymbolTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OBJECT_IS_SYMBOL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityObjectIsSymbolTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityObjectIsSymbolTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityObjectIsSymbolTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityObjectIsSymbolTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityObjectIsSymbolTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityObjectIsSymbolTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityObjectIsSymbolTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OBJECT_IS_SYMBOL_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityObjectIsSymbolTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityObjectIsSymbolTestVtable {
        destroy: TyperTestMonotonicityObjectIsSymbolTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityObjectIsSymbolTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityObjectIsSymbolTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityObjectIsUndetectableTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityObjectIsUndetectableTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_unary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::object_is_undetectable(&raw mut (*this).base.simplified),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_OBJECT_IS_UNDETECTABLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_object_is_undetectable_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OBJECT_IS_UNDETECTABLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityObjectIsUndetectableTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_ObjectIsUndetectable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    513,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                513,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                513,
            ),
            UniquePtrTyperTestMonotonicityObjectIsUndetectableTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityObjectIsUndetectableTest>>(TestFactoryImplVtable::<TyperTestMonotonicityObjectIsUndetectableTest>::new_typer_test_monotonicity_object_is_undetectable_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityObjectIsUndetectableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OBJECT_IS_UNDETECTABLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityObjectIsUndetectableTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityObjectIsUndetectableTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityObjectIsUndetectableTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityObjectIsUndetectableTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityObjectIsUndetectableTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityObjectIsUndetectableTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityObjectIsUndetectableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OBJECT_IS_UNDETECTABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityObjectIsUndetectableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityObjectIsUndetectableTestVtable {
        destroy: TyperTestMonotonicityObjectIsUndetectableTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityObjectIsUndetectableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityObjectIsUndetectableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityTypeOfTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityTypeOfTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_unary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::type_of(&raw mut (*this).base.simplified),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_TYPE_OF_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_type_of_test_test_info() {
    *TYPER_TEST_MONOTONICITY_TYPE_OF_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityTypeOfTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_TypeOf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    514,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                514,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                514,
            ),
            UniquePtrTyperTestMonotonicityTypeOfTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityTypeOfTest>>(
                    TestFactoryImplVtable::<TyperTestMonotonicityTypeOfTest>::new_typer_test_monotonicity_type_of_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityTypeOfTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_TYPE_OF_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityTypeOfTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityTypeOfTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityTypeOfTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityTypeOfTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityTypeOfTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityTypeOfTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityTypeOfTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_TYPE_OF_TEST_VTABLE: rt::Const<
    (rt::VTable<TyperTestMonotonicityTypeOfTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityTypeOfTestVtable {
        destroy: TyperTestMonotonicityTypeOfTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityTypeOfTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityTypeOfTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityToBooleanTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityToBooleanTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_unary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::to_boolean(&raw mut (*this).base.simplified),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_TO_BOOLEAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_to_boolean_test_test_info() {
    *TYPER_TEST_MONOTONICITY_TO_BOOLEAN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityToBooleanTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_ToBoolean".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    515,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                515,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                515,
            ),
            UniquePtrTyperTestMonotonicityToBooleanTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityToBooleanTest>>(TestFactoryImplVtable::<TyperTestMonotonicityToBooleanTest>::new_typer_test_monotonicity_to_boolean_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityToBooleanTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_TO_BOOLEAN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityToBooleanTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityToBooleanTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityToBooleanTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityToBooleanTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityToBooleanTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityToBooleanTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityToBooleanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_TO_BOOLEAN_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityToBooleanTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityToBooleanTestVtable {
        destroy: TyperTestMonotonicityToBooleanTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityToBooleanTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityToBooleanTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberAddTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityNumberAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::number_add(&raw mut (*this).base.simplified),
            Type::number(),
            Type::number(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_add_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityNumberAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_NumberAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    524,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            UniquePtrTyperTestMonotonicityNumberAddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityNumberAddTest>>(TestFactoryImplVtable::<TyperTestMonotonicityNumberAddTest>::new_typer_test_monotonicity_number_add_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberAtan2Test {
    pub base: TyperTest,
}

impl TyperTestMonotonicityNumberAtan2Test {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::number_atan2(&raw mut (*this).base.simplified),
            Type::number(),
            Type::number(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_ATAN2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_atan2_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_ATAN2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityNumberAtan2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_NumberAtan2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    524,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            UniquePtrTyperTestMonotonicityNumberAtan2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityNumberAtan2Test>>(TestFactoryImplVtable::<TyperTestMonotonicityNumberAtan2Test>::new_typer_test_monotonicity_number_atan2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberBitwiseAndTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityNumberBitwiseAndTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::number_bitwise_and(&raw mut (*this).base.simplified),
            Type::number(),
            Type::number(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_BITWISE_AND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_bitwise_and_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_BITWISE_AND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityNumberBitwiseAndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_NumberBitwiseAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    524,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            UniquePtrTyperTestMonotonicityNumberBitwiseAndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityNumberBitwiseAndTest>>(TestFactoryImplVtable::<TyperTestMonotonicityNumberBitwiseAndTest>::new_typer_test_monotonicity_number_bitwise_and_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberBitwiseOrTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityNumberBitwiseOrTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::number_bitwise_or(&raw mut (*this).base.simplified),
            Type::number(),
            Type::number(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_BITWISE_OR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_bitwise_or_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_BITWISE_OR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityNumberBitwiseOrTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_NumberBitwiseOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    524,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            UniquePtrTyperTestMonotonicityNumberBitwiseOrTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityNumberBitwiseOrTest>>(TestFactoryImplVtable::<TyperTestMonotonicityNumberBitwiseOrTest>::new_typer_test_monotonicity_number_bitwise_or_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberBitwiseXorTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityNumberBitwiseXorTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::number_bitwise_xor(&raw mut (*this).base.simplified),
            Type::number(),
            Type::number(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_BITWISE_XOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_bitwise_xor_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_BITWISE_XOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityNumberBitwiseXorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_NumberBitwiseXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    524,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            UniquePtrTyperTestMonotonicityNumberBitwiseXorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityNumberBitwiseXorTest>>(TestFactoryImplVtable::<TyperTestMonotonicityNumberBitwiseXorTest>::new_typer_test_monotonicity_number_bitwise_xor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberDivideTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityNumberDivideTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::number_divide(&raw mut (*this).base.simplified),
            Type::number(),
            Type::number(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_DIVIDE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_divide_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_DIVIDE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityNumberDivideTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_NumberDivide".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    524,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            UniquePtrTyperTestMonotonicityNumberDivideTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityNumberDivideTest>>(TestFactoryImplVtable::<TyperTestMonotonicityNumberDivideTest>::new_typer_test_monotonicity_number_divide_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberImulTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityNumberImulTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::number_imul(&raw mut (*this).base.simplified),
            Type::number(),
            Type::number(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_IMUL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_imul_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_IMUL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityNumberImulTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_NumberImul".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    524,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            UniquePtrTyperTestMonotonicityNumberImulTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityNumberImulTest>>(TestFactoryImplVtable::<TyperTestMonotonicityNumberImulTest>::new_typer_test_monotonicity_number_imul_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberMaxTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityNumberMaxTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::number_max(&raw mut (*this).base.simplified),
            Type::number(),
            Type::number(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_MAX_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_max_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_MAX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityNumberMaxTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_NumberMax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    524,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            UniquePtrTyperTestMonotonicityNumberMaxTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityNumberMaxTest>>(TestFactoryImplVtable::<TyperTestMonotonicityNumberMaxTest>::new_typer_test_monotonicity_number_max_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberMinTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityNumberMinTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::number_min(&raw mut (*this).base.simplified),
            Type::number(),
            Type::number(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_MIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_min_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_MIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityNumberMinTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_NumberMin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    524,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            UniquePtrTyperTestMonotonicityNumberMinTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityNumberMinTest>>(TestFactoryImplVtable::<TyperTestMonotonicityNumberMinTest>::new_typer_test_monotonicity_number_min_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberModulusTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityNumberModulusTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::number_modulus(&raw mut (*this).base.simplified),
            Type::number(),
            Type::number(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_MODULUS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_modulus_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_MODULUS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityNumberModulusTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_NumberModulus".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    524,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            UniquePtrTyperTestMonotonicityNumberModulusTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityNumberModulusTest>>(TestFactoryImplVtable::<TyperTestMonotonicityNumberModulusTest>::new_typer_test_monotonicity_number_modulus_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberMultiplyTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityNumberMultiplyTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::number_multiply(&raw mut (*this).base.simplified),
            Type::number(),
            Type::number(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_MULTIPLY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_multiply_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_MULTIPLY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityNumberMultiplyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_NumberMultiply".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    524,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            UniquePtrTyperTestMonotonicityNumberMultiplyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityNumberMultiplyTest>>(TestFactoryImplVtable::<TyperTestMonotonicityNumberMultiplyTest>::new_typer_test_monotonicity_number_multiply_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberPowTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityNumberPowTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::number_pow(&raw mut (*this).base.simplified),
            Type::number(),
            Type::number(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_POW_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_pow_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_POW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityNumberPowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_NumberPow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    524,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            UniquePtrTyperTestMonotonicityNumberPowTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityNumberPowTest>>(TestFactoryImplVtable::<TyperTestMonotonicityNumberPowTest>::new_typer_test_monotonicity_number_pow_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberShiftLeftTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityNumberShiftLeftTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::number_shift_left(&raw mut (*this).base.simplified),
            Type::number(),
            Type::number(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_SHIFT_LEFT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_shift_left_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_SHIFT_LEFT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityNumberShiftLeftTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_NumberShiftLeft".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    524,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            UniquePtrTyperTestMonotonicityNumberShiftLeftTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityNumberShiftLeftTest>>(TestFactoryImplVtable::<TyperTestMonotonicityNumberShiftLeftTest>::new_typer_test_monotonicity_number_shift_left_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberShiftRightLogicalTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityNumberShiftRightLogicalTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::number_shift_right_logical(&raw mut (*this).base.simplified),
            Type::number(),
            Type::number(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_SHIFT_RIGHT_LOGICAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_shift_right_logical_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_SHIFT_RIGHT_LOGICAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityNumberShiftRightLogicalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_NumberShiftRightLogical".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    524,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            UniquePtrTyperTestMonotonicityNumberShiftRightLogicalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityNumberShiftRightLogicalTest>>(TestFactoryImplVtable::<TyperTestMonotonicityNumberShiftRightLogicalTest>::new_typer_test_monotonicity_number_shift_right_logical_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberShiftRightTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityNumberShiftRightTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::number_shift_right(&raw mut (*this).base.simplified),
            Type::number(),
            Type::number(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_SHIFT_RIGHT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_shift_right_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_SHIFT_RIGHT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityNumberShiftRightTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_NumberShiftRight".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    524,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            UniquePtrTyperTestMonotonicityNumberShiftRightTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityNumberShiftRightTest>>(TestFactoryImplVtable::<TyperTestMonotonicityNumberShiftRightTest>::new_typer_test_monotonicity_number_shift_right_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberSubtractTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityNumberSubtractTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::number_subtract(&raw mut (*this).base.simplified),
            Type::number(),
            Type::number(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_SUBTRACT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_subtract_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_SUBTRACT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityNumberSubtractTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_NumberSubtract".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    524,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            UniquePtrTyperTestMonotonicityNumberSubtractTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityNumberSubtractTest>>(TestFactoryImplVtable::<TyperTestMonotonicityNumberSubtractTest>::new_typer_test_monotonicity_number_subtract_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityNumberAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_NUMBER_ADD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityNumberAtan2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_NUMBER_ATAN2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityNumberBitwiseAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_NUMBER_BITWISE_AND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityNumberBitwiseOrTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_NUMBER_BITWISE_OR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityNumberBitwiseXorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_NUMBER_BITWISE_XOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityNumberDivideTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_NUMBER_DIVIDE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityNumberImulTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_NUMBER_IMUL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityNumberMaxTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_NUMBER_MAX_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityNumberMinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_NUMBER_MIN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityNumberModulusTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_NUMBER_MODULUS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityNumberMultiplyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_NUMBER_MULTIPLY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityNumberPowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_NUMBER_POW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityNumberShiftLeftTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_NUMBER_SHIFT_LEFT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityNumberShiftRightLogicalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_NUMBER_SHIFT_RIGHT_LOGICAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityNumberShiftRightTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_NUMBER_SHIFT_RIGHT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityNumberSubtractTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_NUMBER_SUBTRACT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberAddTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityNumberAddTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityNumberAddTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityNumberAddTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityNumberAddTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityNumberAddTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityNumberAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityNumberAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityNumberAddTestVtable {
        destroy: TyperTestMonotonicityNumberAddTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityNumberAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityNumberAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberAtan2TestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityNumberAtan2Test),
    pub delete: unsafe fn(*mut TyperTestMonotonicityNumberAtan2Test),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityNumberAtan2Test),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityNumberAtan2Test),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityNumberAtan2Test),
    pub setup: unsafe fn(*mut TyperTestMonotonicityNumberAtan2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_ATAN2_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityNumberAtan2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityNumberAtan2TestVtable {
        destroy: TyperTestMonotonicityNumberAtan2Test::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityNumberAtan2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityNumberAtan2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberBitwiseAndTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityNumberBitwiseAndTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityNumberBitwiseAndTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityNumberBitwiseAndTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityNumberBitwiseAndTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityNumberBitwiseAndTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityNumberBitwiseAndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_BITWISE_AND_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityNumberBitwiseAndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityNumberBitwiseAndTestVtable {
        destroy: TyperTestMonotonicityNumberBitwiseAndTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityNumberBitwiseAndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityNumberBitwiseAndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberBitwiseOrTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityNumberBitwiseOrTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityNumberBitwiseOrTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityNumberBitwiseOrTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityNumberBitwiseOrTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityNumberBitwiseOrTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityNumberBitwiseOrTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_BITWISE_OR_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityNumberBitwiseOrTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityNumberBitwiseOrTestVtable {
        destroy: TyperTestMonotonicityNumberBitwiseOrTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityNumberBitwiseOrTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityNumberBitwiseOrTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberBitwiseXorTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityNumberBitwiseXorTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityNumberBitwiseXorTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityNumberBitwiseXorTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityNumberBitwiseXorTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityNumberBitwiseXorTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityNumberBitwiseXorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_BITWISE_XOR_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityNumberBitwiseXorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityNumberBitwiseXorTestVtable {
        destroy: TyperTestMonotonicityNumberBitwiseXorTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityNumberBitwiseXorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityNumberBitwiseXorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberDivideTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityNumberDivideTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityNumberDivideTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityNumberDivideTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityNumberDivideTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityNumberDivideTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityNumberDivideTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_DIVIDE_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityNumberDivideTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityNumberDivideTestVtable {
        destroy: TyperTestMonotonicityNumberDivideTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityNumberDivideTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityNumberDivideTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberImulTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityNumberImulTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityNumberImulTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityNumberImulTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityNumberImulTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityNumberImulTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityNumberImulTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_IMUL_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityNumberImulTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityNumberImulTestVtable {
        destroy: TyperTestMonotonicityNumberImulTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityNumberImulTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityNumberImulTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberMaxTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityNumberMaxTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityNumberMaxTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityNumberMaxTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityNumberMaxTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityNumberMaxTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityNumberMaxTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_MAX_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityNumberMaxTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityNumberMaxTestVtable {
        destroy: TyperTestMonotonicityNumberMaxTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityNumberMaxTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityNumberMaxTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberMinTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityNumberMinTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityNumberMinTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityNumberMinTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityNumberMinTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityNumberMinTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityNumberMinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_MIN_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityNumberMinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityNumberMinTestVtable {
        destroy: TyperTestMonotonicityNumberMinTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityNumberMinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityNumberMinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberModulusTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityNumberModulusTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityNumberModulusTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityNumberModulusTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityNumberModulusTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityNumberModulusTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityNumberModulusTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_MODULUS_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityNumberModulusTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityNumberModulusTestVtable {
        destroy: TyperTestMonotonicityNumberModulusTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityNumberModulusTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityNumberModulusTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberMultiplyTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityNumberMultiplyTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityNumberMultiplyTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityNumberMultiplyTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityNumberMultiplyTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityNumberMultiplyTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityNumberMultiplyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_MULTIPLY_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityNumberMultiplyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityNumberMultiplyTestVtable {
        destroy: TyperTestMonotonicityNumberMultiplyTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityNumberMultiplyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityNumberMultiplyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberPowTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityNumberPowTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityNumberPowTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityNumberPowTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityNumberPowTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityNumberPowTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityNumberPowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_POW_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityNumberPowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityNumberPowTestVtable {
        destroy: TyperTestMonotonicityNumberPowTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityNumberPowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityNumberPowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberShiftLeftTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityNumberShiftLeftTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityNumberShiftLeftTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityNumberShiftLeftTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityNumberShiftLeftTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityNumberShiftLeftTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityNumberShiftLeftTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_SHIFT_LEFT_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityNumberShiftLeftTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityNumberShiftLeftTestVtable {
        destroy: TyperTestMonotonicityNumberShiftLeftTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityNumberShiftLeftTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityNumberShiftLeftTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberShiftRightLogicalTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityNumberShiftRightLogicalTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityNumberShiftRightLogicalTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityNumberShiftRightLogicalTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityNumberShiftRightLogicalTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityNumberShiftRightLogicalTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityNumberShiftRightLogicalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_SHIFT_RIGHT_LOGICAL_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityNumberShiftRightLogicalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityNumberShiftRightLogicalTestVtable {
        destroy: TyperTestMonotonicityNumberShiftRightLogicalTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityNumberShiftRightLogicalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityNumberShiftRightLogicalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberShiftRightTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityNumberShiftRightTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityNumberShiftRightTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityNumberShiftRightTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityNumberShiftRightTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityNumberShiftRightTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityNumberShiftRightTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_SHIFT_RIGHT_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityNumberShiftRightTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityNumberShiftRightTestVtable {
        destroy: TyperTestMonotonicityNumberShiftRightTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityNumberShiftRightTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityNumberShiftRightTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberSubtractTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityNumberSubtractTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityNumberSubtractTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityNumberSubtractTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityNumberSubtractTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityNumberSubtractTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityNumberSubtractTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_SUBTRACT_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityNumberSubtractTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityNumberSubtractTestVtable {
        destroy: TyperTestMonotonicityNumberSubtractTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityNumberSubtractTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityNumberSubtractTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberLessThanTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityNumberLessThanTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::number_less_than(&raw mut (*this).base.simplified),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_LESS_THAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_less_than_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_LESS_THAN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityNumberLessThanTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_NumberLessThan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    532,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                532,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                532,
            ),
            UniquePtrTyperTestMonotonicityNumberLessThanTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityNumberLessThanTest>>(TestFactoryImplVtable::<TyperTestMonotonicityNumberLessThanTest>::new_typer_test_monotonicity_number_less_than_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityNumberLessThanTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_NUMBER_LESS_THAN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberLessThanTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityNumberLessThanTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityNumberLessThanTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityNumberLessThanTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityNumberLessThanTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityNumberLessThanTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityNumberLessThanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_LESS_THAN_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityNumberLessThanTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityNumberLessThanTestVtable {
        destroy: TyperTestMonotonicityNumberLessThanTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityNumberLessThanTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityNumberLessThanTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberLessThanOrEqualTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityNumberLessThanOrEqualTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::number_less_than_or_equal(&raw mut (*this).base.simplified),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_LESS_THAN_OR_EQUAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_less_than_or_equal_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_LESS_THAN_OR_EQUAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityNumberLessThanOrEqualTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_NumberLessThanOrEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    533,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                533,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                533,
            ),
            UniquePtrTyperTestMonotonicityNumberLessThanOrEqualTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityNumberLessThanOrEqualTest>>(TestFactoryImplVtable::<TyperTestMonotonicityNumberLessThanOrEqualTest>::new_typer_test_monotonicity_number_less_than_or_equal_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityNumberLessThanOrEqualTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_NUMBER_LESS_THAN_OR_EQUAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberLessThanOrEqualTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityNumberLessThanOrEqualTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityNumberLessThanOrEqualTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityNumberLessThanOrEqualTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityNumberLessThanOrEqualTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityNumberLessThanOrEqualTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityNumberLessThanOrEqualTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_LESS_THAN_OR_EQUAL_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityNumberLessThanOrEqualTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityNumberLessThanOrEqualTestVtable {
        destroy: TyperTestMonotonicityNumberLessThanOrEqualTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityNumberLessThanOrEqualTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityNumberLessThanOrEqualTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberEqualTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityNumberEqualTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::number_equal(&raw mut (*this).base.simplified),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_EQUAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_equal_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_EQUAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityNumberEqualTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_NumberEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    534,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                534,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                534,
            ),
            UniquePtrTyperTestMonotonicityNumberEqualTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityNumberEqualTest>>(TestFactoryImplVtable::<TyperTestMonotonicityNumberEqualTest>::new_typer_test_monotonicity_number_equal_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityNumberEqualTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_NUMBER_EQUAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberEqualTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityNumberEqualTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityNumberEqualTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityNumberEqualTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityNumberEqualTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityNumberEqualTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityNumberEqualTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_EQUAL_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityNumberEqualTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityNumberEqualTestVtable {
        destroy: TyperTestMonotonicityNumberEqualTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityNumberEqualTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityNumberEqualTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityReferenceEqualTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityReferenceEqualTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::reference_equal(&raw mut (*this).base.simplified),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_REFERENCE_EQUAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_reference_equal_test_test_info() {
    *TYPER_TEST_MONOTONICITY_REFERENCE_EQUAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityReferenceEqualTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_ReferenceEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    535,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                535,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                535,
            ),
            UniquePtrTyperTestMonotonicityReferenceEqualTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityReferenceEqualTest>>(TestFactoryImplVtable::<TyperTestMonotonicityReferenceEqualTest>::new_typer_test_monotonicity_reference_equal_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityReferenceEqualTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_REFERENCE_EQUAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityReferenceEqualTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityReferenceEqualTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityReferenceEqualTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityReferenceEqualTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityReferenceEqualTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityReferenceEqualTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityReferenceEqualTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_REFERENCE_EQUAL_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityReferenceEqualTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityReferenceEqualTestVtable {
        destroy: TyperTestMonotonicityReferenceEqualTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityReferenceEqualTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityReferenceEqualTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityStringEqualTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityStringEqualTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::string_equal(&raw mut (*this).base.simplified),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_STRING_EQUAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_string_equal_test_test_info() {
    *TYPER_TEST_MONOTONICITY_STRING_EQUAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityStringEqualTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_StringEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    536,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                536,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                536,
            ),
            UniquePtrTyperTestMonotonicityStringEqualTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityStringEqualTest>>(TestFactoryImplVtable::<TyperTestMonotonicityStringEqualTest>::new_typer_test_monotonicity_string_equal_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityStringEqualTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_STRING_EQUAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityStringEqualTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityStringEqualTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityStringEqualTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityStringEqualTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityStringEqualTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityStringEqualTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityStringEqualTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_STRING_EQUAL_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityStringEqualTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityStringEqualTestVtable {
        destroy: TyperTestMonotonicityStringEqualTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityStringEqualTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityStringEqualTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityStringLessThanTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityStringLessThanTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::string_less_than(&raw mut (*this).base.simplified),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_STRING_LESS_THAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_string_less_than_test_test_info() {
    *TYPER_TEST_MONOTONICITY_STRING_LESS_THAN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityStringLessThanTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_StringLessThan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    537,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                537,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                537,
            ),
            UniquePtrTyperTestMonotonicityStringLessThanTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityStringLessThanTest>>(TestFactoryImplVtable::<TyperTestMonotonicityStringLessThanTest>::new_typer_test_monotonicity_string_less_than_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityStringLessThanTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_STRING_LESS_THAN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityStringLessThanTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityStringLessThanTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityStringLessThanTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityStringLessThanTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityStringLessThanTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityStringLessThanTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityStringLessThanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_STRING_LESS_THAN_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityStringLessThanTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityStringLessThanTestVtable {
        destroy: TyperTestMonotonicityStringLessThanTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityStringLessThanTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityStringLessThanTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityStringLessThanOrEqualTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityStringLessThanOrEqualTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::string_less_than_or_equal(&raw mut (*this).base.simplified),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_STRING_LESS_THAN_OR_EQUAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_string_less_than_or_equal_test_test_info() {
    *TYPER_TEST_MONOTONICITY_STRING_LESS_THAN_OR_EQUAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityStringLessThanOrEqualTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_StringLessThanOrEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    538,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                538,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                538,
            ),
            UniquePtrTyperTestMonotonicityStringLessThanOrEqualTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityStringLessThanOrEqualTest>>(TestFactoryImplVtable::<TyperTestMonotonicityStringLessThanOrEqualTest>::new_typer_test_monotonicity_string_less_than_or_equal_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicityStringLessThanOrEqualTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_STRING_LESS_THAN_OR_EQUAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityStringLessThanOrEqualTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityStringLessThanOrEqualTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityStringLessThanOrEqualTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityStringLessThanOrEqualTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityStringLessThanOrEqualTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityStringLessThanOrEqualTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityStringLessThanOrEqualTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_STRING_LESS_THAN_OR_EQUAL_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityStringLessThanOrEqualTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityStringLessThanOrEqualTestVtable {
        destroy: TyperTestMonotonicityStringLessThanOrEqualTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityStringLessThanOrEqualTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityStringLessThanOrEqualTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberEqualTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicitySpeculativeNumberEqualTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::speculative_number_equal(
                &raw mut (*this).base.simplified,
                NumberOperationHint::Number,
            ),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_EQUAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_number_equal_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_EQUAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicitySpeculativeNumberEqualTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_SpeculativeNumberEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    546,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                546,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                546,
            ),
            UniquePtrTyperTestMonotonicitySpeculativeNumberEqualTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicitySpeculativeNumberEqualTest>>(TestFactoryImplVtable::<TyperTestMonotonicitySpeculativeNumberEqualTest>::new_typer_test_monotonicity_speculative_number_equal_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicitySpeculativeNumberEqualTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_EQUAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberEqualTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberEqualTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberEqualTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberEqualTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberEqualTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberEqualTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberEqualTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_EQUAL_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicitySpeculativeNumberEqualTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicitySpeculativeNumberEqualTestVtable {
        destroy: TyperTestMonotonicitySpeculativeNumberEqualTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicitySpeculativeNumberEqualTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicitySpeculativeNumberEqualTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberLessThanTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicitySpeculativeNumberLessThanTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::speculative_number_less_than(
                &raw mut (*this).base.simplified,
                NumberOperationHint::Number,
            ),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_LESS_THAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_number_less_than_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_LESS_THAN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicitySpeculativeNumberLessThanTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_SpeculativeNumberLessThan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    547,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                547,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                547,
            ),
            UniquePtrTyperTestMonotonicitySpeculativeNumberLessThanTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicitySpeculativeNumberLessThanTest>>(TestFactoryImplVtable::<TyperTestMonotonicitySpeculativeNumberLessThanTest>::new_typer_test_monotonicity_speculative_number_less_than_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicitySpeculativeNumberLessThanTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_LESS_THAN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberLessThanTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberLessThanTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberLessThanTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberLessThanTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberLessThanTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberLessThanTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberLessThanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_LESS_THAN_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicitySpeculativeNumberLessThanTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicitySpeculativeNumberLessThanTestVtable {
        destroy: TyperTestMonotonicitySpeculativeNumberLessThanTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicitySpeculativeNumberLessThanTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicitySpeculativeNumberLessThanTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberLessThanOrEqualTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicitySpeculativeNumberLessThanOrEqualTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::speculative_number_less_than_or_equal(
                &raw mut (*this).base.simplified,
                NumberOperationHint::Number,
            ),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_LESS_THAN_OR_EQUAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_number_less_than_or_equal_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_LESS_THAN_OR_EQUAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicitySpeculativeNumberLessThanOrEqualTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_SpeculativeNumberLessThanOrEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    548,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                548,
            ),
            UniquePtrTyperTestMonotonicitySpeculativeNumberLessThanOrEqualTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TyperTestMonotonicitySpeculativeNumberLessThanOrEqualTest>,
                >(TestFactoryImplVtable::<
                    TyperTestMonotonicitySpeculativeNumberLessThanOrEqualTest,
                >::new_typer_test_monotonicity_speculative_number_less_than_or_equal_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicitySpeculativeNumberLessThanOrEqualTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_LESS_THAN_OR_EQUAL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberLessThanOrEqualTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberLessThanOrEqualTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberLessThanOrEqualTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberLessThanOrEqualTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberLessThanOrEqualTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberLessThanOrEqualTest),
    pub setup:
        unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberLessThanOrEqualTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_LESS_THAN_OR_EQUAL_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicitySpeculativeNumberLessThanOrEqualTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicitySpeculativeNumberLessThanOrEqualTestVtable {
        destroy: TyperTestMonotonicitySpeculativeNumberLessThanOrEqualTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicitySpeculativeNumberLessThanOrEqualTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicitySpeculativeNumberLessThanOrEqualTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeAdditiveSafeIntegerAddTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicitySpeculativeAdditiveSafeIntegerAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::speculative_additive_safe_integer_add(
                &raw mut (*this).base.simplified,
                NumberOperationHint::Number,
            ),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_ADDITIVE_SAFE_INTEGER_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_additive_safe_integer_add_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_ADDITIVE_SAFE_INTEGER_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicitySpeculativeAdditiveSafeIntegerAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_SpeculativeAdditiveSafeIntegerAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    556,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            UniquePtrTyperTestMonotonicitySpeculativeAdditiveSafeIntegerAddTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TyperTestMonotonicitySpeculativeAdditiveSafeIntegerAddTest>,
                >(TestFactoryImplVtable::<
                    TyperTestMonotonicitySpeculativeAdditiveSafeIntegerAddTest,
                >::new_typer_test_monotonicity_speculative_additive_safe_integer_add_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeAdditiveSafeIntegerSubtractTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicitySpeculativeAdditiveSafeIntegerSubtractTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::speculative_additive_safe_integer_subtract(
                &raw mut (*this).base.simplified,
                NumberOperationHint::Number,
            ),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_ADDITIVE_SAFE_INTEGER_SUBTRACT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_additive_safe_integer_subtract_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_ADDITIVE_SAFE_INTEGER_SUBTRACT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicitySpeculativeAdditiveSafeIntegerSubtractTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_SpeculativeAdditiveSafeIntegerSubtract".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    556,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            UniquePtrTyperTestMonotonicitySpeculativeAdditiveSafeIntegerSubtractTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicitySpeculativeAdditiveSafeIntegerSubtractTest>>(TestFactoryImplVtable::<TyperTestMonotonicitySpeculativeAdditiveSafeIntegerSubtractTest>::new_typer_test_monotonicity_speculative_additive_safe_integer_subtract_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberAddTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicitySpeculativeNumberAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::speculative_number_add(
                &raw mut (*this).base.simplified,
                NumberOperationHint::Number,
            ),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_number_add_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicitySpeculativeNumberAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_SpeculativeNumberAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    556,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            UniquePtrTyperTestMonotonicitySpeculativeNumberAddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicitySpeculativeNumberAddTest>>(TestFactoryImplVtable::<TyperTestMonotonicitySpeculativeNumberAddTest>::new_typer_test_monotonicity_speculative_number_add_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberBitwiseAndTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicitySpeculativeNumberBitwiseAndTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::speculative_number_bitwise_and(
                &raw mut (*this).base.simplified,
                NumberOperationHint::Number,
            ),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_BITWISE_AND_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_number_bitwise_and_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_BITWISE_AND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicitySpeculativeNumberBitwiseAndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_SpeculativeNumberBitwiseAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    556,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            UniquePtrTyperTestMonotonicitySpeculativeNumberBitwiseAndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicitySpeculativeNumberBitwiseAndTest>>(TestFactoryImplVtable::<TyperTestMonotonicitySpeculativeNumberBitwiseAndTest>::new_typer_test_monotonicity_speculative_number_bitwise_and_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberBitwiseOrTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicitySpeculativeNumberBitwiseOrTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::speculative_number_bitwise_or(
                &raw mut (*this).base.simplified,
                NumberOperationHint::Number,
            ),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_BITWISE_OR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_number_bitwise_or_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_BITWISE_OR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicitySpeculativeNumberBitwiseOrTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_SpeculativeNumberBitwiseOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    556,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            UniquePtrTyperTestMonotonicitySpeculativeNumberBitwiseOrTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicitySpeculativeNumberBitwiseOrTest>>(TestFactoryImplVtable::<TyperTestMonotonicitySpeculativeNumberBitwiseOrTest>::new_typer_test_monotonicity_speculative_number_bitwise_or_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberBitwiseXorTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicitySpeculativeNumberBitwiseXorTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::speculative_number_bitwise_xor(
                &raw mut (*this).base.simplified,
                NumberOperationHint::Number,
            ),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_BITWISE_XOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_number_bitwise_xor_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_BITWISE_XOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicitySpeculativeNumberBitwiseXorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_SpeculativeNumberBitwiseXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    556,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            UniquePtrTyperTestMonotonicitySpeculativeNumberBitwiseXorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicitySpeculativeNumberBitwiseXorTest>>(TestFactoryImplVtable::<TyperTestMonotonicitySpeculativeNumberBitwiseXorTest>::new_typer_test_monotonicity_speculative_number_bitwise_xor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberDivideTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicitySpeculativeNumberDivideTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::speculative_number_divide(
                &raw mut (*this).base.simplified,
                NumberOperationHint::Number,
            ),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_DIVIDE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_number_divide_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_DIVIDE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicitySpeculativeNumberDivideTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_SpeculativeNumberDivide".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    556,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            UniquePtrTyperTestMonotonicitySpeculativeNumberDivideTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicitySpeculativeNumberDivideTest>>(TestFactoryImplVtable::<TyperTestMonotonicitySpeculativeNumberDivideTest>::new_typer_test_monotonicity_speculative_number_divide_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberModulusTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicitySpeculativeNumberModulusTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::speculative_number_modulus(
                &raw mut (*this).base.simplified,
                NumberOperationHint::Number,
            ),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_MODULUS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_number_modulus_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_MODULUS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicitySpeculativeNumberModulusTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_SpeculativeNumberModulus".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    556,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            UniquePtrTyperTestMonotonicitySpeculativeNumberModulusTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicitySpeculativeNumberModulusTest>>(TestFactoryImplVtable::<TyperTestMonotonicitySpeculativeNumberModulusTest>::new_typer_test_monotonicity_speculative_number_modulus_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberMultiplyTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicitySpeculativeNumberMultiplyTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::speculative_number_multiply(
                &raw mut (*this).base.simplified,
                NumberOperationHint::Number,
            ),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_MULTIPLY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_number_multiply_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_MULTIPLY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicitySpeculativeNumberMultiplyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_SpeculativeNumberMultiply".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    556,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            UniquePtrTyperTestMonotonicitySpeculativeNumberMultiplyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicitySpeculativeNumberMultiplyTest>>(TestFactoryImplVtable::<TyperTestMonotonicitySpeculativeNumberMultiplyTest>::new_typer_test_monotonicity_speculative_number_multiply_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberPowTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicitySpeculativeNumberPowTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::speculative_number_pow(
                &raw mut (*this).base.simplified,
                NumberOperationHint::Number,
            ),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_POW_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_number_pow_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_POW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicitySpeculativeNumberPowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_SpeculativeNumberPow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    556,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            UniquePtrTyperTestMonotonicitySpeculativeNumberPowTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicitySpeculativeNumberPowTest>>(TestFactoryImplVtable::<TyperTestMonotonicitySpeculativeNumberPowTest>::new_typer_test_monotonicity_speculative_number_pow_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberShiftLeftTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicitySpeculativeNumberShiftLeftTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::speculative_number_shift_left(
                &raw mut (*this).base.simplified,
                NumberOperationHint::Number,
            ),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_SHIFT_LEFT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_number_shift_left_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_SHIFT_LEFT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicitySpeculativeNumberShiftLeftTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_SpeculativeNumberShiftLeft".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    556,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            UniquePtrTyperTestMonotonicitySpeculativeNumberShiftLeftTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicitySpeculativeNumberShiftLeftTest>>(TestFactoryImplVtable::<TyperTestMonotonicitySpeculativeNumberShiftLeftTest>::new_typer_test_monotonicity_speculative_number_shift_left_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberShiftRightLogicalTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicitySpeculativeNumberShiftRightLogicalTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::speculative_number_shift_right_logical(
                &raw mut (*this).base.simplified,
                NumberOperationHint::Number,
            ),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_SHIFT_RIGHT_LOGICAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_number_shift_right_logical_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_SHIFT_RIGHT_LOGICAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicitySpeculativeNumberShiftRightLogicalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_SpeculativeNumberShiftRightLogical".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    556,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            UniquePtrTyperTestMonotonicitySpeculativeNumberShiftRightLogicalTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TyperTestMonotonicitySpeculativeNumberShiftRightLogicalTest>,
                >(TestFactoryImplVtable::<
                    TyperTestMonotonicitySpeculativeNumberShiftRightLogicalTest,
                >::new_typer_test_monotonicity_speculative_number_shift_right_logical_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberShiftRightTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicitySpeculativeNumberShiftRightTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::speculative_number_shift_right(
                &raw mut (*this).base.simplified,
                NumberOperationHint::Number,
            ),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_SHIFT_RIGHT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_number_shift_right_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_SHIFT_RIGHT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicitySpeculativeNumberShiftRightTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_SpeculativeNumberShiftRight".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    556,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            UniquePtrTyperTestMonotonicitySpeculativeNumberShiftRightTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicitySpeculativeNumberShiftRightTest>>(TestFactoryImplVtable::<TyperTestMonotonicitySpeculativeNumberShiftRightTest>::new_typer_test_monotonicity_speculative_number_shift_right_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberSubtractTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicitySpeculativeNumberSubtractTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::speculative_number_subtract(
                &raw mut (*this).base.simplified,
                NumberOperationHint::Number,
            ),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_SUBTRACT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_number_subtract_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_SUBTRACT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicitySpeculativeNumberSubtractTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_SpeculativeNumberSubtract".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    556,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            UniquePtrTyperTestMonotonicitySpeculativeNumberSubtractTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicitySpeculativeNumberSubtractTest>>(TestFactoryImplVtable::<TyperTestMonotonicitySpeculativeNumberSubtractTest>::new_typer_test_monotonicity_speculative_number_subtract_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeSmallIntegerAddTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicitySpeculativeSmallIntegerAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::speculative_small_integer_add(
                &raw mut (*this).base.simplified,
                NumberOperationHint::Number,
            ),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_SMALL_INTEGER_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_small_integer_add_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_SMALL_INTEGER_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicitySpeculativeSmallIntegerAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_SpeculativeSmallIntegerAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    556,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            UniquePtrTyperTestMonotonicitySpeculativeSmallIntegerAddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicitySpeculativeSmallIntegerAddTest>>(TestFactoryImplVtable::<TyperTestMonotonicitySpeculativeSmallIntegerAddTest>::new_typer_test_monotonicity_speculative_small_integer_add_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeSmallIntegerSubtractTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicitySpeculativeSmallIntegerSubtractTest {
    pub unsafe fn test_body(this: *mut Self) {
        TyperTest::test_binary_monotonicity_operator(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::speculative_small_integer_subtract(
                &raw mut (*this).base.simplified,
                NumberOperationHint::Number,
            ),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_SMALL_INTEGER_SUBTRACT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_small_integer_subtract_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_SMALL_INTEGER_SUBTRACT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicitySpeculativeSmallIntegerSubtractTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_SpeculativeSmallIntegerSubtract".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    556,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            UniquePtrTyperTestMonotonicitySpeculativeSmallIntegerSubtractTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicitySpeculativeSmallIntegerSubtractTest>>(TestFactoryImplVtable::<TyperTestMonotonicitySpeculativeSmallIntegerSubtractTest>::new_typer_test_monotonicity_speculative_small_integer_subtract_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTestMonotonicitySpeculativeAdditiveSafeIntegerAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_SPECULATIVE_ADDITIVE_SAFE_INTEGER_ADD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicitySpeculativeAdditiveSafeIntegerSubtractTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_SPECULATIVE_ADDITIVE_SAFE_INTEGER_SUBTRACT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicitySpeculativeNumberAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_ADD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicitySpeculativeNumberBitwiseAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_BITWISE_AND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicitySpeculativeNumberBitwiseOrTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_BITWISE_OR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicitySpeculativeNumberBitwiseXorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_BITWISE_XOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicitySpeculativeNumberDivideTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_DIVIDE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicitySpeculativeNumberModulusTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_MODULUS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicitySpeculativeNumberMultiplyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_MULTIPLY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicitySpeculativeNumberPowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_POW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicitySpeculativeNumberShiftLeftTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_SHIFT_LEFT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicitySpeculativeNumberShiftRightLogicalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_SHIFT_RIGHT_LOGICAL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicitySpeculativeNumberShiftRightTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_SHIFT_RIGHT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicitySpeculativeNumberSubtractTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_SUBTRACT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicitySpeculativeSmallIntegerAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_SPECULATIVE_SMALL_INTEGER_ADD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicitySpeculativeSmallIntegerSubtractTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_SPECULATIVE_SMALL_INTEGER_SUBTRACT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeAdditiveSafeIntegerAddTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicitySpeculativeAdditiveSafeIntegerAddTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicitySpeculativeAdditiveSafeIntegerAddTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicitySpeculativeAdditiveSafeIntegerAddTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicitySpeculativeAdditiveSafeIntegerAddTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicitySpeculativeAdditiveSafeIntegerAddTest),
    pub setup: unsafe fn(
        *mut TyperTestMonotonicitySpeculativeAdditiveSafeIntegerAddTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_ADDITIVE_SAFE_INTEGER_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicitySpeculativeAdditiveSafeIntegerAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicitySpeculativeAdditiveSafeIntegerAddTestVtable {
        destroy: TyperTestMonotonicitySpeculativeAdditiveSafeIntegerAddTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicitySpeculativeAdditiveSafeIntegerAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicitySpeculativeAdditiveSafeIntegerAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeAdditiveSafeIntegerSubtractTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicitySpeculativeAdditiveSafeIntegerSubtractTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicitySpeculativeAdditiveSafeIntegerSubtractTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicitySpeculativeAdditiveSafeIntegerSubtractTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicitySpeculativeAdditiveSafeIntegerSubtractTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicitySpeculativeAdditiveSafeIntegerSubtractTest),
    pub setup: unsafe fn(
        *mut TyperTestMonotonicitySpeculativeAdditiveSafeIntegerSubtractTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_ADDITIVE_SAFE_INTEGER_SUBTRACT_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicitySpeculativeAdditiveSafeIntegerSubtractTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicitySpeculativeAdditiveSafeIntegerSubtractTestVtable {
        destroy: TyperTestMonotonicitySpeculativeAdditiveSafeIntegerSubtractTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicitySpeculativeAdditiveSafeIntegerSubtractTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicitySpeculativeAdditiveSafeIntegerSubtractTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberAddTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberAddTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberAddTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberAddTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberAddTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberAddTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicitySpeculativeNumberAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicitySpeculativeNumberAddTestVtable {
        destroy: TyperTestMonotonicitySpeculativeNumberAddTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicitySpeculativeNumberAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicitySpeculativeNumberAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberBitwiseAndTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberBitwiseAndTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberBitwiseAndTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberBitwiseAndTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberBitwiseAndTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberBitwiseAndTest),
    pub setup:
        unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberBitwiseAndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_BITWISE_AND_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicitySpeculativeNumberBitwiseAndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicitySpeculativeNumberBitwiseAndTestVtable {
        destroy: TyperTestMonotonicitySpeculativeNumberBitwiseAndTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicitySpeculativeNumberBitwiseAndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicitySpeculativeNumberBitwiseAndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberBitwiseOrTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberBitwiseOrTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberBitwiseOrTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberBitwiseOrTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberBitwiseOrTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberBitwiseOrTest),
    pub setup:
        unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberBitwiseOrTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_BITWISE_OR_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicitySpeculativeNumberBitwiseOrTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicitySpeculativeNumberBitwiseOrTestVtable {
        destroy: TyperTestMonotonicitySpeculativeNumberBitwiseOrTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicitySpeculativeNumberBitwiseOrTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicitySpeculativeNumberBitwiseOrTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberBitwiseXorTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberBitwiseXorTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberBitwiseXorTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberBitwiseXorTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberBitwiseXorTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberBitwiseXorTest),
    pub setup:
        unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberBitwiseXorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_BITWISE_XOR_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicitySpeculativeNumberBitwiseXorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicitySpeculativeNumberBitwiseXorTestVtable {
        destroy: TyperTestMonotonicitySpeculativeNumberBitwiseXorTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicitySpeculativeNumberBitwiseXorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicitySpeculativeNumberBitwiseXorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberDivideTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberDivideTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberDivideTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberDivideTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberDivideTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberDivideTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberDivideTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_DIVIDE_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicitySpeculativeNumberDivideTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicitySpeculativeNumberDivideTestVtable {
        destroy: TyperTestMonotonicitySpeculativeNumberDivideTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicitySpeculativeNumberDivideTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicitySpeculativeNumberDivideTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberModulusTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberModulusTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberModulusTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberModulusTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberModulusTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberModulusTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberModulusTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_MODULUS_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicitySpeculativeNumberModulusTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicitySpeculativeNumberModulusTestVtable {
        destroy: TyperTestMonotonicitySpeculativeNumberModulusTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicitySpeculativeNumberModulusTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicitySpeculativeNumberModulusTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberMultiplyTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberMultiplyTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberMultiplyTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberMultiplyTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberMultiplyTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberMultiplyTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberMultiplyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_MULTIPLY_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicitySpeculativeNumberMultiplyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicitySpeculativeNumberMultiplyTestVtable {
        destroy: TyperTestMonotonicitySpeculativeNumberMultiplyTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicitySpeculativeNumberMultiplyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicitySpeculativeNumberMultiplyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberPowTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberPowTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberPowTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberPowTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberPowTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberPowTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberPowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_POW_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicitySpeculativeNumberPowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicitySpeculativeNumberPowTestVtable {
        destroy: TyperTestMonotonicitySpeculativeNumberPowTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicitySpeculativeNumberPowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicitySpeculativeNumberPowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberShiftLeftTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberShiftLeftTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberShiftLeftTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberShiftLeftTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberShiftLeftTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberShiftLeftTest),
    pub setup:
        unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberShiftLeftTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_SHIFT_LEFT_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicitySpeculativeNumberShiftLeftTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicitySpeculativeNumberShiftLeftTestVtable {
        destroy: TyperTestMonotonicitySpeculativeNumberShiftLeftTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicitySpeculativeNumberShiftLeftTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicitySpeculativeNumberShiftLeftTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberShiftRightLogicalTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberShiftRightLogicalTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberShiftRightLogicalTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberShiftRightLogicalTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberShiftRightLogicalTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberShiftRightLogicalTest),
    pub setup: unsafe fn(
        *mut TyperTestMonotonicitySpeculativeNumberShiftRightLogicalTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_SHIFT_RIGHT_LOGICAL_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicitySpeculativeNumberShiftRightLogicalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicitySpeculativeNumberShiftRightLogicalTestVtable {
        destroy: TyperTestMonotonicitySpeculativeNumberShiftRightLogicalTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicitySpeculativeNumberShiftRightLogicalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicitySpeculativeNumberShiftRightLogicalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberShiftRightTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberShiftRightTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberShiftRightTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberShiftRightTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberShiftRightTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberShiftRightTest),
    pub setup:
        unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberShiftRightTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_SHIFT_RIGHT_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicitySpeculativeNumberShiftRightTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicitySpeculativeNumberShiftRightTestVtable {
        destroy: TyperTestMonotonicitySpeculativeNumberShiftRightTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicitySpeculativeNumberShiftRightTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicitySpeculativeNumberShiftRightTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberSubtractTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberSubtractTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberSubtractTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberSubtractTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberSubtractTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberSubtractTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicitySpeculativeNumberSubtractTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_SUBTRACT_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicitySpeculativeNumberSubtractTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicitySpeculativeNumberSubtractTestVtable {
        destroy: TyperTestMonotonicitySpeculativeNumberSubtractTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicitySpeculativeNumberSubtractTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicitySpeculativeNumberSubtractTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeSmallIntegerAddTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicitySpeculativeSmallIntegerAddTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicitySpeculativeSmallIntegerAddTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicitySpeculativeSmallIntegerAddTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicitySpeculativeSmallIntegerAddTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicitySpeculativeSmallIntegerAddTest),
    pub setup:
        unsafe fn(*mut TyperTestMonotonicitySpeculativeSmallIntegerAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_SMALL_INTEGER_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicitySpeculativeSmallIntegerAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicitySpeculativeSmallIntegerAddTestVtable {
        destroy: TyperTestMonotonicitySpeculativeSmallIntegerAddTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicitySpeculativeSmallIntegerAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicitySpeculativeSmallIntegerAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeSmallIntegerSubtractTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicitySpeculativeSmallIntegerSubtractTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicitySpeculativeSmallIntegerSubtractTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicitySpeculativeSmallIntegerSubtractTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicitySpeculativeSmallIntegerSubtractTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicitySpeculativeSmallIntegerSubtractTest),
    pub setup:
        unsafe fn(*mut TyperTestMonotonicitySpeculativeSmallIntegerSubtractTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_SMALL_INTEGER_SUBTRACT_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicitySpeculativeSmallIntegerSubtractTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicitySpeculativeSmallIntegerSubtractTestVtable {
        destroy: TyperTestMonotonicitySpeculativeSmallIntegerSubtractTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicitySpeculativeSmallIntegerSubtractTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicitySpeculativeSmallIntegerSubtractTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationIntegral32OrMinusZeroToBigIntTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationIntegral32OrMinusZeroToBigIntTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_10,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_10 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_INTEGRAL32_OR_MINUS_ZERO_TO_BIGINT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_integral32_or_minus_zero_to_bigint_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_INTEGRAL32_OR_MINUS_ZERO_TO_BIGINT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationIntegral32OrMinusZeroToBigIntTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_Integral32OrMinusZeroToBigInt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationIntegral32OrMinusZeroToBigIntTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationIntegral32OrMinusZeroToBigIntTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationIntegral32OrMinusZeroToBigIntTest>::new_typer_test_monotonicity_operation_integral32_or_minus_zero_to_bigint_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberAbsTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberAbsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_4,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_4 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ABS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_abs_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ABS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberAbsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberAbs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberAbsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberAbsTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberAbsTest>::new_typer_test_monotonicity_operation_number_abs_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberAcosTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberAcosTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_31,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_31 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ACOS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_acos_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ACOS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberAcosTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberAcos".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberAcosTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberAcosTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberAcosTest>::new_typer_test_monotonicity_operation_number_acos_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberAcoshTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberAcoshTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_18,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_18 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ACOSH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_acosh_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ACOSH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberAcoshTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberAcosh".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberAcoshTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberAcoshTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberAcoshTest>::new_typer_test_monotonicity_operation_number_acosh_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberAsinTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberAsinTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_24,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_24 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ASIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_asin_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ASIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberAsinTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberAsin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberAsinTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberAsinTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberAsinTest>::new_typer_test_monotonicity_operation_number_asin_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberAsinhTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberAsinhTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_5,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_5 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ASINH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_asinh_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ASINH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberAsinhTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberAsinh".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberAsinhTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberAsinhTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberAsinhTest>::new_typer_test_monotonicity_operation_number_asinh_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberAtanTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberAtanTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_20,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_20 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ATAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_atan_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ATAN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberAtanTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberAtan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberAtanTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberAtanTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberAtanTest>::new_typer_test_monotonicity_operation_number_atan_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberAtanhTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberAtanhTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_32,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_32 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ATANH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_atanh_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ATANH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberAtanhTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberAtanh".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberAtanhTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberAtanhTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberAtanhTest>::new_typer_test_monotonicity_operation_number_atanh_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberCbrtTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberCbrtTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_23,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_23 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_CBRT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_cbrt_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_CBRT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberCbrtTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberCbrt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberCbrtTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberCbrtTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberCbrtTest>::new_typer_test_monotonicity_operation_number_cbrt_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberCeilTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberCeilTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_34,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_34 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_CEIL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_ceil_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_CEIL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberCeilTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberCeil".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberCeilTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberCeilTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberCeilTest>::new_typer_test_monotonicity_operation_number_ceil_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberClz32Test {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberClz32Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_33,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_33 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_CLZ32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_clz32_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_CLZ32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberClz32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberClz32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberClz32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberClz32Test>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberClz32Test>::new_typer_test_monotonicity_operation_number_clz32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberCosTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberCosTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_2,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_2 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_COS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_cos_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_COS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberCosTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberCos".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberCosTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberCosTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberCosTest>::new_typer_test_monotonicity_operation_number_cos_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberCoshTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberCoshTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_29,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_29 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_COSH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_cosh_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_COSH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberCoshTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberCosh".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberCoshTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberCoshTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberCoshTest>::new_typer_test_monotonicity_operation_number_cosh_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberExpTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberExpTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_17,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_17 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_EXP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_exp_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_EXP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberExpTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberExp".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberExpTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberExpTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberExpTest>::new_typer_test_monotonicity_operation_number_exp_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberExpm1Test {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberExpm1Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_25,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_25 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_EXPM1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_expm1_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_EXPM1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberExpm1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberExpm1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberExpm1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberExpm1Test>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberExpm1Test>::new_typer_test_monotonicity_operation_number_expm1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberFloorTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberFloorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_6,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_6 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_FLOOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_floor_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_FLOOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberFloorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberFloor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberFloorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberFloorTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberFloorTest>::new_typer_test_monotonicity_operation_number_floor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberFroundTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberFroundTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_9,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_9 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_FROUND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_fround_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_FROUND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberFroundTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberFround".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberFroundTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberFroundTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberFroundTest>::new_typer_test_monotonicity_operation_number_fround_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberLog10Test {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberLog10Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_14,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_14 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_LOG10_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_log10_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_LOG10_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberLog10Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberLog10".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberLog10Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberLog10Test>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberLog10Test>::new_typer_test_monotonicity_operation_number_log10_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberLog1pTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberLog1pTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_21,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_21 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_LOG1P_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_log1p_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_LOG1P_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberLog1pTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberLog1p".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberLog1pTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberLog1pTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberLog1pTest>::new_typer_test_monotonicity_operation_number_log1p_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberLog2Test {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberLog2Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_28,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_28 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_LOG2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_log2_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_LOG2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberLog2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberLog2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberLog2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberLog2Test>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberLog2Test>::new_typer_test_monotonicity_operation_number_log2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberLogTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberLogTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_15,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_15 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_LOG_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_log_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_LOG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberLogTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberLog".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberLogTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberLogTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberLogTest>::new_typer_test_monotonicity_operation_number_log_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberRoundTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberRoundTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_19,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_19 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ROUND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_round_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ROUND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberRoundTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberRound".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberRoundTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberRoundTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberRoundTest>::new_typer_test_monotonicity_operation_number_round_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberSignTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SIGN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_sign_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SIGN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberSignTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberSign".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberSignTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberSignTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberSignTest>::new_typer_test_monotonicity_operation_number_sign_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSilenceNaNTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberSilenceNaNTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_35,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_35 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SILENCE_NAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_silence_nan_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SILENCE_NAN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberSilenceNaNTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberSilenceNaN".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberSilenceNaNTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberSilenceNaNTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberSilenceNaNTest>::new_typer_test_monotonicity_operation_number_silence_nan_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSinTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberSinTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_27,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_27 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_sin_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberSinTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberSin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberSinTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberSinTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberSinTest>::new_typer_test_monotonicity_operation_number_sin_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSinhTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberSinhTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_11,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_11 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SINH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_sinh_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SINH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberSinhTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberSinh".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberSinhTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberSinhTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberSinhTest>::new_typer_test_monotonicity_operation_number_sinh_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSqrtTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberSqrtTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_7,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_7 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SQRT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_sqrt_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SQRT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberSqrtTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberSqrt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberSqrtTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberSqrtTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberSqrtTest>::new_typer_test_monotonicity_operation_number_sqrt_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberTanTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberTanTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_12,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_12 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_tan_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TAN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberTanTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberTan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberTanTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberTanTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberTanTest>::new_typer_test_monotonicity_operation_number_tan_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberTanhTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberTanhTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_22,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_22 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TANH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_tanh_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TANH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberTanhTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberTanh".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberTanhTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberTanhTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberTanhTest>::new_typer_test_monotonicity_operation_number_tanh_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberToBooleanTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberToBooleanTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_13,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_13 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_BOOLEAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_to_boolean_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_BOOLEAN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberToBooleanTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberToBoolean".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberToBooleanTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberToBooleanTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberToBooleanTest>::new_typer_test_monotonicity_operation_number_to_boolean_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberToInt32Test {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberToInt32Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_26,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_26 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_INT32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_to_int32_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_INT32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberToInt32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberToInt32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberToInt32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberToInt32Test>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberToInt32Test>::new_typer_test_monotonicity_operation_number_to_int32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberToStringTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberToStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_8,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_8 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_STRING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_to_string_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_STRING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberToStringTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberToString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberToStringTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberToStringTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberToStringTest>::new_typer_test_monotonicity_operation_number_to_string_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberToUint32Test {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberToUint32Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_3,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_3 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_UINT32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_to_uint32_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_UINT32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberToUint32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberToUint32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberToUint32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberToUint32Test>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberToUint32Test>::new_typer_test_monotonicity_operation_number_to_uint32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberToUint8ClampedTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberToUint8ClampedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_30,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_30 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_UINT8_CLAMPED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_to_uint8_clamped_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_UINT8_CLAMPED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberToUint8ClampedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberToUint8Clamped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberToUint8ClampedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberToUint8ClampedTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberToUint8ClampedTest>::new_typer_test_monotonicity_operation_number_to_uint8_clamped_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberTruncTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberTruncTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_3<*mut Type, Type>,
            typer = function_3::<*mut Type, Type>::construct_2::<
                TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_16,
            >(TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_16 { this_: this })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_unary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_3::<*mut Type, Type>::new_copy(typer)).0,
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TRUNC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_trunc_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TRUNC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberTruncTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberTrunc".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberTruncTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberTruncTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberTruncTest>::new_typer_test_monotonicity_operation_number_trunc_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_10 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_10::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_4::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_31 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_31::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_18 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_18::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_24 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_24::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_5 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_5::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_20 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_20::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_32 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_32::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_23 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_23::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_34 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_34::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_33 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_33::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_2::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_29 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_29::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_17 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_17::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_25 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_25::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_6 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_6::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_9 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_9::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_14 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_14::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_21 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_21::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_28 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_28::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_15 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_15::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_19 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_19::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_35 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_35::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_27 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_27::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_11 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_11::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_7 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_7::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_12 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_12::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_22::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_13 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_13::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_26 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_26::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_8 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_8::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_3::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_30 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_30::call(this, type1)
    }
}

impl Call<Type, Type, 0, (), 0> for TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_16 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_16::call(this, type1)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_25 {
    pub this_: *mut TyperTestMonotonicityOperationNumberExpm1Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_28 {
    pub this_: *mut TyperTestMonotonicityOperationNumberLog2Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_31 {
    pub this_: *mut TyperTestMonotonicityOperationNumberAcosTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_30 {
    pub this_: *mut TyperTestMonotonicityOperationNumberToUint8ClampedTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure {
    pub this_: *mut TyperTestMonotonicityOperationNumberSignTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_2 {
    pub this_: *mut TyperTestMonotonicityOperationNumberCosTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_12 {
    pub this_: *mut TyperTestMonotonicityOperationNumberTanTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_18 {
    pub this_: *mut TyperTestMonotonicityOperationNumberAcoshTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_21 {
    pub this_: *mut TyperTestMonotonicityOperationNumberLog1pTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_19 {
    pub this_: *mut TyperTestMonotonicityOperationNumberRoundTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_17 {
    pub this_: *mut TyperTestMonotonicityOperationNumberExpTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_8 {
    pub this_: *mut TyperTestMonotonicityOperationNumberToStringTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_7 {
    pub this_: *mut TyperTestMonotonicityOperationNumberSqrtTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_3 {
    pub this_: *mut TyperTestMonotonicityOperationNumberToUint32Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_9 {
    pub this_: *mut TyperTestMonotonicityOperationNumberFroundTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_27 {
    pub this_: *mut TyperTestMonotonicityOperationNumberSinTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_16 {
    pub this_: *mut TyperTestMonotonicityOperationNumberTruncTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_23 {
    pub this_: *mut TyperTestMonotonicityOperationNumberCbrtTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_10 {
    pub this_: *mut TyperTestMonotonicityOperationIntegral32OrMinusZeroToBigIntTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_6 {
    pub this_: *mut TyperTestMonotonicityOperationNumberFloorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_15 {
    pub this_: *mut TyperTestMonotonicityOperationNumberLogTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_20 {
    pub this_: *mut TyperTestMonotonicityOperationNumberAtanTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_32 {
    pub this_: *mut TyperTestMonotonicityOperationNumberAtanhTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_24 {
    pub this_: *mut TyperTestMonotonicityOperationNumberAsinTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_5 {
    pub this_: *mut TyperTestMonotonicityOperationNumberAsinhTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_35 {
    pub this_: *mut TyperTestMonotonicityOperationNumberSilenceNaNTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_13 {
    pub this_: *mut TyperTestMonotonicityOperationNumberToBooleanTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_33 {
    pub this_: *mut TyperTestMonotonicityOperationNumberClz32Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_26 {
    pub this_: *mut TyperTestMonotonicityOperationNumberToInt32Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_22 {
    pub this_: *mut TyperTestMonotonicityOperationNumberTanhTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_34 {
    pub this_: *mut TyperTestMonotonicityOperationNumberCeilTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_11 {
    pub this_: *mut TyperTestMonotonicityOperationNumberSinhTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_14 {
    pub this_: *mut TyperTestMonotonicityOperationNumberLog10Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_4 {
    pub this_: *mut TyperTestMonotonicityOperationNumberAbsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_29 {
    pub this_: *mut TyperTestMonotonicityOperationNumberCoshTest,
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_10 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::integral32_or_minus_zero_to_bigint(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_abs(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_31 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_acos(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_18 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_acosh(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_24 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_asin(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_5 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_asinh(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_20 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_atan(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_32 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_atanh(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_23 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_cbrt(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_34 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_ceil(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_33 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_clz32(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_cos(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_29 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_cosh(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_17 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_exp(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_25 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_expm1(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_6 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_floor(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_9 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_fround(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_14 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_log10(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_21 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_log1p(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_28 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_log2(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_15 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_log(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_19 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_round(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_sign(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_35 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_silence_nan(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_27 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_sin(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_11 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_sinh(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_7 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_sqrt(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_12 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_tan(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_22 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_tanh(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_13 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_to_boolean(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_26 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_to_int32(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_8 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_to_string(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_to_uint32(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_30 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_to_uint8_clamped(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationNumberSignTestTestBodyClosure_16 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::number_trunc(&raw mut (*(*this).this_).base.operation_typer, type1)
    }
}

impl TyperTestMonotonicityOperationIntegral32OrMinusZeroToBigIntTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_INTEGRAL32_OR_MINUS_ZERO_TO_BIGINT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberAbsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ABS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberAcosTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ACOS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberAcoshTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ACOSH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberAsinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ASIN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberAsinhTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ASINH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberAtanTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ATAN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberAtanhTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ATANH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberCbrtTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_CBRT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberCeilTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_CEIL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberClz32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_CLZ32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberCosTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_COS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberCoshTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_COSH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberExpTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_EXP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberExpm1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_EXPM1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberFloorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_FLOOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberFroundTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_FROUND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberLog10Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_LOG10_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberLog1pTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_LOG1P_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberLog2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_LOG2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberLogTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_LOG_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberRoundTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ROUND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberSignTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SIGN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberSilenceNaNTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SILENCE_NAN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberSinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SIN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberSinhTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SINH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberSqrtTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SQRT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberTanTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TAN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberTanhTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TANH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberToBooleanTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_BOOLEAN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberToInt32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_INT32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberToStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_STRING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberToUint32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_UINT32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberToUint8ClampedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_UINT8_CLAMPED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberTruncTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TRUNC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationIntegral32OrMinusZeroToBigIntTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationIntegral32OrMinusZeroToBigIntTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationIntegral32OrMinusZeroToBigIntTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationIntegral32OrMinusZeroToBigIntTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationIntegral32OrMinusZeroToBigIntTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationIntegral32OrMinusZeroToBigIntTest),
    pub setup: unsafe fn(
        *mut TyperTestMonotonicityOperationIntegral32OrMinusZeroToBigIntTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_INTEGRAL32_OR_MINUS_ZERO_TO_BIGINT_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationIntegral32OrMinusZeroToBigIntTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationIntegral32OrMinusZeroToBigIntTestVtable {
        destroy: TyperTestMonotonicityOperationIntegral32OrMinusZeroToBigIntTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationIntegral32OrMinusZeroToBigIntTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationIntegral32OrMinusZeroToBigIntTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberAbsTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberAbsTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberAbsTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberAbsTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberAbsTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberAbsTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberAbsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ABS_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberAbsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberAbsTestVtable {
        destroy: TyperTestMonotonicityOperationNumberAbsTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberAbsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberAbsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberAcosTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberAcosTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberAcosTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberAcosTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberAcosTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberAcosTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberAcosTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ACOS_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberAcosTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberAcosTestVtable {
        destroy: TyperTestMonotonicityOperationNumberAcosTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberAcosTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberAcosTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberAcoshTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberAcoshTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberAcoshTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberAcoshTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberAcoshTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberAcoshTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberAcoshTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ACOSH_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberAcoshTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberAcoshTestVtable {
        destroy: TyperTestMonotonicityOperationNumberAcoshTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberAcoshTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberAcoshTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberAsinTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberAsinTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberAsinTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberAsinTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberAsinTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberAsinTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberAsinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ASIN_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberAsinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberAsinTestVtable {
        destroy: TyperTestMonotonicityOperationNumberAsinTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberAsinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberAsinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberAsinhTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberAsinhTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberAsinhTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberAsinhTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberAsinhTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberAsinhTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberAsinhTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ASINH_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberAsinhTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberAsinhTestVtable {
        destroy: TyperTestMonotonicityOperationNumberAsinhTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberAsinhTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberAsinhTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberAtanTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberAtanTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberAtanTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberAtanTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberAtanTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberAtanTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberAtanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ATAN_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberAtanTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberAtanTestVtable {
        destroy: TyperTestMonotonicityOperationNumberAtanTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberAtanTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberAtanTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberAtanhTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberAtanhTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberAtanhTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberAtanhTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberAtanhTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberAtanhTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberAtanhTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ATANH_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberAtanhTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberAtanhTestVtable {
        destroy: TyperTestMonotonicityOperationNumberAtanhTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberAtanhTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberAtanhTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberCbrtTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberCbrtTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberCbrtTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberCbrtTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberCbrtTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberCbrtTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberCbrtTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_CBRT_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberCbrtTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberCbrtTestVtable {
        destroy: TyperTestMonotonicityOperationNumberCbrtTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberCbrtTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberCbrtTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberCeilTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberCeilTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberCeilTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberCeilTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberCeilTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberCeilTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberCeilTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_CEIL_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberCeilTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberCeilTestVtable {
        destroy: TyperTestMonotonicityOperationNumberCeilTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberCeilTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberCeilTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberClz32TestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberClz32Test),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberClz32Test),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberClz32Test),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberClz32Test),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberClz32Test),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberClz32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_CLZ32_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberClz32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberClz32TestVtable {
        destroy: TyperTestMonotonicityOperationNumberClz32Test::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberClz32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberClz32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberCosTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberCosTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberCosTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberCosTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberCosTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberCosTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberCosTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_COS_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberCosTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberCosTestVtable {
        destroy: TyperTestMonotonicityOperationNumberCosTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberCosTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberCosTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberCoshTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberCoshTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberCoshTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberCoshTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberCoshTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberCoshTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberCoshTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_COSH_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberCoshTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberCoshTestVtable {
        destroy: TyperTestMonotonicityOperationNumberCoshTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberCoshTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberCoshTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberExpTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberExpTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberExpTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberExpTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberExpTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberExpTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberExpTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_EXP_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberExpTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberExpTestVtable {
        destroy: TyperTestMonotonicityOperationNumberExpTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberExpTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberExpTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberExpm1TestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberExpm1Test),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberExpm1Test),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberExpm1Test),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberExpm1Test),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberExpm1Test),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberExpm1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_EXPM1_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberExpm1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberExpm1TestVtable {
        destroy: TyperTestMonotonicityOperationNumberExpm1Test::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberExpm1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberExpm1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberFloorTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberFloorTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberFloorTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberFloorTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberFloorTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberFloorTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberFloorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_FLOOR_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberFloorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberFloorTestVtable {
        destroy: TyperTestMonotonicityOperationNumberFloorTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberFloorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberFloorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberFroundTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberFroundTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberFroundTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberFroundTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberFroundTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberFroundTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberFroundTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_FROUND_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberFroundTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberFroundTestVtable {
        destroy: TyperTestMonotonicityOperationNumberFroundTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberFroundTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberFroundTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberLog10TestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberLog10Test),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberLog10Test),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberLog10Test),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberLog10Test),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberLog10Test),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberLog10Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_LOG10_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberLog10TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberLog10TestVtable {
        destroy: TyperTestMonotonicityOperationNumberLog10Test::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberLog10Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberLog10Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberLog1pTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberLog1pTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberLog1pTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberLog1pTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberLog1pTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberLog1pTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberLog1pTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_LOG1P_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberLog1pTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberLog1pTestVtable {
        destroy: TyperTestMonotonicityOperationNumberLog1pTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberLog1pTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberLog1pTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberLog2TestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberLog2Test),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberLog2Test),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberLog2Test),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberLog2Test),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberLog2Test),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberLog2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_LOG2_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberLog2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberLog2TestVtable {
        destroy: TyperTestMonotonicityOperationNumberLog2Test::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberLog2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberLog2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberLogTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberLogTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberLogTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberLogTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberLogTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberLogTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberLogTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_LOG_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberLogTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberLogTestVtable {
        destroy: TyperTestMonotonicityOperationNumberLogTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberLogTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberLogTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberRoundTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberRoundTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberRoundTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberRoundTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberRoundTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberRoundTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberRoundTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ROUND_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberRoundTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberRoundTestVtable {
        destroy: TyperTestMonotonicityOperationNumberRoundTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberRoundTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberRoundTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberSignTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberSignTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberSignTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberSignTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberSignTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberSignTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SIGN_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberSignTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberSignTestVtable {
        destroy: TyperTestMonotonicityOperationNumberSignTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberSignTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberSignTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSilenceNaNTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberSilenceNaNTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberSilenceNaNTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberSilenceNaNTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberSilenceNaNTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberSilenceNaNTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberSilenceNaNTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SILENCE_NAN_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberSilenceNaNTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberSilenceNaNTestVtable {
        destroy: TyperTestMonotonicityOperationNumberSilenceNaNTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberSilenceNaNTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberSilenceNaNTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSinTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberSinTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberSinTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberSinTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberSinTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberSinTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberSinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SIN_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberSinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberSinTestVtable {
        destroy: TyperTestMonotonicityOperationNumberSinTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberSinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberSinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSinhTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberSinhTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberSinhTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberSinhTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberSinhTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberSinhTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberSinhTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SINH_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberSinhTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberSinhTestVtable {
        destroy: TyperTestMonotonicityOperationNumberSinhTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberSinhTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberSinhTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSqrtTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberSqrtTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberSqrtTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberSqrtTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberSqrtTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberSqrtTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberSqrtTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SQRT_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberSqrtTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberSqrtTestVtable {
        destroy: TyperTestMonotonicityOperationNumberSqrtTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberSqrtTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberSqrtTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberTanTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberTanTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberTanTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberTanTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberTanTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberTanTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberTanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TAN_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberTanTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberTanTestVtable {
        destroy: TyperTestMonotonicityOperationNumberTanTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberTanTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberTanTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberTanhTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberTanhTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberTanhTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberTanhTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberTanhTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberTanhTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberTanhTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TANH_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberTanhTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberTanhTestVtable {
        destroy: TyperTestMonotonicityOperationNumberTanhTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberTanhTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberTanhTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberToBooleanTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberToBooleanTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberToBooleanTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberToBooleanTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberToBooleanTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberToBooleanTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberToBooleanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_BOOLEAN_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberToBooleanTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberToBooleanTestVtable {
        destroy: TyperTestMonotonicityOperationNumberToBooleanTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberToBooleanTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberToBooleanTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberToInt32TestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberToInt32Test),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberToInt32Test),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberToInt32Test),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberToInt32Test),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberToInt32Test),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberToInt32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_INT32_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberToInt32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberToInt32TestVtable {
        destroy: TyperTestMonotonicityOperationNumberToInt32Test::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberToInt32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberToInt32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberToStringTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberToStringTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberToStringTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberToStringTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberToStringTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberToStringTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberToStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberToStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberToStringTestVtable {
        destroy: TyperTestMonotonicityOperationNumberToStringTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberToStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberToStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberToUint32TestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberToUint32Test),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberToUint32Test),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberToUint32Test),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberToUint32Test),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberToUint32Test),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberToUint32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_UINT32_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberToUint32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberToUint32TestVtable {
        destroy: TyperTestMonotonicityOperationNumberToUint32Test::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberToUint32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberToUint32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberToUint8ClampedTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberToUint8ClampedTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberToUint8ClampedTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberToUint8ClampedTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberToUint8ClampedTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberToUint8ClampedTest),
    pub setup:
        unsafe fn(*mut TyperTestMonotonicityOperationNumberToUint8ClampedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_UINT8_CLAMPED_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberToUint8ClampedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberToUint8ClampedTestVtable {
        destroy: TyperTestMonotonicityOperationNumberToUint8ClampedTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberToUint8ClampedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberToUint8ClampedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberTruncTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberTruncTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberTruncTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberTruncTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberTruncTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberTruncTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberTruncTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TRUNC_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberTruncTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberTruncTestVtable {
        destroy: TyperTestMonotonicityOperationNumberTruncTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberTruncTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberTruncTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberAddTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_16>(
                TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_16 { this_: this }
            )
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_add_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    585,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberAddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberAddTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberAddTest>::new_typer_test_monotonicity_operation_number_add_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberAtan2Test {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberAtan2Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_9>(
                TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_9 { this_: this }
            )
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ATAN2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_atan2_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ATAN2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberAtan2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberAtan2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    585,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberAtan2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberAtan2Test>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberAtan2Test>::new_typer_test_monotonicity_operation_number_atan2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberBitwiseAndTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberBitwiseAndTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_2>(
                TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_2 { this_: this }
            )
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_BITWISE_AND_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_bitwise_and_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_BITWISE_AND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberBitwiseAndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberBitwiseAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    585,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberBitwiseAndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberBitwiseAndTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberBitwiseAndTest>::new_typer_test_monotonicity_operation_number_bitwise_and_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberBitwiseOrTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberBitwiseOrTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_12>(
                TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_12 { this_: this }
            )
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_BITWISE_OR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_bitwise_or_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_BITWISE_OR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberBitwiseOrTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberBitwiseOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    585,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberBitwiseOrTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberBitwiseOrTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberBitwiseOrTest>::new_typer_test_monotonicity_operation_number_bitwise_or_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberBitwiseXorTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberBitwiseXorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_3>(
                TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_3 { this_: this }
            )
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_BITWISE_XOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_bitwise_xor_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_BITWISE_XOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberBitwiseXorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberBitwiseXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    585,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberBitwiseXorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberBitwiseXorTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberBitwiseXorTest>::new_typer_test_monotonicity_operation_number_bitwise_xor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberDivideTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberDivideTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_6>(
                TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_6 { this_: this }
            )
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_DIVIDE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_divide_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_DIVIDE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberDivideTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberDivide".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    585,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberDivideTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberDivideTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberDivideTest>::new_typer_test_monotonicity_operation_number_divide_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberImulTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberImulTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_5>(
                TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_5 { this_: this }
            )
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_IMUL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_imul_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_IMUL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberImulTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberImul".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    585,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberImulTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberImulTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberImulTest>::new_typer_test_monotonicity_operation_number_imul_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberMaxTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberMaxTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_8>(
                TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_8 { this_: this }
            )
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_MAX_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_max_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_MAX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberMaxTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberMax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    585,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberMaxTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberMaxTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberMaxTest>::new_typer_test_monotonicity_operation_number_max_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberMinTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberMinTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_7>(
                TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_7 { this_: this }
            )
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_MIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_min_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_MIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberMinTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberMin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    585,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberMinTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberMinTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberMinTest>::new_typer_test_monotonicity_operation_number_min_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberModulusTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberModulusTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_10>(
                TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_10 { this_: this }
            )
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_MODULUS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_modulus_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_MODULUS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberModulusTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberModulus".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    585,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberModulusTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberModulusTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberModulusTest>::new_typer_test_monotonicity_operation_number_modulus_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberMultiplyTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberMultiplyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_15>(
                TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_15 { this_: this }
            )
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_MULTIPLY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_multiply_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_MULTIPLY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberMultiplyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberMultiply".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    585,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberMultiplyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberMultiplyTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberMultiplyTest>::new_typer_test_monotonicity_operation_number_multiply_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberPowTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberPowTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_13>(
                TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_13 { this_: this }
            )
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_POW_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_pow_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_POW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberPowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberPow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    585,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberPowTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberPowTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberPowTest>::new_typer_test_monotonicity_operation_number_pow_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberShiftLeftTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberShiftLeftTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_11>(
                TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_11 { this_: this }
            )
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SHIFT_LEFT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_shift_left_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SHIFT_LEFT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberShiftLeftTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberShiftLeft".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    585,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberShiftLeftTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberShiftLeftTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberShiftLeftTest>::new_typer_test_monotonicity_operation_number_shift_left_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberShiftRightLogicalTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberShiftRightLogicalTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure>(
                TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure { this_: this }
            )
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SHIFT_RIGHT_LOGICAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_shift_right_logical_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SHIFT_RIGHT_LOGICAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberShiftRightLogicalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberShiftRightLogical".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    585,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberShiftRightLogicalTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TyperTestMonotonicityOperationNumberShiftRightLogicalTest>,
                >(TestFactoryImplVtable::<
                    TyperTestMonotonicityOperationNumberShiftRightLogicalTest,
                >::new_typer_test_monotonicity_operation_number_shift_right_logical_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberShiftRightTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberShiftRightTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_14>(
                TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_14 { this_: this }
            )
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SHIFT_RIGHT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_shift_right_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SHIFT_RIGHT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberShiftRightTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberShiftRight".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    585,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberShiftRightTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberShiftRightTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberShiftRightTest>::new_typer_test_monotonicity_operation_number_shift_right_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSubtractTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationNumberSubtractTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_4>(
                TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_4 { this_: this }
            )
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SUBTRACT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_subtract_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SUBTRACT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationNumberSubtractTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_NumberSubtract".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    585,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            UniquePtrTyperTestMonotonicityOperationNumberSubtractTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationNumberSubtractTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationNumberSubtractTest>::new_typer_test_monotonicity_operation_number_subtract_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl tunable::Call<Type, Type, Type> for TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_16 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_16::call(this, type1, type2)
    }
}

impl tunable::Call<Type, Type, Type> for TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_9 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_9::call(this, type1, type2)
    }
}

impl tunable::Call<Type, Type, Type> for TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_2::call(this, type1, type2)
    }
}

impl tunable::Call<Type, Type, Type> for TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_12 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_12::call(this, type1, type2)
    }
}

impl tunable::Call<Type, Type, Type> for TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_3::call(this, type1, type2)
    }
}

impl tunable::Call<Type, Type, Type> for TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_6 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_6::call(this, type1, type2)
    }
}

impl tunable::Call<Type, Type, Type> for TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_5 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_5::call(this, type1, type2)
    }
}

impl tunable::Call<Type, Type, Type> for TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_8 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_8::call(this, type1, type2)
    }
}

impl tunable::Call<Type, Type, Type> for TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_7 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_7::call(this, type1, type2)
    }
}

impl tunable::Call<Type, Type, Type> for TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_10 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_10::call(this, type1, type2)
    }
}

impl tunable::Call<Type, Type, Type> for TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_15 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_15::call(this, type1, type2)
    }
}

impl tunable::Call<Type, Type, Type> for TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_13 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_13::call(this, type1, type2)
    }
}

impl tunable::Call<Type, Type, Type> for TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_11 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_11::call(this, type1, type2)
    }
}

impl tunable::Call<Type, Type, Type> for TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure::call(this, type1, type2)
    }
}

impl tunable::Call<Type, Type, Type> for TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_14 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_14::call(this, type1, type2)
    }
}

impl tunable::Call<Type, Type, Type> for TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_4::call(this, type1, type2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_14 {
    pub this_: *mut TyperTestMonotonicityOperationNumberShiftRightTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_11 {
    pub this_: *mut TyperTestMonotonicityOperationNumberShiftLeftTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_4 {
    pub this_: *mut TyperTestMonotonicityOperationNumberSubtractTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_13 {
    pub this_: *mut TyperTestMonotonicityOperationNumberPowTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_6 {
    pub this_: *mut TyperTestMonotonicityOperationNumberDivideTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_7 {
    pub this_: *mut TyperTestMonotonicityOperationNumberMinTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_3 {
    pub this_: *mut TyperTestMonotonicityOperationNumberBitwiseXorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure {
    pub this_: *mut TyperTestMonotonicityOperationNumberShiftRightLogicalTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_12 {
    pub this_: *mut TyperTestMonotonicityOperationNumberBitwiseOrTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_9 {
    pub this_: *mut TyperTestMonotonicityOperationNumberAtan2Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_5 {
    pub this_: *mut TyperTestMonotonicityOperationNumberImulTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_2 {
    pub this_: *mut TyperTestMonotonicityOperationNumberBitwiseAndTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_8 {
    pub this_: *mut TyperTestMonotonicityOperationNumberMaxTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_15 {
    pub this_: *mut TyperTestMonotonicityOperationNumberMultiplyTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_16 {
    pub this_: *mut TyperTestMonotonicityOperationNumberAddTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_10 {
    pub this_: *mut TyperTestMonotonicityOperationNumberModulusTest,
}

impl TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_16 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::number_add(&raw mut (*(*this).this_).base.operation_typer, type1, type2)
    }
}

impl TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_9 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::number_atan2(&raw mut (*(*this).this_).base.operation_typer, type1, type2)
    }
}

impl TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::number_bitwise_and(&raw mut (*(*this).this_).base.operation_typer, type1, type2)
    }
}

impl TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_12 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::number_bitwise_or(&raw mut (*(*this).this_).base.operation_typer, type1, type2)
    }
}

impl TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::number_bitwise_xor(&raw mut (*(*this).this_).base.operation_typer, type1, type2)
    }
}

impl TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_6 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::number_divide(&raw mut (*(*this).this_).base.operation_typer, type1, type2)
    }
}

impl TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_5 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::number_imul(&raw mut (*(*this).this_).base.operation_typer, type1, type2)
    }
}

impl TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_8 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::number_max(&raw mut (*(*this).this_).base.operation_typer, type1, type2)
    }
}

impl TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_7 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::number_min(&raw mut (*(*this).this_).base.operation_typer, type1, type2)
    }
}

impl TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_10 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::number_modulus(&raw mut (*(*this).this_).base.operation_typer, type1, type2)
    }
}

impl TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_15 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::number_multiply(&raw mut (*(*this).this_).base.operation_typer, type1, type2)
    }
}

impl TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_13 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::number_pow(&raw mut (*(*this).this_).base.operation_typer, type1, type2)
    }
}

impl TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_11 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::number_shift_left(&raw mut (*(*this).this_).base.operation_typer, type1, type2)
    }
}

impl TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::number_shift_right_logical(&raw mut (*(*this).this_).base.operation_typer, type1, type2)
    }
}

impl TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_14 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::number_shift_right(&raw mut (*(*this).this_).base.operation_typer, type1, type2)
    }
}

impl TyperTestMonotonicityOperationNumberShiftRightLogicalTestTestBodyClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::number_subtract(&raw mut (*(*this).this_).base.operation_typer, type1, type2)
    }
}

impl TyperTestMonotonicityOperationNumberAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ADD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberAtan2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ATAN2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberBitwiseAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_BITWISE_AND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberBitwiseOrTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_BITWISE_OR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberBitwiseXorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_BITWISE_XOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberDivideTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_DIVIDE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberImulTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_IMUL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberMaxTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_MAX_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberMinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_MIN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberModulusTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_MODULUS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberMultiplyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_MULTIPLY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberPowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_POW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberShiftLeftTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SHIFT_LEFT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberShiftRightLogicalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SHIFT_RIGHT_LOGICAL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberShiftRightTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SHIFT_RIGHT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationNumberSubtractTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SUBTRACT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberAddTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberAddTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberAddTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberAddTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberAddTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberAddTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberAddTestVtable {
        destroy: TyperTestMonotonicityOperationNumberAddTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberAtan2TestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberAtan2Test),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberAtan2Test),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberAtan2Test),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberAtan2Test),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberAtan2Test),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberAtan2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ATAN2_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberAtan2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberAtan2TestVtable {
        destroy: TyperTestMonotonicityOperationNumberAtan2Test::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberAtan2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberAtan2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberBitwiseAndTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberBitwiseAndTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberBitwiseAndTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberBitwiseAndTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberBitwiseAndTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberBitwiseAndTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberBitwiseAndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_BITWISE_AND_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberBitwiseAndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberBitwiseAndTestVtable {
        destroy: TyperTestMonotonicityOperationNumberBitwiseAndTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberBitwiseAndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberBitwiseAndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberBitwiseOrTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberBitwiseOrTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberBitwiseOrTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberBitwiseOrTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberBitwiseOrTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberBitwiseOrTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberBitwiseOrTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_BITWISE_OR_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberBitwiseOrTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberBitwiseOrTestVtable {
        destroy: TyperTestMonotonicityOperationNumberBitwiseOrTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberBitwiseOrTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberBitwiseOrTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberBitwiseXorTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberBitwiseXorTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberBitwiseXorTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberBitwiseXorTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberBitwiseXorTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberBitwiseXorTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberBitwiseXorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_BITWISE_XOR_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberBitwiseXorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberBitwiseXorTestVtable {
        destroy: TyperTestMonotonicityOperationNumberBitwiseXorTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberBitwiseXorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberBitwiseXorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberDivideTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberDivideTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberDivideTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberDivideTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberDivideTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberDivideTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberDivideTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_DIVIDE_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberDivideTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberDivideTestVtable {
        destroy: TyperTestMonotonicityOperationNumberDivideTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberDivideTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberDivideTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberImulTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberImulTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberImulTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberImulTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberImulTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberImulTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberImulTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_IMUL_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberImulTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberImulTestVtable {
        destroy: TyperTestMonotonicityOperationNumberImulTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberImulTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberImulTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberMaxTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberMaxTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberMaxTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberMaxTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberMaxTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberMaxTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberMaxTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_MAX_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberMaxTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberMaxTestVtable {
        destroy: TyperTestMonotonicityOperationNumberMaxTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberMaxTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberMaxTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberMinTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberMinTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberMinTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberMinTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberMinTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberMinTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberMinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_MIN_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberMinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberMinTestVtable {
        destroy: TyperTestMonotonicityOperationNumberMinTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberMinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberMinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberModulusTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberModulusTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberModulusTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberModulusTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberModulusTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberModulusTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberModulusTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_MODULUS_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberModulusTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberModulusTestVtable {
        destroy: TyperTestMonotonicityOperationNumberModulusTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberModulusTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberModulusTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberMultiplyTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberMultiplyTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberMultiplyTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberMultiplyTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberMultiplyTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberMultiplyTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberMultiplyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_MULTIPLY_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberMultiplyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberMultiplyTestVtable {
        destroy: TyperTestMonotonicityOperationNumberMultiplyTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberMultiplyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberMultiplyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberPowTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberPowTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberPowTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberPowTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberPowTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberPowTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberPowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_POW_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberPowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberPowTestVtable {
        destroy: TyperTestMonotonicityOperationNumberPowTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberPowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberPowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberShiftLeftTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberShiftLeftTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberShiftLeftTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberShiftLeftTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberShiftLeftTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberShiftLeftTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberShiftLeftTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SHIFT_LEFT_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberShiftLeftTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberShiftLeftTestVtable {
        destroy: TyperTestMonotonicityOperationNumberShiftLeftTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberShiftLeftTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberShiftLeftTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberShiftRightLogicalTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberShiftRightLogicalTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberShiftRightLogicalTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberShiftRightLogicalTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberShiftRightLogicalTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberShiftRightLogicalTest),
    pub setup:
        unsafe fn(*mut TyperTestMonotonicityOperationNumberShiftRightLogicalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SHIFT_RIGHT_LOGICAL_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberShiftRightLogicalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberShiftRightLogicalTestVtable {
        destroy: TyperTestMonotonicityOperationNumberShiftRightLogicalTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberShiftRightLogicalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberShiftRightLogicalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberShiftRightTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberShiftRightTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberShiftRightTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberShiftRightTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberShiftRightTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberShiftRightTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberShiftRightTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SHIFT_RIGHT_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberShiftRightTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberShiftRightTestVtable {
        destroy: TyperTestMonotonicityOperationNumberShiftRightTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberShiftRightTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberShiftRightTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSubtractTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationNumberSubtractTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationNumberSubtractTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationNumberSubtractTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationNumberSubtractTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationNumberSubtractTest),
    pub setup: unsafe fn(*mut TyperTestMonotonicityOperationNumberSubtractTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SUBTRACT_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationNumberSubtractTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationNumberSubtractTestVtable {
        destroy: TyperTestMonotonicityOperationNumberSubtractTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationNumberSubtractTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationNumberSubtractTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerAddTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<
                TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_5,
            >(TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_5 {
                this_: this
            })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_ADDITIVE_SAFE_INTEGER_ADD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_additive_safe_integer_add_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_ADDITIVE_SAFE_INTEGER_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    598,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            UniquePtrTyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerAddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerAddTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerAddTest>::new_typer_test_monotonicity_operation_speculative_additive_safe_integer_add_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerSubtractTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerSubtractTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<
                TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_15,
            >(TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_15 {
                this_: this
            })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_ADDITIVE_SAFE_INTEGER_SUBTRACT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_additive_safe_integer_subtract_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_ADDITIVE_SAFE_INTEGER_SUBTRACT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerSubtractTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    598,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            UniquePtrTyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerSubtractTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerSubtractTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerSubtractTest>::new_typer_test_monotonicity_operation_speculative_additive_safe_integer_subtract_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberAddTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationSpeculativeNumberAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<
                TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_9,
            >(TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_9 {
                this_: this
            })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_number_add_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationSpeculativeNumberAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_SpeculativeNumberAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    598,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            UniquePtrTyperTestMonotonicityOperationSpeculativeNumberAddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationSpeculativeNumberAddTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationSpeculativeNumberAddTest>::new_typer_test_monotonicity_operation_speculative_number_add_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberBitwiseAndTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationSpeculativeNumberBitwiseAndTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<
                TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_2,
            >(TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_2 {
                this_: this
            })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_BITWISE_AND_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_number_bitwise_and_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_BITWISE_AND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationSpeculativeNumberBitwiseAndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_SpeculativeNumberBitwiseAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    598,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            UniquePtrTyperTestMonotonicityOperationSpeculativeNumberBitwiseAndTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TyperTestMonotonicityOperationSpeculativeNumberBitwiseAndTest>,
                >(TestFactoryImplVtable::<
                    TyperTestMonotonicityOperationSpeculativeNumberBitwiseAndTest,
                >::new_typer_test_monotonicity_operation_speculative_number_bitwise_and_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberBitwiseOrTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationSpeculativeNumberBitwiseOrTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<
                TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_6,
            >(TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_6 {
                this_: this
            })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_BITWISE_OR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_number_bitwise_or_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_BITWISE_OR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationSpeculativeNumberBitwiseOrTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_SpeculativeNumberBitwiseOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    598,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            UniquePtrTyperTestMonotonicityOperationSpeculativeNumberBitwiseOrTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TyperTestMonotonicityOperationSpeculativeNumberBitwiseOrTest>,
                >(TestFactoryImplVtable::<
                    TyperTestMonotonicityOperationSpeculativeNumberBitwiseOrTest,
                >::new_typer_test_monotonicity_operation_speculative_number_bitwise_or_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberBitwiseXorTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationSpeculativeNumberBitwiseXorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<
                TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_4,
            >(TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_4 {
                this_: this
            })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_BITWISE_XOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_number_bitwise_xor_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_BITWISE_XOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationSpeculativeNumberBitwiseXorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_SpeculativeNumberBitwiseXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    598,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            UniquePtrTyperTestMonotonicityOperationSpeculativeNumberBitwiseXorTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TyperTestMonotonicityOperationSpeculativeNumberBitwiseXorTest>,
                >(TestFactoryImplVtable::<
                    TyperTestMonotonicityOperationSpeculativeNumberBitwiseXorTest,
                >::new_typer_test_monotonicity_operation_speculative_number_bitwise_xor_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberDivideTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationSpeculativeNumberDivideTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<
                TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_12,
            >(TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_12 {
                this_: this
            })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_DIVIDE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_number_divide_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_DIVIDE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationSpeculativeNumberDivideTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_SpeculativeNumberDivide".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    598,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            UniquePtrTyperTestMonotonicityOperationSpeculativeNumberDivideTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TyperTestMonotonicityOperationSpeculativeNumberDivideTest>,
                >(TestFactoryImplVtable::<
                    TyperTestMonotonicityOperationSpeculativeNumberDivideTest,
                >::new_typer_test_monotonicity_operation_speculative_number_divide_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberModulusTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationSpeculativeNumberModulusTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<
                TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_14,
            >(TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_14 {
                this_: this
            })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_MODULUS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_number_modulus_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_MODULUS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationSpeculativeNumberModulusTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_SpeculativeNumberModulus".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    598,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            UniquePtrTyperTestMonotonicityOperationSpeculativeNumberModulusTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TyperTestMonotonicityOperationSpeculativeNumberModulusTest>,
                >(TestFactoryImplVtable::<
                    TyperTestMonotonicityOperationSpeculativeNumberModulusTest,
                >::new_typer_test_monotonicity_operation_speculative_number_modulus_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberMultiplyTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationSpeculativeNumberMultiplyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<
                TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_13,
            >(TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_13 {
                this_: this
            })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_MULTIPLY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_number_multiply_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_MULTIPLY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationSpeculativeNumberMultiplyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_SpeculativeNumberMultiply".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    598,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            UniquePtrTyperTestMonotonicityOperationSpeculativeNumberMultiplyTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TyperTestMonotonicityOperationSpeculativeNumberMultiplyTest>,
                >(TestFactoryImplVtable::<
                    TyperTestMonotonicityOperationSpeculativeNumberMultiplyTest,
                >::new_typer_test_monotonicity_operation_speculative_number_multiply_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberPowTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationSpeculativeNumberPowTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<
                TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_7,
            >(TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_7 {
                this_: this
            })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_POW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_number_pow_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_POW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationSpeculativeNumberPowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_SpeculativeNumberPow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    598,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            UniquePtrTyperTestMonotonicityOperationSpeculativeNumberPowTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationSpeculativeNumberPowTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationSpeculativeNumberPowTest>::new_typer_test_monotonicity_operation_speculative_number_pow_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberShiftLeftTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationSpeculativeNumberShiftLeftTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<
                TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_11,
            >(TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_11 {
                this_: this
            })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_SHIFT_LEFT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_number_shift_left_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_SHIFT_LEFT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationSpeculativeNumberShiftLeftTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_SpeculativeNumberShiftLeft".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    598,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            UniquePtrTyperTestMonotonicityOperationSpeculativeNumberShiftLeftTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TyperTestMonotonicityOperationSpeculativeNumberShiftLeftTest>,
                >(TestFactoryImplVtable::<
                    TyperTestMonotonicityOperationSpeculativeNumberShiftLeftTest,
                >::new_typer_test_monotonicity_operation_speculative_number_shift_left_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberShiftRightLogicalTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationSpeculativeNumberShiftRightLogicalTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<
                TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_16,
            >(TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_16 {
                this_: this
            })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_SHIFT_RIGHT_LOGICAL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_number_shift_right_logical_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_SHIFT_RIGHT_LOGICAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationSpeculativeNumberShiftRightLogicalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_SpeculativeNumberShiftRightLogical".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    598,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            UniquePtrTyperTestMonotonicityOperationSpeculativeNumberShiftRightLogicalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationSpeculativeNumberShiftRightLogicalTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationSpeculativeNumberShiftRightLogicalTest>::new_typer_test_monotonicity_operation_speculative_number_shift_right_logical_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberShiftRightTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationSpeculativeNumberShiftRightTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<
                TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_10,
            >(TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_10 {
                this_: this
            })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_SHIFT_RIGHT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_number_shift_right_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_SHIFT_RIGHT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationSpeculativeNumberShiftRightTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_SpeculativeNumberShiftRight".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    598,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            UniquePtrTyperTestMonotonicityOperationSpeculativeNumberShiftRightTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TyperTestMonotonicityOperationSpeculativeNumberShiftRightTest>,
                >(TestFactoryImplVtable::<
                    TyperTestMonotonicityOperationSpeculativeNumberShiftRightTest,
                >::new_typer_test_monotonicity_operation_speculative_number_shift_right_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberSubtractTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationSpeculativeNumberSubtractTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<
                TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_3,
            >(TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_3 {
                this_: this
            })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_SUBTRACT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_number_subtract_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_SUBTRACT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationSpeculativeNumberSubtractTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_SpeculativeNumberSubtract".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    598,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            UniquePtrTyperTestMonotonicityOperationSpeculativeNumberSubtractTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TyperTestMonotonicityOperationSpeculativeNumberSubtractTest>,
                >(TestFactoryImplVtable::<
                    TyperTestMonotonicityOperationSpeculativeNumberSubtractTest,
                >::new_typer_test_monotonicity_operation_speculative_number_subtract_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure>(
                TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure { this_: this }
            )
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_SMALL_INTEGER_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_small_integer_add_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_SMALL_INTEGER_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationSpeculativeSmallIntegerAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_SpeculativeSmallIntegerAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    598,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            UniquePtrTyperTestMonotonicityOperationSpeculativeSmallIntegerAddTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTest>,
                >(TestFactoryImplVtable::<
                    TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTest,
                >::new_typer_test_monotonicity_operation_speculative_small_integer_add_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeSmallIntegerSubtractTest {
    pub base: TyperTest,
}

impl TyperTestMonotonicityOperationSpeculativeSmallIntegerSubtractTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            typer = function_68::construct::<
                TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_8,
            >(TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_8 {
                this_: this
            })
        );
        for _ in 0..(*this).base.repetitions {
            TyperTest::test_binary_monotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(function_68::new_copy(typer)).0,
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_SMALL_INTEGER_SUBTRACT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_small_integer_subtract_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_SMALL_INTEGER_SUBTRACT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestMonotonicityOperationSpeculativeSmallIntegerSubtractTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Monotonicity_Operation_SpeculativeSmallIntegerSubtract".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    598,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            UniquePtrTyperTestMonotonicityOperationSpeculativeSmallIntegerSubtractTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestMonotonicityOperationSpeculativeSmallIntegerSubtractTest>>(TestFactoryImplVtable::<TyperTestMonotonicityOperationSpeculativeSmallIntegerSubtractTest>::new_typer_test_monotonicity_operation_speculative_small_integer_subtract_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl tunable::Call<Type, Type, Type> for TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_5 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_5::call(this, type1, type2)
    }
}

impl tunable::Call<Type, Type, Type>
    for TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_15
{
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_15::call(this, type1, type2)
    }
}

impl tunable::Call<Type, Type, Type> for TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_9 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_9::call(this, type1, type2)
    }
}

impl tunable::Call<Type, Type, Type> for TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_2::call(this, type1, type2)
    }
}

impl tunable::Call<Type, Type, Type> for TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_6 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_6::call(this, type1, type2)
    }
}

impl tunable::Call<Type, Type, Type> for TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_4::call(this, type1, type2)
    }
}

impl tunable::Call<Type, Type, Type>
    for TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_12
{
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_12::call(this, type1, type2)
    }
}

impl tunable::Call<Type, Type, Type>
    for TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_14
{
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_14::call(this, type1, type2)
    }
}

impl tunable::Call<Type, Type, Type>
    for TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_13
{
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_13::call(this, type1, type2)
    }
}

impl tunable::Call<Type, Type, Type> for TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_7 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_7::call(this, type1, type2)
    }
}

impl tunable::Call<Type, Type, Type>
    for TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_11
{
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_11::call(this, type1, type2)
    }
}

impl tunable::Call<Type, Type, Type>
    for TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_16
{
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_16::call(this, type1, type2)
    }
}

impl tunable::Call<Type, Type, Type>
    for TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_10
{
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_10::call(this, type1, type2)
    }
}

impl tunable::Call<Type, Type, Type> for TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_3::call(this, type1, type2)
    }
}

impl tunable::Call<Type, Type, Type> for TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure::call(this, type1, type2)
    }
}

impl tunable::Call<Type, Type, Type> for TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_8 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_8::call(this, type1, type2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_7 {
    pub this_: *mut TyperTestMonotonicityOperationSpeculativeNumberPowTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_2 {
    pub this_: *mut TyperTestMonotonicityOperationSpeculativeNumberBitwiseAndTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_16 {
    pub this_: *mut TyperTestMonotonicityOperationSpeculativeNumberShiftRightLogicalTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_15 {
    pub this_: *mut TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerSubtractTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_11 {
    pub this_: *mut TyperTestMonotonicityOperationSpeculativeNumberShiftLeftTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_9 {
    pub this_: *mut TyperTestMonotonicityOperationSpeculativeNumberAddTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_8 {
    pub this_: *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerSubtractTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_4 {
    pub this_: *mut TyperTestMonotonicityOperationSpeculativeNumberBitwiseXorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_13 {
    pub this_: *mut TyperTestMonotonicityOperationSpeculativeNumberMultiplyTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_12 {
    pub this_: *mut TyperTestMonotonicityOperationSpeculativeNumberDivideTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure {
    pub this_: *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_5 {
    pub this_: *mut TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerAddTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_3 {
    pub this_: *mut TyperTestMonotonicityOperationSpeculativeNumberSubtractTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_14 {
    pub this_: *mut TyperTestMonotonicityOperationSpeculativeNumberModulusTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_6 {
    pub this_: *mut TyperTestMonotonicityOperationSpeculativeNumberBitwiseOrTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_10 {
    pub this_: *mut TyperTestMonotonicityOperationSpeculativeNumberShiftRightTest,
}

impl TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_5 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::speculative_additive_safe_integer_add(
            &raw mut (*(*this).this_).base.operation_typer,
            type1,
            type2,
        )
    }
}

impl TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_15 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::speculative_additive_safe_integer_subtract(
            &raw mut (*(*this).this_).base.operation_typer,
            type1,
            type2,
        )
    }
}

impl TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_9 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::speculative_number_add(&raw mut (*(*this).this_).base.operation_typer, type1, type2)
    }
}

impl TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::speculative_number_bitwise_and(&raw mut (*(*this).this_).base.operation_typer, type1, type2)
    }
}

impl TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_6 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::speculative_number_bitwise_or(&raw mut (*(*this).this_).base.operation_typer, type1, type2)
    }
}

impl TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::speculative_number_bitwise_xor(&raw mut (*(*this).this_).base.operation_typer, type1, type2)
    }
}

impl TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_12 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::speculative_number_divide(&raw mut (*(*this).this_).base.operation_typer, type1, type2)
    }
}

impl TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_14 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::speculative_number_modulus(&raw mut (*(*this).this_).base.operation_typer, type1, type2)
    }
}

impl TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_13 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::speculative_number_multiply(&raw mut (*(*this).this_).base.operation_typer, type1, type2)
    }
}

impl TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_7 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::speculative_number_pow(&raw mut (*(*this).this_).base.operation_typer, type1, type2)
    }
}

impl TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_11 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::speculative_number_shift_left(&raw mut (*(*this).this_).base.operation_typer, type1, type2)
    }
}

impl TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_16 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::speculative_number_shift_right_logical(
            &raw mut (*(*this).this_).base.operation_typer,
            type1,
            type2,
        )
    }
}

impl TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_10 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::speculative_number_shift_right(&raw mut (*(*this).this_).base.operation_typer, type1, type2)
    }
}

impl TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::speculative_number_subtract(&raw mut (*(*this).this_).base.operation_typer, type1, type2)
    }
}

impl TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::speculative_small_integer_add(&raw mut (*(*this).this_).base.operation_typer, type1, type2)
    }
}

impl TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestTestBodyClosure_8 {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::speculative_small_integer_subtract(&raw mut (*(*this).this_).base.operation_typer, type1, type2)
    }
}

impl TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_ADDITIVE_SAFE_INTEGER_ADD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerSubtractTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_ADDITIVE_SAFE_INTEGER_SUBTRACT_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationSpeculativeNumberAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_ADD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationSpeculativeNumberBitwiseAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_BITWISE_AND_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationSpeculativeNumberBitwiseOrTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_BITWISE_OR_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationSpeculativeNumberBitwiseXorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_BITWISE_XOR_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationSpeculativeNumberDivideTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_DIVIDE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationSpeculativeNumberModulusTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_MODULUS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationSpeculativeNumberMultiplyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_MULTIPLY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationSpeculativeNumberPowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_POW_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationSpeculativeNumberShiftLeftTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_SHIFT_LEFT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationSpeculativeNumberShiftRightLogicalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_SHIFT_RIGHT_LOGICAL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationSpeculativeNumberShiftRightTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_SHIFT_RIGHT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationSpeculativeNumberSubtractTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_SUBTRACT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_SMALL_INTEGER_ADD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

impl TyperTestMonotonicityOperationSpeculativeSmallIntegerSubtractTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_SMALL_INTEGER_SUBTRACT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerAddTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerAddTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerAddTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerAddTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerAddTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerAddTest),
    pub setup: unsafe fn(
        *mut TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerAddTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_ADDITIVE_SAFE_INTEGER_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerAddTestVtable {
        destroy: TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerAddTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerSubtractTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerSubtractTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerSubtractTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerSubtractTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerSubtractTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerSubtractTest),
    pub setup: unsafe fn(
        *mut TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerSubtractTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_ADDITIVE_SAFE_INTEGER_SUBTRACT_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerSubtractTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerSubtractTestVtable {
        destroy: TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerSubtractTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerSubtractTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerSubtractTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberAddTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberAddTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberAddTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberAddTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberAddTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberAddTest),
    pub setup:
        unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationSpeculativeNumberAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeNumberAddTestVtable {
        destroy: TyperTestMonotonicityOperationSpeculativeNumberAddTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationSpeculativeNumberAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationSpeculativeNumberAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberBitwiseAndTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberBitwiseAndTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberBitwiseAndTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberBitwiseAndTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberBitwiseAndTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberBitwiseAndTest),
    pub setup: unsafe fn(
        *mut TyperTestMonotonicityOperationSpeculativeNumberBitwiseAndTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_BITWISE_AND_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationSpeculativeNumberBitwiseAndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeNumberBitwiseAndTestVtable {
        destroy: TyperTestMonotonicityOperationSpeculativeNumberBitwiseAndTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationSpeculativeNumberBitwiseAndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationSpeculativeNumberBitwiseAndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberBitwiseOrTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberBitwiseOrTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberBitwiseOrTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberBitwiseOrTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberBitwiseOrTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberBitwiseOrTest),
    pub setup: unsafe fn(
        *mut TyperTestMonotonicityOperationSpeculativeNumberBitwiseOrTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_BITWISE_OR_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationSpeculativeNumberBitwiseOrTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeNumberBitwiseOrTestVtable {
        destroy: TyperTestMonotonicityOperationSpeculativeNumberBitwiseOrTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationSpeculativeNumberBitwiseOrTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationSpeculativeNumberBitwiseOrTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberBitwiseXorTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberBitwiseXorTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberBitwiseXorTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberBitwiseXorTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberBitwiseXorTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberBitwiseXorTest),
    pub setup: unsafe fn(
        *mut TyperTestMonotonicityOperationSpeculativeNumberBitwiseXorTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_BITWISE_XOR_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationSpeculativeNumberBitwiseXorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeNumberBitwiseXorTestVtable {
        destroy: TyperTestMonotonicityOperationSpeculativeNumberBitwiseXorTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationSpeculativeNumberBitwiseXorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationSpeculativeNumberBitwiseXorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberDivideTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberDivideTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberDivideTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberDivideTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberDivideTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberDivideTest),
    pub setup:
        unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberDivideTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_DIVIDE_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationSpeculativeNumberDivideTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeNumberDivideTestVtable {
        destroy: TyperTestMonotonicityOperationSpeculativeNumberDivideTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationSpeculativeNumberDivideTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationSpeculativeNumberDivideTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberModulusTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberModulusTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberModulusTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberModulusTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberModulusTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberModulusTest),
    pub setup: unsafe fn(
        *mut TyperTestMonotonicityOperationSpeculativeNumberModulusTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_MODULUS_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationSpeculativeNumberModulusTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeNumberModulusTestVtable {
        destroy: TyperTestMonotonicityOperationSpeculativeNumberModulusTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationSpeculativeNumberModulusTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationSpeculativeNumberModulusTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberMultiplyTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberMultiplyTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberMultiplyTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberMultiplyTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberMultiplyTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberMultiplyTest),
    pub setup: unsafe fn(
        *mut TyperTestMonotonicityOperationSpeculativeNumberMultiplyTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_MULTIPLY_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationSpeculativeNumberMultiplyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeNumberMultiplyTestVtable {
        destroy: TyperTestMonotonicityOperationSpeculativeNumberMultiplyTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationSpeculativeNumberMultiplyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationSpeculativeNumberMultiplyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberPowTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberPowTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberPowTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberPowTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberPowTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberPowTest),
    pub setup:
        unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberPowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_POW_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationSpeculativeNumberPowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeNumberPowTestVtable {
        destroy: TyperTestMonotonicityOperationSpeculativeNumberPowTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationSpeculativeNumberPowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationSpeculativeNumberPowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberShiftLeftTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberShiftLeftTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberShiftLeftTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberShiftLeftTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberShiftLeftTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberShiftLeftTest),
    pub setup: unsafe fn(
        *mut TyperTestMonotonicityOperationSpeculativeNumberShiftLeftTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_SHIFT_LEFT_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationSpeculativeNumberShiftLeftTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeNumberShiftLeftTestVtable {
        destroy: TyperTestMonotonicityOperationSpeculativeNumberShiftLeftTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationSpeculativeNumberShiftLeftTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationSpeculativeNumberShiftLeftTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberShiftRightLogicalTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberShiftRightLogicalTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberShiftRightLogicalTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberShiftRightLogicalTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberShiftRightLogicalTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberShiftRightLogicalTest),
    pub setup: unsafe fn(
        *mut TyperTestMonotonicityOperationSpeculativeNumberShiftRightLogicalTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_SHIFT_RIGHT_LOGICAL_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationSpeculativeNumberShiftRightLogicalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeNumberShiftRightLogicalTestVtable {
        destroy: TyperTestMonotonicityOperationSpeculativeNumberShiftRightLogicalTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationSpeculativeNumberShiftRightLogicalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationSpeculativeNumberShiftRightLogicalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberShiftRightTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberShiftRightTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberShiftRightTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberShiftRightTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberShiftRightTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberShiftRightTest),
    pub setup: unsafe fn(
        *mut TyperTestMonotonicityOperationSpeculativeNumberShiftRightTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_SHIFT_RIGHT_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationSpeculativeNumberShiftRightTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeNumberShiftRightTestVtable {
        destroy: TyperTestMonotonicityOperationSpeculativeNumberShiftRightTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationSpeculativeNumberShiftRightTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationSpeculativeNumberShiftRightTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberSubtractTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberSubtractTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberSubtractTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberSubtractTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberSubtractTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeNumberSubtractTest),
    pub setup: unsafe fn(
        *mut TyperTestMonotonicityOperationSpeculativeNumberSubtractTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_SUBTRACT_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationSpeculativeNumberSubtractTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeNumberSubtractTestVtable {
        destroy: TyperTestMonotonicityOperationSpeculativeNumberSubtractTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationSpeculativeNumberSubtractTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationSpeculativeNumberSubtractTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTest),
    pub setup: unsafe fn(
        *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_SMALL_INTEGER_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestVtable {
        destroy: TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeSmallIntegerSubtractTestVtable {
    pub destroy: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeSmallIntegerSubtractTest),
    pub delete: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeSmallIntegerSubtractTest),
    pub set_up: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeSmallIntegerSubtractTest),
    pub tear_down: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeSmallIntegerSubtractTest),
    pub test_body: unsafe fn(*mut TyperTestMonotonicityOperationSpeculativeSmallIntegerSubtractTest),
    pub setup: unsafe fn(
        *mut TyperTestMonotonicityOperationSpeculativeSmallIntegerSubtractTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_SMALL_INTEGER_SUBTRACT_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestMonotonicityOperationSpeculativeSmallIntegerSubtractTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeSmallIntegerSubtractTestVtable {
        destroy: TyperTestMonotonicityOperationSpeculativeSmallIntegerSubtractTest::destroy,
        delete: |p0| unsafe {
            TyperTestMonotonicityOperationSpeculativeSmallIntegerSubtractTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestMonotonicityOperationSpeculativeSmallIntegerSubtractTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestManualOperationNumberMaxTest {
    pub base: TyperTest,
}

impl TyperTestManualOperationNumberMaxTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            t = function_68::construct::<TyperTestManualOperationNumberMaxTestTestBodyClosure>(
                TyperTestManualOperationNumberMaxTestTestBodyClosure { this_: this }
            )
        );
        let zero = Type::constant(
            0.0,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        let zero_or_minuszero = Type::union_(
            zero,
            Type::minus_zero(),
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        let dot_five = Type::constant(
            0.5,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        let a = function_68::call(t, Type::minus_zero(), Type::minus_zero());
        check!(Type::is(&Type::minus_zero(), a), c"Type::MinusZero().Is(a)");
        let b = function_68::call(t, Type::minus_zero(), zero_or_minuszero);
        check!(Type::is(&Type::minus_zero(), b), c"Type::MinusZero().Is(b)");
        check!(Type::is(&raw const zero, b), c"zero.Is(b)");
        // Monotonicity.
        rt::check!(Type::is(&raw const a, b), v8_fatal, c"a.Is(b)");
        let c = function_68::call(t, zero_or_minuszero, Type::minus_zero());
        check!(Type::is(&Type::minus_zero(), c), c"Type::MinusZero().Is(c)");
        check!(Type::is(&raw const zero, c), c"zero.Is(c)");
        // Monotonicity.
        rt::check!(Type::is(&raw const a, c), v8_fatal, c"a.Is(c)");
        let d = function_68::call(t, zero_or_minuszero, zero_or_minuszero);
        check!(Type::is(&Type::minus_zero(), d), c"Type::MinusZero().Is(d)");
        check!(Type::is(&raw const zero, d), c"zero.Is(d)");
        // Monotonicity.
        rt::check!(Type::is(&raw const b, d), v8_fatal, c"b.Is(d)");
        // Monotonicity.
        rt::check!(Type::is(&raw const c, d), v8_fatal, c"c.Is(d)");
        let e = function_68::call(
            t,
            Type::minus_zero(),
            Type::union_(
                Type::minus_zero(),
                dot_five,
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                ),
            ),
        );
        check!(Type::is(&Type::minus_zero(), e), c"Type::MinusZero().Is(e)");
        check!(Type::is(&raw const dot_five, e), c"dot_five.Is(e)");
        // Monotonicity.
        rt::check!(Type::is(&raw const a, e), v8_fatal, c"a.Is(e)");
        let f = function_68::call(t, Type::minus_zero(), zero);
        check!(Type::is(&raw const zero, f), c"zero.Is(f)");
        // Monotonicity.
        rt::check!(Type::is(&raw const f, b), v8_fatal, c"f.Is(b)");
        let g = function_68::call(t, zero, Type::minus_zero());
        check!(Type::is(&raw const zero, g), c"zero.Is(g)");
        // Monotonicity.
        rt::check!(Type::is(&raw const g, c), v8_fatal, c"g.Is(c)");
        let h = function_68::call(t, Type::signed32(), Type::minus_zero());
        check!(Type::is(&Type::minus_zero(), h), c"Type::MinusZero().Is(h)");
        let i = function_68::call(t, Type::signed32(), zero_or_minuszero);
        // Monotonicity.
        rt::check!(Type::is(&raw const h, i), v8_fatal, c"h.Is(i)");
    }
}

pub static TYPER_TEST_MANUAL_OPERATION_NUMBER_MAX_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_manual_operation_number_max_test_test_info() {
    *TYPER_TEST_MANUAL_OPERATION_NUMBER_MAX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestManualOperationNumberMaxTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Manual_Operation_NumberMax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    601,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                601,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                601,
            ),
            UniquePtrTyperTestManualOperationNumberMaxTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestManualOperationNumberMaxTest>>(TestFactoryImplVtable::<TyperTestManualOperationNumberMaxTest>::new_typer_test_manual_operation_number_max_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestManualOperationNumberMaxTestTestBodyClosure {
    pub this_: *mut TyperTestManualOperationNumberMaxTest,
}

impl TyperTestManualOperationNumberMaxTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::number_max(&raw mut (*(*this).this_).base.operation_typer, type1, type2)
    }
}

impl TyperTestManualOperationNumberMaxTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MANUAL_OPERATION_NUMBER_MAX_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestManualOperationNumberMaxTestVtable {
    pub destroy: unsafe fn(*mut TyperTestManualOperationNumberMaxTest),
    pub delete: unsafe fn(*mut TyperTestManualOperationNumberMaxTest),
    pub set_up: unsafe fn(*mut TyperTestManualOperationNumberMaxTest),
    pub tear_down: unsafe fn(*mut TyperTestManualOperationNumberMaxTest),
    pub test_body: unsafe fn(*mut TyperTestManualOperationNumberMaxTest),
    pub setup: unsafe fn(*mut TyperTestManualOperationNumberMaxTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MANUAL_OPERATION_NUMBER_MAX_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestManualOperationNumberMaxTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestManualOperationNumberMaxTestVtable {
        destroy: TyperTestManualOperationNumberMaxTest::destroy,
        delete: |p0| unsafe {
            TyperTestManualOperationNumberMaxTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestManualOperationNumberMaxTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl tunable::Call<Type, Type, Type> for TyperTestManualOperationNumberMaxTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestManualOperationNumberMaxTestTestBodyClosure::call(this, type1, type2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestManualOperationNumberMinTest {
    pub base: TyperTest,
}

impl TyperTestManualOperationNumberMinTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            function_68,
            t = function_68::construct::<TyperTestManualOperationNumberMinTestTestBodyClosure>(
                TyperTestManualOperationNumberMinTestTestBodyClosure { this_: this }
            )
        );
        let zero = Type::constant(
            0.0,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        let zero_or_minuszero = Type::union_(
            zero,
            Type::minus_zero(),
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        let one = Type::constant(
            1.0,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        let minus_dot_five = Type::constant(
            -0.5,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        let a = function_68::call(t, Type::minus_zero(), Type::minus_zero());
        check!(Type::is(&Type::minus_zero(), a), c"Type::MinusZero().Is(a)");
        let b = function_68::call(t, Type::minus_zero(), zero_or_minuszero);
        check!(Type::is(&Type::minus_zero(), b), c"Type::MinusZero().Is(b)");
        check!(Type::is(&raw const zero, b), c"zero.Is(b)");
        // Monotonicity.
        rt::check!(Type::is(&raw const a, b), v8_fatal, c"a.Is(b)");
        let c = function_68::call(t, zero_or_minuszero, Type::minus_zero());
        check!(Type::is(&Type::minus_zero(), c), c"Type::MinusZero().Is(c)");
        check!(Type::is(&raw const zero, c), c"zero.Is(c)");
        // Monotonicity.
        rt::check!(Type::is(&raw const a, c), v8_fatal, c"a.Is(c)");
        let d = function_68::call(t, zero_or_minuszero, zero_or_minuszero);
        check!(Type::is(&Type::minus_zero(), d), c"Type::MinusZero().Is(d)");
        check!(Type::is(&raw const zero, d), c"zero.Is(d)");
        // Monotonicity.
        rt::check!(Type::is(&raw const b, d), v8_fatal, c"b.Is(d)");
        // Monotonicity.
        rt::check!(Type::is(&raw const c, d), v8_fatal, c"c.Is(d)");
        let e = function_68::call(
            t,
            Type::minus_zero(),
            Type::union_(
                Type::minus_zero(),
                minus_dot_five,
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                ),
            ),
        );
        check!(Type::is(&Type::minus_zero(), e), c"Type::MinusZero().Is(e)");
        check!(Type::is(&raw const minus_dot_five, e), c"minus_dot_five.Is(e)");
        // Monotonicity.
        rt::check!(Type::is(&raw const a, e), v8_fatal, c"a.Is(e)");
        let f = function_68::call(t, Type::minus_zero(), zero);
        check!(Type::is(&Type::minus_zero(), f), c"Type::MinusZero().Is(f)");
        // Monotonicity.
        rt::check!(Type::is(&raw const f, b), v8_fatal, c"f.Is(b)");
        let g = function_68::call(t, zero, Type::minus_zero());
        check!(Type::is(&Type::minus_zero(), g), c"Type::MinusZero().Is(g)");
        // Monotonicity.
        rt::check!(Type::is(&raw const g, c), v8_fatal, c"g.Is(c)");
        let h = function_68::call(t, one, Type::minus_zero());
        check!(Type::is(&Type::minus_zero(), h), c"Type::MinusZero().Is(h)");
        let i = function_68::call(t, Type::signed32(), Type::minus_zero());
        check!(Type::is(&Type::minus_zero(), i), c"Type::MinusZero().Is(i)");
        let j = function_68::call(t, Type::signed32(), zero_or_minuszero);
        // Monotonicity.
        rt::check!(Type::is(&raw const i, j), v8_fatal, c"i.Is(j)");
    }
}

pub static TYPER_TEST_MANUAL_OPERATION_NUMBER_MIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typer_test_manual_operation_number_min_test_test_info() {
    *TYPER_TEST_MANUAL_OPERATION_NUMBER_MIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTyperTestManualOperationNumberMinTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Manual_Operation_NumberMin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    650,
                );
                t_2.live()
            },
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                650,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                650,
            ),
            UniquePtrTyperTestManualOperationNumberMinTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TyperTestManualOperationNumberMinTest>>(TestFactoryImplVtable::<TyperTestManualOperationNumberMinTest>::new_typer_test_manual_operation_number_min_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestManualOperationNumberMinTestTestBodyClosure {
    pub this_: *mut TyperTestManualOperationNumberMinTest,
}

impl TyperTestManualOperationNumberMinTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::number_min(&raw mut (*(*this).this_).base.operation_typer, type1, type2)
    }
}

impl TyperTestManualOperationNumberMinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TyperTest::construct(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPER_TEST_MANUAL_OPERATION_NUMBER_MIN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TyperTest::destroy(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestManualOperationNumberMinTestVtable {
    pub destroy: unsafe fn(*mut TyperTestManualOperationNumberMinTest),
    pub delete: unsafe fn(*mut TyperTestManualOperationNumberMinTest),
    pub set_up: unsafe fn(*mut TyperTestManualOperationNumberMinTest),
    pub tear_down: unsafe fn(*mut TyperTestManualOperationNumberMinTest),
    pub test_body: unsafe fn(*mut TyperTestManualOperationNumberMinTest),
    pub setup: unsafe fn(*mut TyperTestManualOperationNumberMinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPER_TEST_MANUAL_OPERATION_NUMBER_MIN_TEST_VTABLE: rt::Const<(
    rt::VTable<TyperTestManualOperationNumberMinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTestManualOperationNumberMinTestVtable {
        destroy: TyperTestManualOperationNumberMinTest::destroy,
        delete: |p0| unsafe {
            TyperTestManualOperationNumberMinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TyperTestManualOperationNumberMinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl tunable::Call<Type, Type, Type> for TyperTestManualOperationNumberMinTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTestManualOperationNumberMinTestTestBodyClosure::call(this, type1, type2)
    }
}
