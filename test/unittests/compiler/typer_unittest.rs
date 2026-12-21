// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/typer-unittest.cc

use std::ptr;
use crate::lib::functional::{equal_to, function_2, function_4, greater, less, plus};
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
use crate::lib::string::string;
use crate::lib::utility::swap_mut;
use crate::lib::vector::vector;
use crate::src::base::logging::{check, check_6};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::common::globals::{MAX_INT, MIN_INT};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::js_heap_broker::CurrentHeapBrokerScope;
use crate::src::compiler::js_operator::{JSOperator, JSOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::operation_typer::OperationTyper;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::simplified_operator::{NumberOperationHint, SimplifiedOperatorBuilder};
use crate::src::compiler::turbofan_types::{RangeType, Type};
use crate::src::copies::base::overflowing_math::divide_f64;
use crate::src::handles::handles::Handle_2;
use crate::src::numbers::conversions::is_minus_zero;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::type_hints::CompareOperationHint;
use crate::src::utils::utils::{FeedbackSlot, modulo};
use crate::test_::common::types_fuzz::Types;
use crate::test_::unittests::compiler::graph_unittest::TypedGraphTest;
use crate::test_::unittests::copies::lib::functional::{greater_equal, less_equal, minus, multiplies};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_typer_test;
use crate::test_::unittests::test_utils::TestWithNativeContext;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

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
    pub context_node: Ptr<Node>,
    pub rng: Ptr<RandomNumberGenerator>,
    pub integers: vector<f64, allocator<f64>>,
    pub int32s: vector<f64, allocator<f64>>,
}

rt::derives!(TyperTest, base: TypedGraphTest);

impl TyperTest {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_VTABLE));
        self.int32s.destroy();
        self.integers.destroy();
        self.types.destroy();
        TypedGraphTest::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TypedGraphTest::construct(self, 3);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_VTABLE));
        self.m().repetitions = 50;
        _ = CurrentHeapBrokerScope::new(self.broker());
        self.operation_typer.construct(self.broker(), self.zone());
        self.types.construct(
            self.zone(),
            TestWithNativeContext::isolate(self),
            TestWithNativeContext::random_number_generator(self),
        );
        self.javascript.construct(self.zone());
        self.simplified.construct(self.zone());
        self.m().integers = vector::<f64, allocator<f64>>::new();
        self.m().int32s = vector::<f64, allocator<f64>>::new();
        self.m().context_node =
            self.graph().new_node_with_node(self.common().parameter(2, Ptr::null()), self.graph().start());
        self.m().rng = TestWithNativeContext::random_number_generator(self);
        self.integers.push_back_move(0.0);
        self.integers.push_back_move(0.0);
        self.integers.push_back_move(-1.0);
        self.integers.push_back_move(1.0);
        self.integers.push_back_move(-f64::INFINITY);
        self.integers.push_back_move(f64::INFINITY);
        for _ in 0..5i32 {
            let mut x = self.rng.next_int() as f64;
            self.integers.push_back_copy(x);
            x *= self.rng.next_int() as f64;
            if !is_minus_zero(x) {
                self.integers.push_back_copy(x);
            }
        }
        self.int32s.push_back_move(0.0);
        self.int32s.push_back_move(0.0);
        self.int32s.push_back_move(-1.0);
        self.int32s.push_back_move(1.0);
        self.int32s.push_back_move(MIN_INT as f64);
        self.int32s.push_back_move(MAX_INT as f64);
        for _ in 0..10i32 {
            self.int32s.push_back_move(self.rng.next_int() as f64);
        }
    }

    #[inline]
    pub unsafe fn type_unary_op(&self, op: Ptr<Operator>, type0: Type) -> Type {
        let p0 = self.parameter(0);
        NodeProperties::set_type(p0, type0);
        rt::scoped!(vector<Ptr<Node>, allocator<Ptr<Node>>>, inputs = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new());
        inputs.push_back_copy(p0);
        if OperatorProperties::has_context_input(op) {
            inputs.push_back_copy(self.context_node);
        }
        let mut i: i32 = 0;
        while i < OperatorProperties::get_frame_state_input_count(op) {
            inputs.push_back_move(self.empty_frame_state());
            i += 1;
        }
        let mut i: i32 = 0;
        while i < op.effect_input_count() {
            inputs.push_back_move(self.graph().start());
            i += 1;
        }
        let mut i: i32 = 0;
        while i < op.control_input_count() {
            inputs.push_back_move(self.graph().start());
            i += 1;
        }
        let n = self.graph().new_node_with_input_count(op, inputs.size() as i32, inputs.front_mut(), false);
        NodeProperties::get_type(n)
    }

    #[inline]
    pub unsafe fn undefined_constant(&self) -> Ptr<Node> {
        let value =
            Handle_2::<HeapObject>::from_handle(TestWithNativeContext::isolate(self).factory().undefined_value());
        self.graph().new_node_2(self.common().heap_constant(value.p()))
    }

    #[inline]
    pub unsafe fn type_binary_op(&self, op: Ptr<Operator>, lhs: Type, rhs: Type) -> Type {
        let p0 = self.parameter(0);
        let p1 = self.parameter(1);
        NodeProperties::set_type(p0, lhs);
        NodeProperties::set_type(p1, rhs);
        rt::scoped!(vector<Ptr<Node>, allocator<Ptr<Node>>>, inputs = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new());
        inputs.push_back_copy(p0);
        inputs.push_back_copy(p1);
        if JSOperator::is_binary_with_feedback(op.opcode()) {
            inputs.push_back_move(self.undefined_constant()); // Feedback vector.
        }
        if OperatorProperties::has_context_input(op) {
            inputs.push_back_copy(self.context_node);
        }
        let mut i: i32 = 0;
        while i < OperatorProperties::get_frame_state_input_count(op) {
            inputs.push_back_move(self.empty_frame_state());
            i += 1;
        }
        let mut i: i32 = 0;
        while i < op.effect_input_count() {
            inputs.push_back_move(self.graph().start());
            i += 1;
        }
        let mut i: i32 = 0;
        while i < op.control_input_count() {
            inputs.push_back_move(self.graph().start());
            i += 1;
        }
        let n = self.graph().new_node_with_input_count(op, inputs.size() as i32, inputs.front_mut(), false);
        NodeProperties::get_type(n)
    }

    #[inline]
    pub unsafe fn random_range(&self, int32: bool) -> Type {
        let numbers: Ptr<vector<f64, allocator<f64>>> = if int32 { self.int32s.p() } else { self.integers.p() };
        let i = *numbers.index_mut(self.rng.next_int_with_max(numbers.size() as i32) as usize);
        let j = *numbers.index_mut(self.rng.next_int_with_max(numbers.size() as i32) as usize);
        self.new_range(i, j)
    }

    #[inline]
    pub unsafe fn new_range(&self, mut i: f64, mut j: f64) -> Type {
        if i > j {
            swap_mut(i.p(), j.p());
        }
        Type::range_f64(i, j, self.zone())
    }

    #[inline]
    pub unsafe fn random_int_f64(&self, min: f64, max: f64) -> f64 {
        match self.rng.next_int_with_max(4) {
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
            return self.rng.next_int() as f64 * self.rng.next_int() as f64;
        }
        let result: f64 = rt::math::nearbyint(min + (max - min) * self.rng.next_double());
        if is_minus_zero(result) {
            return 0.0;
        }
        if isnan_f64(result) {
            return if self.rng.next_int_with_max(2) != 0 { min } else { max };
        }
        rt::dcheck!(min <= result && result <= max);
        result
    }

    #[inline]
    pub unsafe fn random_int(&self, range: Ptr<RangeType>) -> f64 { self.random_int_f64(range.min(), range.max()) }

    #[inline]
    pub unsafe fn random_subtype(&self, type_: Type) -> Type {
        let mut subtype = Type::new();
        loop {
            subtype = self.types.fuzz(4);
            if subtype.is(type_) {
                break;
            }
        }
        subtype
    }

    /// Careful, this function runs O(max_width^5) trials.
    #[inline]
    pub unsafe fn test_binary_arith_op_close_to_zero_fn(
        &self,
        op: Ptr<Operator>,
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
                    let r1 = self.new_range(lmin as f64, lmin.wrapping_add(width) as f64);
                    let r2 = self.new_range(rmin as f64, rmin.wrapping_add(width) as f64);
                    let expected_type = self.type_binary_op(op, r1, r2);
                    for x1 in lmin..lmin.wrapping_add(width) {
                        for x2 in rmin..rmin.wrapping_add(width) {
                            let result_value: f64 = rt::known(opfun)(x1 as f64, x2 as f64);
                            let result_type = Type::constant(result_value, self.zone());
                            expect_true_2!(
                                result_type.is(expected_type),
                                c"../../test/unittests/compiler/typer-unittest.cc",
                                c"result_type.Is(expected_type)",
                                187
                            );
                        }
                    }
                    rmin += 1;
                }
                lmin += 1;
            }
        }
    }

    #[inline]
    pub unsafe fn test_binary_arith_op_close_to_zero_f64_minus(&self, op: Ptr<Operator>, opfun: minus, max_width: i32) {
        let min_min: i32 = -2 - max_width / 2;
        let max_min: i32 = 2 + max_width / 2;
        for width in 0..max_width {
            let mut lmin = min_min;
            while lmin <= max_min {
                let mut rmin = min_min;
                while rmin <= max_min {
                    let r1 = self.new_range(lmin as f64, lmin.wrapping_add(width) as f64);
                    let r2 = self.new_range(rmin as f64, rmin.wrapping_add(width) as f64);
                    let expected_type = self.type_binary_op(op, r1, r2);
                    for x1 in lmin..lmin.wrapping_add(width) {
                        for x2 in rmin..rmin.wrapping_add(width) {
                            let result_value = opfun.call(x1 as f64, x2 as f64);
                            let result_type = Type::constant(result_value, self.zone());
                            expect_true_2!(
                                result_type.is(expected_type),
                                c"../../test/unittests/compiler/typer-unittest.cc",
                                c"result_type.Is(expected_type)",
                                187
                            );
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
        &self,
        op: Ptr<Operator>,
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
                    let r1 = self.new_range(lmin as f64, lmin.wrapping_add(width) as f64);
                    let r2 = self.new_range(rmin as f64, rmin.wrapping_add(width) as f64);
                    let expected_type = self.type_binary_op(op, r1, r2);
                    for x1 in lmin..lmin.wrapping_add(width) {
                        for x2 in rmin..rmin.wrapping_add(width) {
                            let result_value = opfun.call(x1 as f64, x2 as f64);
                            let result_type = Type::constant(result_value, self.zone());
                            expect_true_2!(
                                result_type.is(expected_type),
                                c"../../test/unittests/compiler/typer-unittest.cc",
                                c"result_type.Is(expected_type)",
                                187
                            );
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
        &self,
        op: Ptr<Operator>,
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
                    let r1 = self.new_range(lmin as f64, lmin.wrapping_add(width) as f64);
                    let r2 = self.new_range(rmin as f64, rmin.wrapping_add(width) as f64);
                    let expected_type = self.type_binary_op(op, r1, r2);
                    for x1 in lmin..lmin.wrapping_add(width) {
                        for x2 in rmin..rmin.wrapping_add(width) {
                            let result_value = opfun.call(x1 as f64, x2 as f64);
                            let result_type = Type::constant(result_value, self.zone());
                            expect_true_2!(
                                result_type.is(expected_type),
                                c"../../test/unittests/compiler/typer-unittest.cc",
                                c"result_type.Is(expected_type)",
                                187
                            );
                        }
                    }
                    rmin += 1;
                }
                lmin += 1;
            }
        }
    }

    #[inline]
    pub unsafe fn test_binary_arith_op_fn(&self, op: Ptr<Operator>, opfun: Option<unsafe fn(f64, f64) -> f64>) {
        self.test_binary_arith_op_close_to_zero_fn(op, opfun, 8);
        for _ in 0..100i32 {
            let r1 = self.random_range(false);
            let r2 = self.random_range(false);
            let expected_type = self.type_binary_op(op, r1, r2);
            for _ in 0..10i32 {
                let x1 = self.random_int(r1.as_range());
                let x2 = self.random_int(r2.as_range());
                let result_value: f64 = rt::known(opfun)(x1, x2);
                let result_type = Type::constant(result_value, self.zone());
                expect_true_2!(
                    result_type.is(expected_type),
                    c"../../test/unittests/compiler/typer-unittest.cc",
                    c"result_type.Is(expected_type)",
                    207
                );
            }
        }
        // Test extreme cases.
        let x1: f64 = 1e-308;
        let x2: f64 = -1e-308;
        let r1 = Type::constant(x1, self.zone());
        let r2 = Type::constant(x2, self.zone());
        let expected_type = self.type_binary_op(op, r1, r2);
        let result_value: f64 = rt::known(opfun)(x1, x2);
        let result_type = Type::constant(result_value, self.zone());
        expect_true_2!(
            result_type.is(expected_type),
            c"../../test/unittests/compiler/typer-unittest.cc",
            c"result_type.Is(expected_type)",
            218
        );
    }

    #[inline]
    pub unsafe fn test_binary_arith_op_f64_minus(&self, op: Ptr<Operator>, opfun: minus) {
        self.test_binary_arith_op_close_to_zero_f64_minus(op, opfun, 8);
        for _ in 0..100i32 {
            let r1 = self.random_range(false);
            let r2 = self.random_range(false);
            let expected_type = self.type_binary_op(op, r1, r2);
            for _ in 0..10i32 {
                let x1 = self.random_int(r1.as_range());
                let x2 = self.random_int(r2.as_range());
                let result_value = opfun.call(x1, x2);
                let result_type = Type::constant(result_value, self.zone());
                expect_true_2!(
                    result_type.is(expected_type),
                    c"../../test/unittests/compiler/typer-unittest.cc",
                    c"result_type.Is(expected_type)",
                    207
                );
            }
        }
        // Test extreme cases.
        let x1: f64 = 1e-308;
        let x2: f64 = -1e-308;
        let r1 = Type::constant(x1, self.zone());
        let r2 = Type::constant(x2, self.zone());
        let expected_type = self.type_binary_op(op, r1, r2);
        let result_value = opfun.call(x1, x2);
        let result_type = Type::constant(result_value, self.zone());
        expect_true_2!(
            result_type.is(expected_type),
            c"../../test/unittests/compiler/typer-unittest.cc",
            c"result_type.Is(expected_type)",
            218
        );
    }

    #[inline]
    pub unsafe fn test_binary_arith_op_f64_multiplies(&self, op: Ptr<Operator>, opfun: multiplies) {
        self.test_binary_arith_op_close_to_zero_f64_multiplies(op, opfun, 8);
        for _ in 0..100i32 {
            let r1 = self.random_range(false);
            let r2 = self.random_range(false);
            let expected_type = self.type_binary_op(op, r1, r2);
            for _ in 0..10i32 {
                let x1 = self.random_int(r1.as_range());
                let x2 = self.random_int(r2.as_range());
                let result_value = opfun.call(x1, x2);
                let result_type = Type::constant(result_value, self.zone());
                expect_true_2!(
                    result_type.is(expected_type),
                    c"../../test/unittests/compiler/typer-unittest.cc",
                    c"result_type.Is(expected_type)",
                    207
                );
            }
        }
        // Test extreme cases.
        let x1: f64 = 1e-308;
        let x2: f64 = -1e-308;
        let r1 = Type::constant(x1, self.zone());
        let r2 = Type::constant(x2, self.zone());
        let expected_type = self.type_binary_op(op, r1, r2);
        let result_value = opfun.call(x1, x2);
        let result_type = Type::constant(result_value, self.zone());
        expect_true_2!(
            result_type.is(expected_type),
            c"../../test/unittests/compiler/typer-unittest.cc",
            c"result_type.Is(expected_type)",
            218
        );
    }

    #[inline]
    pub unsafe fn test_binary_arith_op_f64_plus(&self, op: Ptr<Operator>, opfun: plus<f64>) {
        self.test_binary_arith_op_close_to_zero_f64_plus(op, opfun, 8);
        for _ in 0..100i32 {
            let r1 = self.random_range(false);
            let r2 = self.random_range(false);
            let expected_type = self.type_binary_op(op, r1, r2);
            for _ in 0..10i32 {
                let x1 = self.random_int(r1.as_range());
                let x2 = self.random_int(r2.as_range());
                let result_value = opfun.call(x1, x2);
                let result_type = Type::constant(result_value, self.zone());
                expect_true_2!(
                    result_type.is(expected_type),
                    c"../../test/unittests/compiler/typer-unittest.cc",
                    c"result_type.Is(expected_type)",
                    207
                );
            }
        }
        // Test extreme cases.
        let x1: f64 = 1e-308;
        let x2: f64 = -1e-308;
        let r1 = Type::constant(x1, self.zone());
        let r2 = Type::constant(x2, self.zone());
        let expected_type = self.type_binary_op(op, r1, r2);
        let result_value = opfun.call(x1, x2);
        let result_type = Type::constant(result_value, self.zone());
        expect_true_2!(
            result_type.is(expected_type),
            c"../../test/unittests/compiler/typer-unittest.cc",
            c"result_type.Is(expected_type)",
            218
        );
    }

    #[inline]
    pub unsafe fn test_binary_compare_op_equal_to(&self, op: Ptr<Operator>, opfun: equal_to<f64>) {
        for _ in 0..100i32 {
            let r1 = self.random_range(false);
            let r2 = self.random_range(false);
            let expected_type = self.type_binary_op(op, r1, r2);
            for _ in 0..10i32 {
                let x1 = self.random_int(r1.as_range());
                let x2 = self.random_int(r2.as_range());
                let result_value = opfun.call_f64(x1, x2);
                let result_type = Type::constant_js_heap_broker_object_ref(
                    self.broker(),
                    (if result_value { self.broker().true_value() } else { self.broker().false_value() }).base,
                    self.zone(),
                );
                expect_true_2!(
                    result_type.is(expected_type),
                    c"../../test/unittests/compiler/typer-unittest.cc",
                    c"result_type.Is(expected_type)",
                    235
                );
            }
        }
    }

    #[inline]
    pub unsafe fn test_binary_compare_op_greater(&self, op: Ptr<Operator>, opfun: greater<f64>) {
        for _ in 0..100i32 {
            let r1 = self.random_range(false);
            let r2 = self.random_range(false);
            let expected_type = self.type_binary_op(op, r1, r2);
            for _ in 0..10i32 {
                let x1 = self.random_int(r1.as_range());
                let x2 = self.random_int(r2.as_range());
                let result_value = opfun.call(x1, x2);
                let result_type = Type::constant_js_heap_broker_object_ref(
                    self.broker(),
                    (if result_value { self.broker().true_value() } else { self.broker().false_value() }).base,
                    self.zone(),
                );
                expect_true_2!(
                    result_type.is(expected_type),
                    c"../../test/unittests/compiler/typer-unittest.cc",
                    c"result_type.Is(expected_type)",
                    235
                );
            }
        }
    }

    #[inline]
    pub unsafe fn test_binary_compare_op_greater_equal(&self, op: Ptr<Operator>, opfun: greater_equal) {
        for _ in 0..100i32 {
            let r1 = self.random_range(false);
            let r2 = self.random_range(false);
            let expected_type = self.type_binary_op(op, r1, r2);
            for _ in 0..10i32 {
                let x1 = self.random_int(r1.as_range());
                let x2 = self.random_int(r2.as_range());
                let result_value = opfun.call(x1, x2);
                let result_type = Type::constant_js_heap_broker_object_ref(
                    self.broker(),
                    (if result_value { self.broker().true_value() } else { self.broker().false_value() }).base,
                    self.zone(),
                );
                expect_true_2!(
                    result_type.is(expected_type),
                    c"../../test/unittests/compiler/typer-unittest.cc",
                    c"result_type.Is(expected_type)",
                    235
                );
            }
        }
    }

    #[inline]
    pub unsafe fn test_binary_compare_op_less(&self, op: Ptr<Operator>, opfun: less<f64>) {
        for _ in 0..100i32 {
            let r1 = self.random_range(false);
            let r2 = self.random_range(false);
            let expected_type = self.type_binary_op(op, r1, r2);
            for _ in 0..10i32 {
                let x1 = self.random_int(r1.as_range());
                let x2 = self.random_int(r2.as_range());
                let result_value = opfun.call(x1, x2);
                let result_type = Type::constant_js_heap_broker_object_ref(
                    self.broker(),
                    (if result_value { self.broker().true_value() } else { self.broker().false_value() }).base,
                    self.zone(),
                );
                expect_true_2!(
                    result_type.is(expected_type),
                    c"../../test/unittests/compiler/typer-unittest.cc",
                    c"result_type.Is(expected_type)",
                    235
                );
            }
        }
    }

    #[inline]
    pub unsafe fn test_binary_compare_op_less_equal(&self, op: Ptr<Operator>, opfun: less_equal) {
        for _ in 0..100i32 {
            let r1 = self.random_range(false);
            let r2 = self.random_range(false);
            let expected_type = self.type_binary_op(op, r1, r2);
            for _ in 0..10i32 {
                let x1 = self.random_int(r1.as_range());
                let x2 = self.random_int(r2.as_range());
                let result_value = opfun.call(x1, x2);
                let result_type = Type::constant_js_heap_broker_object_ref(
                    self.broker(),
                    (if result_value { self.broker().true_value() } else { self.broker().false_value() }).base,
                    self.zone(),
                );
                expect_true_2!(
                    result_type.is(expected_type),
                    c"../../test/unittests/compiler/typer-unittest.cc",
                    c"result_type.Is(expected_type)",
                    235
                );
            }
        }
    }

    #[inline]
    pub unsafe fn test_binary_bit_op(&self, op: Ptr<Operator>, opfun: Option<unsafe fn(i32, i32) -> i32>) {
        for _ in 0..100i32 {
            let r1 = self.random_range(true);
            let r2 = self.random_range(true);
            let expected_type = self.type_binary_op(op, r1, r2);
            for _ in 0..10i32 {
                let x1: i32 = rt::f64_to_i32(self.random_int(r1.as_range()));
                let x2: i32 = rt::f64_to_i32(self.random_int(r2.as_range()));
                let result_value = rt::known(opfun)(x1, x2) as f64;
                let result_type = Type::constant(result_value, self.zone());
                expect_true_2!(
                    result_type.is(expected_type),
                    c"../../test/unittests/compiler/typer-unittest.cc",
                    c"result_type.Is(expected_type)",
                    251
                );
            }
        }
    }

    #[inline]
    pub unsafe fn test_unary_monotonicity(&self, typer: Ptr<function_2<*mut Type, Type>>, upper1: Type) {
        let type1 = Type::intersect(self.types.fuzz(4), upper1, self.zone());
        rt::dcheck!(type1.is(upper1));
        let type_ = typer.call(type1);
        let subtype1 = self.random_subtype(type1);
        let subtype = typer.call(subtype1);
        expect_true_2!(subtype.is(type_), c"../../test/unittests/compiler/typer-unittest.cc", c"subtype.Is(type)", 267);
    }

    #[inline]
    pub unsafe fn test_binary_monotonicity(
        &self,
        typer: Ptr<function_4<*mut Type, *mut Type, Type>>,
        upper1: Type,
        upper2: Type,
    ) {
        let type1 = Type::intersect(self.types.fuzz(4), upper1, self.zone());
        rt::dcheck!(type1.is(upper1));
        let type2 = Type::intersect(self.types.fuzz(4), upper2, self.zone());
        rt::dcheck!(type2.is(upper2));
        let type_ = typer.call(type1, type2);
        let subtype1 = self.random_subtype(type1);
        let subtype2 = self.random_subtype(type2);
        let subtype = typer.call(subtype1, subtype2);
        expect_true_2!(subtype.is(type_), c"../../test/unittests/compiler/typer-unittest.cc", c"subtype.Is(type)", 282);
    }

    #[inline]
    pub unsafe fn test_unary_monotonicity_operator(&self, op: Ptr<Operator>, upper1: Type) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.type_unary_op(op, type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), upper1);
        }
    }

    #[inline]
    pub unsafe fn test_binary_monotonicity_operator(&self, op: Ptr<Operator>, upper1: Type, upper2: Type) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.type_binary_op(op, type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0), upper1, upper2);
        }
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
    type_info: ptr::null(),
    slots: TyperTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub unsafe fn shift_left(x: i32, y: i32) -> i32 { ((x as u32) << (y & 0x1F)) as i32 }

pub unsafe fn shift_right(x: i32, y: i32) -> i32 { x >> (y & 0x1F) }

pub unsafe fn bit_or(x: i32, y: i32) -> i32 { x | y }

pub unsafe fn bit_and(x: i32, y: i32) -> i32 { x & y }

pub unsafe fn bit_xor(x: i32, y: i32) -> i32 { x ^ y }

pub unsafe fn divide_double_double(x: f64, y: f64) -> f64 { divide_f64(x, y) }

pub unsafe fn modulo_double_double(x: f64, y: f64) -> f64 { modulo(x, y) }

pub unsafe fn feedback_source_with_one_binary_slot(r: Ptr<TyperTest>) -> FeedbackSource {
    rt::local!(
        v = FeedbackSource::construct(
            FeedbackVector::new_with_one_binary_slot_for_testing(r.zone(), TestWithNativeContext::isolate(&*r)),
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

rt::derives!(TyperTestTypeJSAddTest, base: TyperTest);

impl TyperTestTypeJSAddTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_arith_op_f64_plus(
            self.javascript.add(Ptr::to(&mut feedback_source_with_one_binary_slot(self.p().cast()))),
            rt::zeroed!(plus<f64>),
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TypeJSAdd".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    331,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                331,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                331,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestTypeJSAddTest>(TestFactoryImpl::<
                    TyperTestTypeJSAddTest,
                >::new_typer_test_type_js_add_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestTypeJSAddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_TYPE_JS_ADD_TEST_VTABLE));
        // ------------------------------------------------------------------------------
        // Soundness
        //   For simplicity, we currently only test soundness on expression operators
        //   that have a direct equivalent in C++.  Also, testing is currently limited
        //   to ranges as input types.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: TyperTestTypeJSAddTestVtable {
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
pub struct TyperTestTypeJSSubtractTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestTypeJSSubtractTest, base: TyperTest);

impl TyperTestTypeJSSubtractTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_arith_op_f64_minus(
            self.javascript.subtract(Ptr::to(&mut feedback_source_with_one_binary_slot(self.p().cast()))),
            rt::zeroed!(minus),
        );
    }
}

pub static TYPER_TEST_TYPE_JS_SUBTRACT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_js_subtract_test_test_info() {
    *TYPER_TEST_TYPE_JS_SUBTRACT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TypeJSSubtract".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    336,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                336,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                336,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestTypeJSSubtractTest>(
                    TestFactoryImpl::<TyperTestTypeJSSubtractTest>::new_typer_test_type_js_subtract_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestTypeJSSubtractTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_TYPE_JS_SUBTRACT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: TyperTestTypeJSSubtractTestVtable {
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
pub struct TyperTestTypeJSMultiplyTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestTypeJSMultiplyTest, base: TyperTest);

impl TyperTestTypeJSMultiplyTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_arith_op_f64_multiplies(
            self.javascript.multiply(Ptr::to(&mut feedback_source_with_one_binary_slot(self.p().cast()))),
            rt::zeroed!(multiplies),
        );
    }
}

pub static TYPER_TEST_TYPE_JS_MULTIPLY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_js_multiply_test_test_info() {
    *TYPER_TEST_TYPE_JS_MULTIPLY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TypeJSMultiply".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    341,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                341,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                341,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestTypeJSMultiplyTest>(
                    TestFactoryImpl::<TyperTestTypeJSMultiplyTest>::new_typer_test_type_js_multiply_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestTypeJSMultiplyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_TYPE_JS_MULTIPLY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: TyperTestTypeJSMultiplyTestVtable {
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
pub struct TyperTestTypeJSDivideTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestTypeJSDivideTest, base: TyperTest);

impl TyperTestTypeJSDivideTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_arith_op_fn(
            self.javascript.divide(Ptr::to(&mut feedback_source_with_one_binary_slot(self.p().cast()))),
            Some(divide_double_double),
        );
    }
}

pub static TYPER_TEST_TYPE_JS_DIVIDE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_js_divide_test_test_info() {
    *TYPER_TEST_TYPE_JS_DIVIDE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TypeJSDivide".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    346,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                346,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                346,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestTypeJSDivideTest>(
                    TestFactoryImpl::<TyperTestTypeJSDivideTest>::new_typer_test_type_js_divide_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestTypeJSDivideTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_TYPE_JS_DIVIDE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: TyperTestTypeJSDivideTestVtable {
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
pub struct TyperTestTypeJSModulusTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestTypeJSModulusTest, base: TyperTest);

impl TyperTestTypeJSModulusTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_arith_op_fn(
            self.javascript.modulus(Ptr::to(&mut feedback_source_with_one_binary_slot(self.p().cast()))),
            Some(modulo_double_double),
        );
    }
}

pub static TYPER_TEST_TYPE_JS_MODULUS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_js_modulus_test_test_info() {
    *TYPER_TEST_TYPE_JS_MODULUS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TypeJSModulus".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    351,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                351,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                351,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestTypeJSModulusTest>(
                    TestFactoryImpl::<TyperTestTypeJSModulusTest>::new_typer_test_type_js_modulus_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestTypeJSModulusTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_TYPE_JS_MODULUS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: TyperTestTypeJSModulusTestVtable {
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
pub struct TyperTestTypeJSBitwiseOrTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestTypeJSBitwiseOrTest, base: TyperTest);

impl TyperTestTypeJSBitwiseOrTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_bit_op(
            self.javascript.bitwise_or(Ptr::to(&mut feedback_source_with_one_binary_slot(self.p().cast()))),
            Some(bit_or),
        );
    }
}

pub static TYPER_TEST_TYPE_JS_BITWISE_OR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_js_bitwise_or_test_test_info() {
    *TYPER_TEST_TYPE_JS_BITWISE_OR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TypeJSBitwiseOr".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    356,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                356,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                356,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestTypeJSBitwiseOrTest>(
                    TestFactoryImpl::<TyperTestTypeJSBitwiseOrTest>::new_typer_test_type_js_bitwise_or_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestTypeJSBitwiseOrTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_TYPE_JS_BITWISE_OR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: TyperTestTypeJSBitwiseOrTestVtable {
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
pub struct TyperTestTypeJSBitwiseAndTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestTypeJSBitwiseAndTest, base: TyperTest);

impl TyperTestTypeJSBitwiseAndTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_bit_op(
            self.javascript.bitwise_and(Ptr::to(&mut feedback_source_with_one_binary_slot(self.p().cast()))),
            Some(bit_and),
        );
    }
}

pub static TYPER_TEST_TYPE_JS_BITWISE_AND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_js_bitwise_and_test_test_info() {
    *TYPER_TEST_TYPE_JS_BITWISE_AND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TypeJSBitwiseAnd".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    361,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                361,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                361,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestTypeJSBitwiseAndTest>(
                    TestFactoryImpl::<TyperTestTypeJSBitwiseAndTest>::new_typer_test_type_js_bitwise_and_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestTypeJSBitwiseAndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_TYPE_JS_BITWISE_AND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: TyperTestTypeJSBitwiseAndTestVtable {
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
pub struct TyperTestTypeJSBitwiseXorTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestTypeJSBitwiseXorTest, base: TyperTest);

impl TyperTestTypeJSBitwiseXorTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_bit_op(
            self.javascript.bitwise_xor(Ptr::to(&mut feedback_source_with_one_binary_slot(self.p().cast()))),
            Some(bit_xor),
        );
    }
}

pub static TYPER_TEST_TYPE_JS_BITWISE_XOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_js_bitwise_xor_test_test_info() {
    *TYPER_TEST_TYPE_JS_BITWISE_XOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TypeJSBitwiseXor".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    366,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                366,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                366,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestTypeJSBitwiseXorTest>(
                    TestFactoryImpl::<TyperTestTypeJSBitwiseXorTest>::new_typer_test_type_js_bitwise_xor_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestTypeJSBitwiseXorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_TYPE_JS_BITWISE_XOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: TyperTestTypeJSBitwiseXorTestVtable {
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
pub struct TyperTestTypeJSShiftLeftTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestTypeJSShiftLeftTest, base: TyperTest);

impl TyperTestTypeJSShiftLeftTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_bit_op(
            self.javascript.shift_left(Ptr::to(&mut feedback_source_with_one_binary_slot(self.p().cast()))),
            Some(shift_left),
        );
    }
}

pub static TYPER_TEST_TYPE_JS_SHIFT_LEFT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_js_shift_left_test_test_info() {
    *TYPER_TEST_TYPE_JS_SHIFT_LEFT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TypeJSShiftLeft".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    371,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                371,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                371,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestTypeJSShiftLeftTest>(
                    TestFactoryImpl::<TyperTestTypeJSShiftLeftTest>::new_typer_test_type_js_shift_left_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestTypeJSShiftLeftTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_TYPE_JS_SHIFT_LEFT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: TyperTestTypeJSShiftLeftTestVtable {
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
pub struct TyperTestTypeJSShiftRightTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestTypeJSShiftRightTest, base: TyperTest);

impl TyperTestTypeJSShiftRightTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_bit_op(
            self.javascript.shift_right(Ptr::to(&mut feedback_source_with_one_binary_slot(self.p().cast()))),
            Some(shift_right),
        );
    }
}

pub static TYPER_TEST_TYPE_JS_SHIFT_RIGHT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_js_shift_right_test_test_info() {
    *TYPER_TEST_TYPE_JS_SHIFT_RIGHT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TypeJSShiftRight".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    376,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                376,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                376,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestTypeJSShiftRightTest>(
                    TestFactoryImpl::<TyperTestTypeJSShiftRightTest>::new_typer_test_type_js_shift_right_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestTypeJSShiftRightTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_TYPE_JS_SHIFT_RIGHT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: TyperTestTypeJSShiftRightTestVtable {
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
pub struct TyperTestTypeJSLessThanTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestTypeJSLessThanTest, base: TyperTest);

impl TyperTestTypeJSLessThanTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_compare_op_less(self.javascript.less_than(CompareOperationHint::None), rt::zeroed!(less<f64>));
    }
}

pub static TYPER_TEST_TYPE_JS_LESS_THAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_js_less_than_test_test_info() {
    *TYPER_TEST_TYPE_JS_LESS_THAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TypeJSLessThan".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    381,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                381,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                381,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestTypeJSLessThanTest>(
                    TestFactoryImpl::<TyperTestTypeJSLessThanTest>::new_typer_test_type_js_less_than_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestTypeJSLessThanTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_TYPE_JS_LESS_THAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: TyperTestTypeJSLessThanTestVtable {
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
pub struct TyperTestTypeNumberLessThanTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestTypeNumberLessThanTest, base: TyperTest);

impl TyperTestTypeNumberLessThanTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_compare_op_less(self.simplified.number_less_than(), rt::zeroed!(less<f64>));
    }
}

pub static TYPER_TEST_TYPE_NUMBER_LESS_THAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_number_less_than_test_test_info() {
    *TYPER_TEST_TYPE_NUMBER_LESS_THAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TypeNumberLessThan".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    386,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                386,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                386,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestTypeNumberLessThanTest>(
                    TestFactoryImpl::<TyperTestTypeNumberLessThanTest>::new_typer_test_type_number_less_than_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestTypeNumberLessThanTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_TYPE_NUMBER_LESS_THAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestTypeNumberLessThanTestVtable {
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
pub struct TyperTestTypeSpeculativeNumberLessThanTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestTypeSpeculativeNumberLessThanTest, base: TyperTest);

impl TyperTestTypeSpeculativeNumberLessThanTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_compare_op_less(
            self.simplified.speculative_number_less_than(NumberOperationHint::NumberOrOddball),
            rt::zeroed!(less<f64>),
        );
    }
}

pub static TYPER_TEST_TYPE_SPECULATIVE_NUMBER_LESS_THAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_speculative_number_less_than_test_test_info() {
    *TYPER_TEST_TYPE_SPECULATIVE_NUMBER_LESS_THAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"TypeSpeculativeNumberLessThan".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 390)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 390), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 390), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestTypeSpeculativeNumberLessThanTest>(TestFactoryImpl::<TyperTestTypeSpeculativeNumberLessThanTest>::new_typer_test_type_speculative_number_less_than_test())).0).release().cast())
    };
}

impl TyperTestTypeSpeculativeNumberLessThanTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_TYPE_SPECULATIVE_NUMBER_LESS_THAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestTypeSpeculativeNumberLessThanTestVtable {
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
pub struct TyperTestTypeJSLessThanOrEqualTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestTypeJSLessThanOrEqualTest, base: TyperTest);

impl TyperTestTypeJSLessThanOrEqualTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_compare_op_less_equal(
            self.javascript.less_than_or_equal(CompareOperationHint::None),
            rt::zeroed!(less_equal),
        );
    }
}

pub static TYPER_TEST_TYPE_JS_LESS_THAN_OR_EQUAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_js_less_than_or_equal_test_test_info() {
    *TYPER_TEST_TYPE_JS_LESS_THAN_OR_EQUAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"TypeJSLessThanOrEqual".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 396)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 396), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 396), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestTypeJSLessThanOrEqualTest>(TestFactoryImpl::<TyperTestTypeJSLessThanOrEqualTest>::new_typer_test_type_js_less_than_or_equal_test())).0).release().cast())
    };
}

impl TyperTestTypeJSLessThanOrEqualTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_TYPE_JS_LESS_THAN_OR_EQUAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestTypeJSLessThanOrEqualTestVtable {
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
pub struct TyperTestTypeNumberLessThanOrEqualTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestTypeNumberLessThanOrEqualTest, base: TyperTest);

impl TyperTestTypeNumberLessThanOrEqualTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_compare_op_less_equal(self.simplified.number_less_than_or_equal(), rt::zeroed!(less_equal));
    }
}

pub static TYPER_TEST_TYPE_NUMBER_LESS_THAN_OR_EQUAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_number_less_than_or_equal_test_test_info() {
    *TYPER_TEST_TYPE_NUMBER_LESS_THAN_OR_EQUAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"TypeNumberLessThanOrEqual".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 401)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 401), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 401), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestTypeNumberLessThanOrEqualTest>(TestFactoryImpl::<TyperTestTypeNumberLessThanOrEqualTest>::new_typer_test_type_number_less_than_or_equal_test())).0).release().cast())
    };
}

impl TyperTestTypeNumberLessThanOrEqualTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_TYPE_NUMBER_LESS_THAN_OR_EQUAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestTypeNumberLessThanOrEqualTestVtable {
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
pub struct TyperTestTypeSpeculativeNumberLessThanOrEqualTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestTypeSpeculativeNumberLessThanOrEqualTest, base: TyperTest);

impl TyperTestTypeSpeculativeNumberLessThanOrEqualTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_compare_op_less_equal(
            self.simplified.speculative_number_less_than_or_equal(NumberOperationHint::NumberOrOddball),
            rt::zeroed!(less_equal),
        );
    }
}

pub static TYPER_TEST_TYPE_SPECULATIVE_NUMBER_LESS_THAN_OR_EQUAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_type_speculative_number_less_than_or_equal_test_test_info() {
    *TYPER_TEST_TYPE_SPECULATIVE_NUMBER_LESS_THAN_OR_EQUAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"TypeSpeculativeNumberLessThanOrEqual".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 406)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 406), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 406), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestTypeSpeculativeNumberLessThanOrEqualTest>(TestFactoryImpl::<TyperTestTypeSpeculativeNumberLessThanOrEqualTest>::new_typer_test_type_speculative_number_less_than_or_equal_test())).0).release().cast())
    };
}

impl TyperTestTypeSpeculativeNumberLessThanOrEqualTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_TYPE_SPECULATIVE_NUMBER_LESS_THAN_OR_EQUAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestTypeSpeculativeNumberLessThanOrEqualTestVtable {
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
pub struct TyperTestTypeJSGreaterThanTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestTypeJSGreaterThanTest, base: TyperTest);

impl TyperTestTypeJSGreaterThanTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_compare_op_greater(
            self.javascript.greater_than(CompareOperationHint::None),
            rt::zeroed!(greater<f64>),
        );
    }
}

pub static TYPER_TEST_TYPE_JS_GREATER_THAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_js_greater_than_test_test_info() {
    *TYPER_TEST_TYPE_JS_GREATER_THAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TypeJSGreaterThan".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    412,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                412,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                412,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestTypeJSGreaterThanTest>(
                    TestFactoryImpl::<TyperTestTypeJSGreaterThanTest>::new_typer_test_type_js_greater_than_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestTypeJSGreaterThanTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_TYPE_JS_GREATER_THAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: TyperTestTypeJSGreaterThanTestVtable {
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
pub struct TyperTestTypeJSGreaterThanOrEqualTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestTypeJSGreaterThanOrEqualTest, base: TyperTest);

impl TyperTestTypeJSGreaterThanOrEqualTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_compare_op_greater_equal(
            self.javascript.greater_than_or_equal(CompareOperationHint::None),
            rt::zeroed!(greater_equal),
        );
    }
}

pub static TYPER_TEST_TYPE_JS_GREATER_THAN_OR_EQUAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_js_greater_than_or_equal_test_test_info() {
    *TYPER_TEST_TYPE_JS_GREATER_THAN_OR_EQUAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"TypeJSGreaterThanOrEqual".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 418)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 418), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 418), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestTypeJSGreaterThanOrEqualTest>(TestFactoryImpl::<TyperTestTypeJSGreaterThanOrEqualTest>::new_typer_test_type_js_greater_than_or_equal_test())).0).release().cast())
    };
}

impl TyperTestTypeJSGreaterThanOrEqualTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_TYPE_JS_GREATER_THAN_OR_EQUAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestTypeJSGreaterThanOrEqualTestVtable {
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
pub struct TyperTestTypeJSEqualTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestTypeJSEqualTest, base: TyperTest);

impl TyperTestTypeJSEqualTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_compare_op_equal_to(
            self.javascript.equal(CompareOperationHint::None),
            rt::zeroed!(equal_to<f64>),
        );
    }
}

pub static TYPER_TEST_TYPE_JS_EQUAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_js_equal_test_test_info() {
    *TYPER_TEST_TYPE_JS_EQUAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TypeJSEqual".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    424,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                424,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                424,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestTypeJSEqualTest>(TestFactoryImpl::<
                    TyperTestTypeJSEqualTest,
                >::new_typer_test_type_js_equal_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestTypeJSEqualTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_TYPE_JS_EQUAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: TyperTestTypeJSEqualTestVtable {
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
pub struct TyperTestTypeNumberEqualTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestTypeNumberEqualTest, base: TyperTest);

impl TyperTestTypeNumberEqualTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_compare_op_equal_to(self.simplified.number_equal(), rt::zeroed!(equal_to<f64>));
    }
}

pub static TYPER_TEST_TYPE_NUMBER_EQUAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_number_equal_test_test_info() {
    *TYPER_TEST_TYPE_NUMBER_EQUAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TypeNumberEqual".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    429,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                429,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                429,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestTypeNumberEqualTest>(
                    TestFactoryImpl::<TyperTestTypeNumberEqualTest>::new_typer_test_type_number_equal_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestTypeNumberEqualTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_TYPE_NUMBER_EQUAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: TyperTestTypeNumberEqualTestVtable {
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
pub struct TyperTestTypeSpeculativeNumberEqualTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestTypeSpeculativeNumberEqualTest, base: TyperTest);

impl TyperTestTypeSpeculativeNumberEqualTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_compare_op_equal_to(
            self.simplified.speculative_number_equal(NumberOperationHint::NumberOrOddball),
            rt::zeroed!(equal_to<f64>),
        );
    }
}

pub static TYPER_TEST_TYPE_SPECULATIVE_NUMBER_EQUAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_speculative_number_equal_test_test_info() {
    *TYPER_TEST_TYPE_SPECULATIVE_NUMBER_EQUAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"TypeSpeculativeNumberEqual".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 433)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 433), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 433), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestTypeSpeculativeNumberEqualTest>(TestFactoryImpl::<TyperTestTypeSpeculativeNumberEqualTest>::new_typer_test_type_speculative_number_equal_test())).0).release().cast())
    };
}

impl TyperTestTypeSpeculativeNumberEqualTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_TYPE_SPECULATIVE_NUMBER_EQUAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestTypeSpeculativeNumberEqualTestVtable {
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

/// For numbers there's no difference between strict and non-strict equality.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestTypeJSStrictEqualTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestTypeJSStrictEqualTest, base: TyperTest);

impl TyperTestTypeJSStrictEqualTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_compare_op_equal_to(
            self.javascript.strict_equal(CompareOperationHint::None),
            rt::zeroed!(equal_to<f64>),
        );
    }
}

pub static TYPER_TEST_TYPE_JS_STRICT_EQUAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_type_js_strict_equal_test_test_info() {
    *TYPER_TEST_TYPE_JS_STRICT_EQUAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TypeJSStrictEqual".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    440,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                440,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                440,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestTypeJSStrictEqualTest>(
                    TestFactoryImpl::<TyperTestTypeJSStrictEqualTest>::new_typer_test_type_js_strict_equal_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestTypeJSStrictEqualTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_TYPE_JS_STRICT_EQUAL_TEST_VTABLE));
        // For numbers there's no difference between strict and non-strict equality.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: TyperTestTypeJSStrictEqualTestVtable {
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
pub struct TyperTestMonotonicityToLengthTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityToLengthTest, base: TyperTest);

impl TyperTestMonotonicityToLengthTest {
    pub unsafe fn test_body(&self) { self.test_unary_monotonicity_operator(self.javascript.to_length(), Type::any()); }
}

pub static TYPER_TEST_MONOTONICITY_TO_LENGTH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_to_length_test_test_info() {
    *TYPER_TEST_MONOTONICITY_TO_LENGTH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Monotonicity_ToLength".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    453,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                453,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                453,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityToLengthTest>(
                    TestFactoryImpl::<TyperTestMonotonicityToLengthTest>::new_typer_test_monotonicity_to_length_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestMonotonicityToLengthTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_TO_LENGTH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityToLengthTestVtable {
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
pub struct TyperTestMonotonicityToNameTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityToNameTest, base: TyperTest);

impl TyperTestMonotonicityToNameTest {
    pub unsafe fn test_body(&self) { self.test_unary_monotonicity_operator(self.javascript.to_name(), Type::any()); }
}

pub static TYPER_TEST_MONOTONICITY_TO_NAME_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_to_name_test_test_info() {
    *TYPER_TEST_MONOTONICITY_TO_NAME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Monotonicity_ToName".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    454,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                454,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                454,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityToNameTest>(
                    TestFactoryImpl::<TyperTestMonotonicityToNameTest>::new_typer_test_monotonicity_to_name_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestMonotonicityToNameTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_TO_NAME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityToNameTestVtable {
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
pub struct TyperTestMonotonicityToNumberTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityToNumberTest, base: TyperTest);

impl TyperTestMonotonicityToNumberTest {
    pub unsafe fn test_body(&self) { self.test_unary_monotonicity_operator(self.javascript.to_number(), Type::any()); }
}

pub static TYPER_TEST_MONOTONICITY_TO_NUMBER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_to_number_test_test_info() {
    *TYPER_TEST_MONOTONICITY_TO_NUMBER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Monotonicity_ToNumber".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    455,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                455,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                455,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityToNumberTest>(
                    TestFactoryImpl::<TyperTestMonotonicityToNumberTest>::new_typer_test_monotonicity_to_number_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestMonotonicityToNumberTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_TO_NUMBER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityToNumberTestVtable {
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
pub struct TyperTestMonotonicityToObjectTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityToObjectTest, base: TyperTest);

impl TyperTestMonotonicityToObjectTest {
    pub unsafe fn test_body(&self) { self.test_unary_monotonicity_operator(self.javascript.to_object(), Type::any()); }
}

pub static TYPER_TEST_MONOTONICITY_TO_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_to_object_test_test_info() {
    *TYPER_TEST_MONOTONICITY_TO_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Monotonicity_ToObject".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    456,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                456,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                456,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityToObjectTest>(
                    TestFactoryImpl::<TyperTestMonotonicityToObjectTest>::new_typer_test_monotonicity_to_object_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestMonotonicityToObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_TO_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityToObjectTestVtable {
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
pub struct TyperTestMonotonicityToStringTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityToStringTest, base: TyperTest);

impl TyperTestMonotonicityToStringTest {
    pub unsafe fn test_body(&self) { self.test_unary_monotonicity_operator(self.javascript.to_string(), Type::any()); }
}

pub static TYPER_TEST_MONOTONICITY_TO_STRING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_to_string_test_test_info() {
    *TYPER_TEST_MONOTONICITY_TO_STRING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Monotonicity_ToString".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    457,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                457,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                457,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityToStringTest>(
                    TestFactoryImpl::<TyperTestMonotonicityToStringTest>::new_typer_test_monotonicity_to_string_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestMonotonicityToStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_TO_STRING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityToStringTestVtable {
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
pub struct TyperTestMonotonicityEqualTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityEqualTest, base: TyperTest);

impl TyperTestMonotonicityEqualTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.javascript.equal(CompareOperationHint::None),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_EQUAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_equal_test_test_info() {
    *TYPER_TEST_MONOTONICITY_EQUAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Monotonicity_Equal".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    465,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                465,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                465,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityEqualTest>(
                    TestFactoryImpl::<TyperTestMonotonicityEqualTest>::new_typer_test_monotonicity_equal_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestMonotonicityEqualTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_EQUAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: TyperTestMonotonicityEqualTestVtable {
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
pub struct TyperTestMonotonicityStrictEqualTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityStrictEqualTest, base: TyperTest);

impl TyperTestMonotonicityStrictEqualTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.javascript.strict_equal(CompareOperationHint::None),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_STRICT_EQUAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_strict_equal_test_test_info() {
    *TYPER_TEST_MONOTONICITY_STRICT_EQUAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_StrictEqual".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 466)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 466), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 466), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityStrictEqualTest>(TestFactoryImpl::<TyperTestMonotonicityStrictEqualTest>::new_typer_test_monotonicity_strict_equal_test())).0).release().cast())
    };
}

impl TyperTestMonotonicityStrictEqualTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_STRICT_EQUAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityStrictEqualTestVtable {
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
pub struct TyperTestMonotonicityLessThanTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityLessThanTest, base: TyperTest);

impl TyperTestMonotonicityLessThanTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.javascript.less_than(CompareOperationHint::None),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_LESS_THAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_less_than_test_test_info() {
    *TYPER_TEST_MONOTONICITY_LESS_THAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Monotonicity_LessThan".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    467,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                467,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                467,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityLessThanTest>(
                    TestFactoryImpl::<TyperTestMonotonicityLessThanTest>::new_typer_test_monotonicity_less_than_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestMonotonicityLessThanTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_LESS_THAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityLessThanTestVtable {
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
pub struct TyperTestMonotonicityGreaterThanTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityGreaterThanTest, base: TyperTest);

impl TyperTestMonotonicityGreaterThanTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.javascript.greater_than(CompareOperationHint::None),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_GREATER_THAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_greater_than_test_test_info() {
    *TYPER_TEST_MONOTONICITY_GREATER_THAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_GreaterThan".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 468)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 468), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 468), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityGreaterThanTest>(TestFactoryImpl::<TyperTestMonotonicityGreaterThanTest>::new_typer_test_monotonicity_greater_than_test())).0).release().cast())
    };
}

impl TyperTestMonotonicityGreaterThanTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_GREATER_THAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityGreaterThanTestVtable {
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
pub struct TyperTestMonotonicityLessThanOrEqualTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityLessThanOrEqualTest, base: TyperTest);

impl TyperTestMonotonicityLessThanOrEqualTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.javascript.less_than_or_equal(CompareOperationHint::None),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_LESS_THAN_OR_EQUAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_less_than_or_equal_test_test_info() {
    *TYPER_TEST_MONOTONICITY_LESS_THAN_OR_EQUAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_LessThanOrEqual".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 469)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 469), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 469), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityLessThanOrEqualTest>(TestFactoryImpl::<TyperTestMonotonicityLessThanOrEqualTest>::new_typer_test_monotonicity_less_than_or_equal_test())).0).release().cast())
    };
}

impl TyperTestMonotonicityLessThanOrEqualTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_LESS_THAN_OR_EQUAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityLessThanOrEqualTestVtable {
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
pub struct TyperTestMonotonicityGreaterThanOrEqualTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityGreaterThanOrEqualTest, base: TyperTest);

impl TyperTestMonotonicityGreaterThanOrEqualTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.javascript.greater_than_or_equal(CompareOperationHint::None),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_GREATER_THAN_OR_EQUAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_greater_than_or_equal_test_test_info() {
    *TYPER_TEST_MONOTONICITY_GREATER_THAN_OR_EQUAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_GreaterThanOrEqual".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 470)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 470), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 470), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityGreaterThanOrEqualTest>(TestFactoryImpl::<TyperTestMonotonicityGreaterThanOrEqualTest>::new_typer_test_monotonicity_greater_than_or_equal_test())).0).release().cast())
    };
}

impl TyperTestMonotonicityGreaterThanOrEqualTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_GREATER_THAN_OR_EQUAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityGreaterThanOrEqualTestVtable {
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
pub struct TyperTestMonotonicityAddTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityAddTest, base: TyperTest);

impl TyperTestMonotonicityAddTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.javascript.add(Ptr::to(&mut feedback_source_with_one_binary_slot(self.p().cast()))),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_ADD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_add_test_test_info() {
    *TYPER_TEST_MONOTONICITY_ADD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Monotonicity_Add".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    479,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                479,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                479,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityAddTest>(
                    TestFactoryImpl::<TyperTestMonotonicityAddTest>::new_typer_test_monotonicity_add_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestMonotonicityAddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_ADD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: TyperTestMonotonicityAddTestVtable {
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
pub struct TyperTestMonotonicityBitwiseAndTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityBitwiseAndTest, base: TyperTest);

impl TyperTestMonotonicityBitwiseAndTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.javascript.bitwise_and(Ptr::to(&mut feedback_source_with_one_binary_slot(self.p().cast()))),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_BITWISE_AND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_bitwise_and_test_test_info() {
    *TYPER_TEST_MONOTONICITY_BITWISE_AND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_BitwiseAnd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 480)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 480), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 480), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityBitwiseAndTest>(TestFactoryImpl::<TyperTestMonotonicityBitwiseAndTest>::new_typer_test_monotonicity_bitwise_and_test())).0).release().cast())
    };
}

impl TyperTestMonotonicityBitwiseAndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_BITWISE_AND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityBitwiseAndTestVtable {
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
pub struct TyperTestMonotonicityBitwiseOrTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityBitwiseOrTest, base: TyperTest);

impl TyperTestMonotonicityBitwiseOrTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.javascript.bitwise_or(Ptr::to(&mut feedback_source_with_one_binary_slot(self.p().cast()))),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_BITWISE_OR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_bitwise_or_test_test_info() {
    *TYPER_TEST_MONOTONICITY_BITWISE_OR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Monotonicity_BitwiseOr".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    481,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                481,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                481,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityBitwiseOrTest>(
                    TestFactoryImpl::<TyperTestMonotonicityBitwiseOrTest>::new_typer_test_monotonicity_bitwise_or_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestMonotonicityBitwiseOrTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_BITWISE_OR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityBitwiseOrTestVtable {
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
pub struct TyperTestMonotonicityBitwiseXorTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityBitwiseXorTest, base: TyperTest);

impl TyperTestMonotonicityBitwiseXorTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.javascript.bitwise_xor(Ptr::to(&mut feedback_source_with_one_binary_slot(self.p().cast()))),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_BITWISE_XOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_bitwise_xor_test_test_info() {
    *TYPER_TEST_MONOTONICITY_BITWISE_XOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_BitwiseXor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 482)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 482), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 482), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityBitwiseXorTest>(TestFactoryImpl::<TyperTestMonotonicityBitwiseXorTest>::new_typer_test_monotonicity_bitwise_xor_test())).0).release().cast())
    };
}

impl TyperTestMonotonicityBitwiseXorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_BITWISE_XOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityBitwiseXorTestVtable {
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
pub struct TyperTestMonotonicityDivideTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityDivideTest, base: TyperTest);

impl TyperTestMonotonicityDivideTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.javascript.divide(Ptr::to(&mut feedback_source_with_one_binary_slot(self.p().cast()))),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_DIVIDE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_divide_test_test_info() {
    *TYPER_TEST_MONOTONICITY_DIVIDE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Monotonicity_Divide".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    483,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                483,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                483,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityDivideTest>(
                    TestFactoryImpl::<TyperTestMonotonicityDivideTest>::new_typer_test_monotonicity_divide_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestMonotonicityDivideTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_DIVIDE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: TyperTestMonotonicityDivideTestVtable {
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
pub struct TyperTestMonotonicityModulusTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityModulusTest, base: TyperTest);

impl TyperTestMonotonicityModulusTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.javascript.modulus(Ptr::to(&mut feedback_source_with_one_binary_slot(self.p().cast()))),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_MODULUS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_modulus_test_test_info() {
    *TYPER_TEST_MONOTONICITY_MODULUS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Monotonicity_Modulus".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    484,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                484,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                484,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityModulusTest>(
                    TestFactoryImpl::<TyperTestMonotonicityModulusTest>::new_typer_test_monotonicity_modulus_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestMonotonicityModulusTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_MODULUS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityModulusTestVtable {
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
pub struct TyperTestMonotonicityMultiplyTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityMultiplyTest, base: TyperTest);

impl TyperTestMonotonicityMultiplyTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.javascript.multiply(Ptr::to(&mut feedback_source_with_one_binary_slot(self.p().cast()))),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_MULTIPLY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_multiply_test_test_info() {
    *TYPER_TEST_MONOTONICITY_MULTIPLY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Monotonicity_Multiply".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    485,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                485,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                485,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityMultiplyTest>(
                    TestFactoryImpl::<TyperTestMonotonicityMultiplyTest>::new_typer_test_monotonicity_multiply_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestMonotonicityMultiplyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_MULTIPLY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityMultiplyTestVtable {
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
pub struct TyperTestMonotonicityShiftLeftTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityShiftLeftTest, base: TyperTest);

impl TyperTestMonotonicityShiftLeftTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.javascript.shift_left(Ptr::to(&mut feedback_source_with_one_binary_slot(self.p().cast()))),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SHIFT_LEFT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_shift_left_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SHIFT_LEFT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Monotonicity_ShiftLeft".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    486,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                486,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                486,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityShiftLeftTest>(
                    TestFactoryImpl::<TyperTestMonotonicityShiftLeftTest>::new_typer_test_monotonicity_shift_left_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestMonotonicityShiftLeftTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_SHIFT_LEFT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityShiftLeftTestVtable {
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
pub struct TyperTestMonotonicityShiftRightTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityShiftRightTest, base: TyperTest);

impl TyperTestMonotonicityShiftRightTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.javascript.shift_right(Ptr::to(&mut feedback_source_with_one_binary_slot(self.p().cast()))),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SHIFT_RIGHT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_shift_right_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SHIFT_RIGHT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_ShiftRight".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 487)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 487), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 487), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityShiftRightTest>(TestFactoryImpl::<TyperTestMonotonicityShiftRightTest>::new_typer_test_monotonicity_shift_right_test())).0).release().cast())
    };
}

impl TyperTestMonotonicityShiftRightTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_SHIFT_RIGHT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityShiftRightTestVtable {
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
pub struct TyperTestMonotonicityShiftRightLogicalTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityShiftRightLogicalTest, base: TyperTest);

impl TyperTestMonotonicityShiftRightLogicalTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.javascript.shift_right_logical(Ptr::to(&mut feedback_source_with_one_binary_slot(self.p().cast()))),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SHIFT_RIGHT_LOGICAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_shift_right_logical_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SHIFT_RIGHT_LOGICAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_ShiftRightLogical".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 488)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 488), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 488), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityShiftRightLogicalTest>(TestFactoryImpl::<TyperTestMonotonicityShiftRightLogicalTest>::new_typer_test_monotonicity_shift_right_logical_test())).0).release().cast())
    };
}

impl TyperTestMonotonicityShiftRightLogicalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_SHIFT_RIGHT_LOGICAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityShiftRightLogicalTestVtable {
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
pub struct TyperTestMonotonicitySubtractTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicitySubtractTest, base: TyperTest);

impl TyperTestMonotonicitySubtractTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.javascript.subtract(Ptr::to(&mut feedback_source_with_one_binary_slot(self.p().cast()))),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SUBTRACT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_subtract_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SUBTRACT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Monotonicity_Subtract".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    489,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                489,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                489,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicitySubtractTest>(
                    TestFactoryImpl::<TyperTestMonotonicitySubtractTest>::new_typer_test_monotonicity_subtract_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestMonotonicitySubtractTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_SUBTRACT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicitySubtractTestVtable {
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
pub struct TyperTestMonotonicityInstanceOfTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityInstanceOfTest, base: TyperTest);

impl TyperTestMonotonicityInstanceOfTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.javascript.instance_of(Ptr::to(&mut FeedbackSource::new())),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_INSTANCE_OF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_instance_of_test_test_info() {
    *TYPER_TEST_MONOTONICITY_INSTANCE_OF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_InstanceOf".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 492)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 492), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 492), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityInstanceOfTest>(TestFactoryImpl::<TyperTestMonotonicityInstanceOfTest>::new_typer_test_monotonicity_instance_of_test())).0).release().cast())
    };
}

impl TyperTestMonotonicityInstanceOfTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_INSTANCE_OF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityInstanceOfTestVtable {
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
pub struct TyperTestMonotonicityOrdinaryHasInstanceTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOrdinaryHasInstanceTest, base: TyperTest);

impl TyperTestMonotonicityOrdinaryHasInstanceTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(self.javascript.ordinary_has_instance(), Type::any(), Type::any());
    }
}

pub static TYPER_TEST_MONOTONICITY_ORDINARY_HAS_INSTANCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_ordinary_has_instance_test_test_info() {
    *TYPER_TEST_MONOTONICITY_ORDINARY_HAS_INSTANCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_OrdinaryHasInstance".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 496)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 496), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 496), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOrdinaryHasInstanceTest>(TestFactoryImpl::<TyperTestMonotonicityOrdinaryHasInstanceTest>::new_typer_test_monotonicity_ordinary_has_instance_test())).0).release().cast())
    };
}

impl TyperTestMonotonicityOrdinaryHasInstanceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_ORDINARY_HAS_INSTANCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOrdinaryHasInstanceTestVtable {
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
pub struct TyperTestMonotonicityObjectIsDetectableCallableTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityObjectIsDetectableCallableTest, base: TyperTest);

impl TyperTestMonotonicityObjectIsDetectableCallableTest {
    pub unsafe fn test_body(&self) {
        self.test_unary_monotonicity_operator(self.simplified.object_is_detectable_callable(), Type::any());
    }
}

pub static TYPER_TEST_MONOTONICITY_OBJECT_IS_DETECTABLE_CALLABLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_object_is_detectable_callable_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OBJECT_IS_DETECTABLE_CALLABLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_ObjectIsDetectableCallable".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 505)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 505), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 505), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityObjectIsDetectableCallableTest>(TestFactoryImpl::<TyperTestMonotonicityObjectIsDetectableCallableTest>::new_typer_test_monotonicity_object_is_detectable_callable_test())).0).release().cast())
    };
}

impl TyperTestMonotonicityObjectIsDetectableCallableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OBJECT_IS_DETECTABLE_CALLABLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityObjectIsDetectableCallableTestVtable {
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
pub struct TyperTestMonotonicityObjectIsNaNTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityObjectIsNaNTest, base: TyperTest);

impl TyperTestMonotonicityObjectIsNaNTest {
    pub unsafe fn test_body(&self) {
        self.test_unary_monotonicity_operator(self.simplified.object_is_nan(), Type::any());
    }
}

pub static TYPER_TEST_MONOTONICITY_OBJECT_IS_NAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_object_is_nan_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OBJECT_IS_NAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_ObjectIsNaN".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 506)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 506), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 506), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityObjectIsNaNTest>(TestFactoryImpl::<TyperTestMonotonicityObjectIsNaNTest>::new_typer_test_monotonicity_object_is_nan_test())).0).release().cast())
    };
}

impl TyperTestMonotonicityObjectIsNaNTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OBJECT_IS_NAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityObjectIsNaNTestVtable {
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
pub struct TyperTestMonotonicityObjectIsNonCallableTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityObjectIsNonCallableTest, base: TyperTest);

impl TyperTestMonotonicityObjectIsNonCallableTest {
    pub unsafe fn test_body(&self) {
        self.test_unary_monotonicity_operator(self.simplified.object_is_non_callable(), Type::any());
    }
}

pub static TYPER_TEST_MONOTONICITY_OBJECT_IS_NON_CALLABLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_object_is_non_callable_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OBJECT_IS_NON_CALLABLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_ObjectIsNonCallable".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 507)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 507), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 507), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityObjectIsNonCallableTest>(TestFactoryImpl::<TyperTestMonotonicityObjectIsNonCallableTest>::new_typer_test_monotonicity_object_is_non_callable_test())).0).release().cast())
    };
}

impl TyperTestMonotonicityObjectIsNonCallableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OBJECT_IS_NON_CALLABLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityObjectIsNonCallableTestVtable {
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
pub struct TyperTestMonotonicityObjectIsNumberTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityObjectIsNumberTest, base: TyperTest);

impl TyperTestMonotonicityObjectIsNumberTest {
    pub unsafe fn test_body(&self) {
        self.test_unary_monotonicity_operator(self.simplified.object_is_number(), Type::any());
    }
}

pub static TYPER_TEST_MONOTONICITY_OBJECT_IS_NUMBER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_object_is_number_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OBJECT_IS_NUMBER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_ObjectIsNumber".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 508)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 508), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 508), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityObjectIsNumberTest>(TestFactoryImpl::<TyperTestMonotonicityObjectIsNumberTest>::new_typer_test_monotonicity_object_is_number_test())).0).release().cast())
    };
}

impl TyperTestMonotonicityObjectIsNumberTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OBJECT_IS_NUMBER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityObjectIsNumberTestVtable {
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
pub struct TyperTestMonotonicityObjectIsReceiverTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityObjectIsReceiverTest, base: TyperTest);

impl TyperTestMonotonicityObjectIsReceiverTest {
    pub unsafe fn test_body(&self) {
        self.test_unary_monotonicity_operator(self.simplified.object_is_receiver(), Type::any());
    }
}

pub static TYPER_TEST_MONOTONICITY_OBJECT_IS_RECEIVER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_object_is_receiver_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OBJECT_IS_RECEIVER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_ObjectIsReceiver".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 509)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 509), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 509), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityObjectIsReceiverTest>(TestFactoryImpl::<TyperTestMonotonicityObjectIsReceiverTest>::new_typer_test_monotonicity_object_is_receiver_test())).0).release().cast())
    };
}

impl TyperTestMonotonicityObjectIsReceiverTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OBJECT_IS_RECEIVER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityObjectIsReceiverTestVtable {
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
pub struct TyperTestMonotonicityObjectIsSmiTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityObjectIsSmiTest, base: TyperTest);

impl TyperTestMonotonicityObjectIsSmiTest {
    pub unsafe fn test_body(&self) {
        self.test_unary_monotonicity_operator(self.simplified.object_is_smi(), Type::any());
    }
}

pub static TYPER_TEST_MONOTONICITY_OBJECT_IS_SMI_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_object_is_smi_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OBJECT_IS_SMI_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_ObjectIsSmi".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 510)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 510), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 510), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityObjectIsSmiTest>(TestFactoryImpl::<TyperTestMonotonicityObjectIsSmiTest>::new_typer_test_monotonicity_object_is_smi_test())).0).release().cast())
    };
}

impl TyperTestMonotonicityObjectIsSmiTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OBJECT_IS_SMI_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityObjectIsSmiTestVtable {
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
pub struct TyperTestMonotonicityObjectIsStringTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityObjectIsStringTest, base: TyperTest);

impl TyperTestMonotonicityObjectIsStringTest {
    pub unsafe fn test_body(&self) {
        self.test_unary_monotonicity_operator(self.simplified.object_is_string(), Type::any());
    }
}

pub static TYPER_TEST_MONOTONICITY_OBJECT_IS_STRING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_object_is_string_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OBJECT_IS_STRING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_ObjectIsString".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 511)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 511), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 511), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityObjectIsStringTest>(TestFactoryImpl::<TyperTestMonotonicityObjectIsStringTest>::new_typer_test_monotonicity_object_is_string_test())).0).release().cast())
    };
}

impl TyperTestMonotonicityObjectIsStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OBJECT_IS_STRING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityObjectIsStringTestVtable {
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
pub struct TyperTestMonotonicityObjectIsSymbolTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityObjectIsSymbolTest, base: TyperTest);

impl TyperTestMonotonicityObjectIsSymbolTest {
    pub unsafe fn test_body(&self) {
        self.test_unary_monotonicity_operator(self.simplified.object_is_symbol(), Type::any());
    }
}

pub static TYPER_TEST_MONOTONICITY_OBJECT_IS_SYMBOL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_object_is_symbol_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OBJECT_IS_SYMBOL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_ObjectIsSymbol".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 512)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 512), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 512), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityObjectIsSymbolTest>(TestFactoryImpl::<TyperTestMonotonicityObjectIsSymbolTest>::new_typer_test_monotonicity_object_is_symbol_test())).0).release().cast())
    };
}

impl TyperTestMonotonicityObjectIsSymbolTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OBJECT_IS_SYMBOL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityObjectIsSymbolTestVtable {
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
pub struct TyperTestMonotonicityObjectIsUndetectableTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityObjectIsUndetectableTest, base: TyperTest);

impl TyperTestMonotonicityObjectIsUndetectableTest {
    pub unsafe fn test_body(&self) {
        self.test_unary_monotonicity_operator(self.simplified.object_is_undetectable(), Type::any());
    }
}

pub static TYPER_TEST_MONOTONICITY_OBJECT_IS_UNDETECTABLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_object_is_undetectable_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OBJECT_IS_UNDETECTABLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_ObjectIsUndetectable".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 513)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 513), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 513), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityObjectIsUndetectableTest>(TestFactoryImpl::<TyperTestMonotonicityObjectIsUndetectableTest>::new_typer_test_monotonicity_object_is_undetectable_test())).0).release().cast())
    };
}

impl TyperTestMonotonicityObjectIsUndetectableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OBJECT_IS_UNDETECTABLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityObjectIsUndetectableTestVtable {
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
pub struct TyperTestMonotonicityTypeOfTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityTypeOfTest, base: TyperTest);

impl TyperTestMonotonicityTypeOfTest {
    pub unsafe fn test_body(&self) { self.test_unary_monotonicity_operator(self.simplified.type_of(), Type::any()); }
}

pub static TYPER_TEST_MONOTONICITY_TYPE_OF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_type_of_test_test_info() {
    *TYPER_TEST_MONOTONICITY_TYPE_OF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Monotonicity_TypeOf".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    514,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                514,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                514,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityTypeOfTest>(
                    TestFactoryImpl::<TyperTestMonotonicityTypeOfTest>::new_typer_test_monotonicity_type_of_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestMonotonicityTypeOfTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_TYPE_OF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityTypeOfTestVtable {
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
pub struct TyperTestMonotonicityToBooleanTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityToBooleanTest, base: TyperTest);

impl TyperTestMonotonicityToBooleanTest {
    pub unsafe fn test_body(&self) { self.test_unary_monotonicity_operator(self.simplified.to_boolean(), Type::any()); }
}

pub static TYPER_TEST_MONOTONICITY_TO_BOOLEAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_to_boolean_test_test_info() {
    *TYPER_TEST_MONOTONICITY_TO_BOOLEAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Monotonicity_ToBoolean".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    515,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                515,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                515,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityToBooleanTest>(
                    TestFactoryImpl::<TyperTestMonotonicityToBooleanTest>::new_typer_test_monotonicity_to_boolean_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TyperTestMonotonicityToBooleanTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_TO_BOOLEAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityToBooleanTestVtable {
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
pub struct TyperTestMonotonicityNumberAddTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityNumberAddTest, base: TyperTest);

impl TyperTestMonotonicityNumberAddTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(self.simplified.number_add(), Type::number(), Type::number());
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_ADD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_add_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_ADD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Monotonicity_NumberAdd".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    524,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                524,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityNumberAddTest>(
                    TestFactoryImpl::<TyperTestMonotonicityNumberAddTest>::new_typer_test_monotonicity_number_add_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberAtan2Test {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityNumberAtan2Test, base: TyperTest);

impl TyperTestMonotonicityNumberAtan2Test {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(self.simplified.number_atan2(), Type::number(), Type::number());
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_ATAN2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_atan2_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_ATAN2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_NumberAtan2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 524)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 524), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 524), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityNumberAtan2Test>(TestFactoryImpl::<TyperTestMonotonicityNumberAtan2Test>::new_typer_test_monotonicity_number_atan2_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberBitwiseAndTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityNumberBitwiseAndTest, base: TyperTest);

impl TyperTestMonotonicityNumberBitwiseAndTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(self.simplified.number_bitwise_and(), Type::number(), Type::number());
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_BITWISE_AND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_bitwise_and_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_BITWISE_AND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_NumberBitwiseAnd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 524)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 524), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 524), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityNumberBitwiseAndTest>(TestFactoryImpl::<TyperTestMonotonicityNumberBitwiseAndTest>::new_typer_test_monotonicity_number_bitwise_and_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberBitwiseOrTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityNumberBitwiseOrTest, base: TyperTest);

impl TyperTestMonotonicityNumberBitwiseOrTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(self.simplified.number_bitwise_or(), Type::number(), Type::number());
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_BITWISE_OR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_bitwise_or_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_BITWISE_OR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_NumberBitwiseOr".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 524)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 524), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 524), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityNumberBitwiseOrTest>(TestFactoryImpl::<TyperTestMonotonicityNumberBitwiseOrTest>::new_typer_test_monotonicity_number_bitwise_or_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberBitwiseXorTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityNumberBitwiseXorTest, base: TyperTest);

impl TyperTestMonotonicityNumberBitwiseXorTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(self.simplified.number_bitwise_xor(), Type::number(), Type::number());
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_BITWISE_XOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_bitwise_xor_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_BITWISE_XOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_NumberBitwiseXor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 524)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 524), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 524), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityNumberBitwiseXorTest>(TestFactoryImpl::<TyperTestMonotonicityNumberBitwiseXorTest>::new_typer_test_monotonicity_number_bitwise_xor_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberDivideTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityNumberDivideTest, base: TyperTest);

impl TyperTestMonotonicityNumberDivideTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(self.simplified.number_divide(), Type::number(), Type::number());
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_DIVIDE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_divide_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_DIVIDE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_NumberDivide".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 524)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 524), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 524), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityNumberDivideTest>(TestFactoryImpl::<TyperTestMonotonicityNumberDivideTest>::new_typer_test_monotonicity_number_divide_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberImulTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityNumberImulTest, base: TyperTest);

impl TyperTestMonotonicityNumberImulTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(self.simplified.number_imul(), Type::number(), Type::number());
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_IMUL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_imul_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_IMUL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_NumberImul".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 524)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 524), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 524), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityNumberImulTest>(TestFactoryImpl::<TyperTestMonotonicityNumberImulTest>::new_typer_test_monotonicity_number_imul_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberMaxTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityNumberMaxTest, base: TyperTest);

impl TyperTestMonotonicityNumberMaxTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(self.simplified.number_max(), Type::number(), Type::number());
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_MAX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_max_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_MAX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Monotonicity_NumberMax".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    524,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                524,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityNumberMaxTest>(
                    TestFactoryImpl::<TyperTestMonotonicityNumberMaxTest>::new_typer_test_monotonicity_number_max_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberMinTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityNumberMinTest, base: TyperTest);

impl TyperTestMonotonicityNumberMinTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(self.simplified.number_min(), Type::number(), Type::number());
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_MIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_min_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_MIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Monotonicity_NumberMin".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    524,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                524,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityNumberMinTest>(
                    TestFactoryImpl::<TyperTestMonotonicityNumberMinTest>::new_typer_test_monotonicity_number_min_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberModulusTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityNumberModulusTest, base: TyperTest);

impl TyperTestMonotonicityNumberModulusTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(self.simplified.number_modulus(), Type::number(), Type::number());
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_MODULUS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_modulus_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_MODULUS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_NumberModulus".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 524)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 524), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 524), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityNumberModulusTest>(TestFactoryImpl::<TyperTestMonotonicityNumberModulusTest>::new_typer_test_monotonicity_number_modulus_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberMultiplyTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityNumberMultiplyTest, base: TyperTest);

impl TyperTestMonotonicityNumberMultiplyTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(self.simplified.number_multiply(), Type::number(), Type::number());
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_MULTIPLY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_multiply_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_MULTIPLY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_NumberMultiply".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 524)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 524), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 524), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityNumberMultiplyTest>(TestFactoryImpl::<TyperTestMonotonicityNumberMultiplyTest>::new_typer_test_monotonicity_number_multiply_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberPowTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityNumberPowTest, base: TyperTest);

impl TyperTestMonotonicityNumberPowTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(self.simplified.number_pow(), Type::number(), Type::number());
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_POW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_pow_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_POW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Monotonicity_NumberPow".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/typer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    524,
                ))
                .0,
            ),
            get_type_id_typer_test(),
            SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typer-unittest.cc".p(),
                524,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityNumberPowTest>(
                    TestFactoryImpl::<TyperTestMonotonicityNumberPowTest>::new_typer_test_monotonicity_number_pow_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberShiftLeftTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityNumberShiftLeftTest, base: TyperTest);

impl TyperTestMonotonicityNumberShiftLeftTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(self.simplified.number_shift_left(), Type::number(), Type::number());
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_SHIFT_LEFT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_shift_left_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_SHIFT_LEFT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_NumberShiftLeft".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 524)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 524), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 524), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityNumberShiftLeftTest>(TestFactoryImpl::<TyperTestMonotonicityNumberShiftLeftTest>::new_typer_test_monotonicity_number_shift_left_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberShiftRightLogicalTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityNumberShiftRightLogicalTest, base: TyperTest);

impl TyperTestMonotonicityNumberShiftRightLogicalTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.simplified.number_shift_right_logical(),
            Type::number(),
            Type::number(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_SHIFT_RIGHT_LOGICAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_shift_right_logical_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_SHIFT_RIGHT_LOGICAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_NumberShiftRightLogical".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 524)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 524), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 524), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityNumberShiftRightLogicalTest>(TestFactoryImpl::<TyperTestMonotonicityNumberShiftRightLogicalTest>::new_typer_test_monotonicity_number_shift_right_logical_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberShiftRightTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityNumberShiftRightTest, base: TyperTest);

impl TyperTestMonotonicityNumberShiftRightTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(self.simplified.number_shift_right(), Type::number(), Type::number());
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_SHIFT_RIGHT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_shift_right_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_SHIFT_RIGHT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_NumberShiftRight".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 524)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 524), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 524), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityNumberShiftRightTest>(TestFactoryImpl::<TyperTestMonotonicityNumberShiftRightTest>::new_typer_test_monotonicity_number_shift_right_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityNumberSubtractTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityNumberSubtractTest, base: TyperTest);

impl TyperTestMonotonicityNumberSubtractTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(self.simplified.number_subtract(), Type::number(), Type::number());
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_SUBTRACT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_subtract_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_SUBTRACT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_NumberSubtract".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 524)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 524), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 524), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityNumberSubtractTest>(TestFactoryImpl::<TyperTestMonotonicityNumberSubtractTest>::new_typer_test_monotonicity_number_subtract_test())).0).release().cast())
    };
}

impl TyperTestMonotonicityNumberAddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_NUMBER_ADD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityNumberAtan2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_NUMBER_ATAN2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityNumberBitwiseAndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_NUMBER_BITWISE_AND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityNumberBitwiseOrTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_NUMBER_BITWISE_OR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityNumberBitwiseXorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_NUMBER_BITWISE_XOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityNumberDivideTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_NUMBER_DIVIDE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityNumberImulTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_NUMBER_IMUL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityNumberMaxTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_NUMBER_MAX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityNumberMinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_NUMBER_MIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityNumberModulusTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_NUMBER_MODULUS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityNumberMultiplyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_NUMBER_MULTIPLY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityNumberPowTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_NUMBER_POW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityNumberShiftLeftTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_NUMBER_SHIFT_LEFT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityNumberShiftRightLogicalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_NUMBER_SHIFT_RIGHT_LOGICAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityNumberShiftRightTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_NUMBER_SHIFT_RIGHT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityNumberSubtractTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_NUMBER_SUBTRACT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityNumberAddTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityNumberAtan2TestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityNumberBitwiseAndTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityNumberBitwiseOrTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityNumberBitwiseXorTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityNumberDivideTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityNumberImulTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityNumberMaxTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityNumberMinTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityNumberModulusTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityNumberMultiplyTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityNumberPowTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityNumberShiftLeftTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityNumberShiftRightLogicalTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityNumberShiftRightTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityNumberSubtractTestVtable {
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
pub struct TyperTestMonotonicityNumberLessThanTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityNumberLessThanTest, base: TyperTest);

impl TyperTestMonotonicityNumberLessThanTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(self.simplified.number_less_than(), Type::any(), Type::any());
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_LESS_THAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_less_than_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_LESS_THAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_NumberLessThan".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 532)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 532), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 532), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityNumberLessThanTest>(TestFactoryImpl::<TyperTestMonotonicityNumberLessThanTest>::new_typer_test_monotonicity_number_less_than_test())).0).release().cast())
    };
}

impl TyperTestMonotonicityNumberLessThanTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_NUMBER_LESS_THAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityNumberLessThanTestVtable {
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
pub struct TyperTestMonotonicityNumberLessThanOrEqualTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityNumberLessThanOrEqualTest, base: TyperTest);

impl TyperTestMonotonicityNumberLessThanOrEqualTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(self.simplified.number_less_than_or_equal(), Type::any(), Type::any());
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_LESS_THAN_OR_EQUAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_less_than_or_equal_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_LESS_THAN_OR_EQUAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_NumberLessThanOrEqual".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 533)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 533), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 533), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityNumberLessThanOrEqualTest>(TestFactoryImpl::<TyperTestMonotonicityNumberLessThanOrEqualTest>::new_typer_test_monotonicity_number_less_than_or_equal_test())).0).release().cast())
    };
}

impl TyperTestMonotonicityNumberLessThanOrEqualTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_NUMBER_LESS_THAN_OR_EQUAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityNumberLessThanOrEqualTestVtable {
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
pub struct TyperTestMonotonicityNumberEqualTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityNumberEqualTest, base: TyperTest);

impl TyperTestMonotonicityNumberEqualTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(self.simplified.number_equal(), Type::any(), Type::any());
    }
}

pub static TYPER_TEST_MONOTONICITY_NUMBER_EQUAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_number_equal_test_test_info() {
    *TYPER_TEST_MONOTONICITY_NUMBER_EQUAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_NumberEqual".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 534)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 534), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 534), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityNumberEqualTest>(TestFactoryImpl::<TyperTestMonotonicityNumberEqualTest>::new_typer_test_monotonicity_number_equal_test())).0).release().cast())
    };
}

impl TyperTestMonotonicityNumberEqualTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_NUMBER_EQUAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityNumberEqualTestVtable {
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
pub struct TyperTestMonotonicityReferenceEqualTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityReferenceEqualTest, base: TyperTest);

impl TyperTestMonotonicityReferenceEqualTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(self.simplified.reference_equal(), Type::any(), Type::any());
    }
}

pub static TYPER_TEST_MONOTONICITY_REFERENCE_EQUAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_reference_equal_test_test_info() {
    *TYPER_TEST_MONOTONICITY_REFERENCE_EQUAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_ReferenceEqual".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 535)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 535), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 535), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityReferenceEqualTest>(TestFactoryImpl::<TyperTestMonotonicityReferenceEqualTest>::new_typer_test_monotonicity_reference_equal_test())).0).release().cast())
    };
}

impl TyperTestMonotonicityReferenceEqualTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_REFERENCE_EQUAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityReferenceEqualTestVtable {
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
pub struct TyperTestMonotonicityStringEqualTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityStringEqualTest, base: TyperTest);

impl TyperTestMonotonicityStringEqualTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(self.simplified.string_equal(), Type::any(), Type::any());
    }
}

pub static TYPER_TEST_MONOTONICITY_STRING_EQUAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_string_equal_test_test_info() {
    *TYPER_TEST_MONOTONICITY_STRING_EQUAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_StringEqual".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 536)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 536), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 536), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityStringEqualTest>(TestFactoryImpl::<TyperTestMonotonicityStringEqualTest>::new_typer_test_monotonicity_string_equal_test())).0).release().cast())
    };
}

impl TyperTestMonotonicityStringEqualTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_STRING_EQUAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityStringEqualTestVtable {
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
pub struct TyperTestMonotonicityStringLessThanTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityStringLessThanTest, base: TyperTest);

impl TyperTestMonotonicityStringLessThanTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(self.simplified.string_less_than(), Type::any(), Type::any());
    }
}

pub static TYPER_TEST_MONOTONICITY_STRING_LESS_THAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_string_less_than_test_test_info() {
    *TYPER_TEST_MONOTONICITY_STRING_LESS_THAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_StringLessThan".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 537)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 537), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 537), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityStringLessThanTest>(TestFactoryImpl::<TyperTestMonotonicityStringLessThanTest>::new_typer_test_monotonicity_string_less_than_test())).0).release().cast())
    };
}

impl TyperTestMonotonicityStringLessThanTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_STRING_LESS_THAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityStringLessThanTestVtable {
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
pub struct TyperTestMonotonicityStringLessThanOrEqualTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityStringLessThanOrEqualTest, base: TyperTest);

impl TyperTestMonotonicityStringLessThanOrEqualTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(self.simplified.string_less_than_or_equal(), Type::any(), Type::any());
    }
}

pub static TYPER_TEST_MONOTONICITY_STRING_LESS_THAN_OR_EQUAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_string_less_than_or_equal_test_test_info() {
    *TYPER_TEST_MONOTONICITY_STRING_LESS_THAN_OR_EQUAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_StringLessThanOrEqual".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 538)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 538), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 538), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityStringLessThanOrEqualTest>(TestFactoryImpl::<TyperTestMonotonicityStringLessThanOrEqualTest>::new_typer_test_monotonicity_string_less_than_or_equal_test())).0).release().cast())
    };
}

impl TyperTestMonotonicityStringLessThanOrEqualTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_STRING_LESS_THAN_OR_EQUAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityStringLessThanOrEqualTestVtable {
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
pub struct TyperTestMonotonicitySpeculativeNumberEqualTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicitySpeculativeNumberEqualTest, base: TyperTest);

impl TyperTestMonotonicitySpeculativeNumberEqualTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.simplified.speculative_number_equal(NumberOperationHint::Number),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_EQUAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_number_equal_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_EQUAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_SpeculativeNumberEqual".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 546)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 546), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 546), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicitySpeculativeNumberEqualTest>(TestFactoryImpl::<TyperTestMonotonicitySpeculativeNumberEqualTest>::new_typer_test_monotonicity_speculative_number_equal_test())).0).release().cast())
    };
}

impl TyperTestMonotonicitySpeculativeNumberEqualTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_EQUAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicitySpeculativeNumberEqualTestVtable {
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
pub struct TyperTestMonotonicitySpeculativeNumberLessThanTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicitySpeculativeNumberLessThanTest, base: TyperTest);

impl TyperTestMonotonicitySpeculativeNumberLessThanTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.simplified.speculative_number_less_than(NumberOperationHint::Number),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_LESS_THAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_number_less_than_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_LESS_THAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_SpeculativeNumberLessThan".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 547)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 547), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 547), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicitySpeculativeNumberLessThanTest>(TestFactoryImpl::<TyperTestMonotonicitySpeculativeNumberLessThanTest>::new_typer_test_monotonicity_speculative_number_less_than_test())).0).release().cast())
    };
}

impl TyperTestMonotonicitySpeculativeNumberLessThanTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_LESS_THAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicitySpeculativeNumberLessThanTestVtable {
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
pub struct TyperTestMonotonicitySpeculativeNumberLessThanOrEqualTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicitySpeculativeNumberLessThanOrEqualTest, base: TyperTest);

impl TyperTestMonotonicitySpeculativeNumberLessThanOrEqualTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.simplified.speculative_number_less_than_or_equal(NumberOperationHint::Number),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_LESS_THAN_OR_EQUAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_number_less_than_or_equal_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_LESS_THAN_OR_EQUAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_SpeculativeNumberLessThanOrEqual".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 548)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 548), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 548), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicitySpeculativeNumberLessThanOrEqualTest>(TestFactoryImpl::<TyperTestMonotonicitySpeculativeNumberLessThanOrEqualTest>::new_typer_test_monotonicity_speculative_number_less_than_or_equal_test())).0).release().cast())
    };
}

impl TyperTestMonotonicitySpeculativeNumberLessThanOrEqualTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_LESS_THAN_OR_EQUAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicitySpeculativeNumberLessThanOrEqualTestVtable {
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
pub struct TyperTestMonotonicitySpeculativeAdditiveSafeIntegerAddTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicitySpeculativeAdditiveSafeIntegerAddTest, base: TyperTest);

impl TyperTestMonotonicitySpeculativeAdditiveSafeIntegerAddTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.simplified.speculative_additive_safe_integer_add(NumberOperationHint::Number),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_ADDITIVE_SAFE_INTEGER_ADD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_additive_safe_integer_add_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_ADDITIVE_SAFE_INTEGER_ADD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_SpeculativeAdditiveSafeIntegerAdd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 556)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicitySpeculativeAdditiveSafeIntegerAddTest>(TestFactoryImpl::<TyperTestMonotonicitySpeculativeAdditiveSafeIntegerAddTest>::new_typer_test_monotonicity_speculative_additive_safe_integer_add_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeAdditiveSafeIntegerSubtractTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicitySpeculativeAdditiveSafeIntegerSubtractTest, base: TyperTest);

impl TyperTestMonotonicitySpeculativeAdditiveSafeIntegerSubtractTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.simplified.speculative_additive_safe_integer_subtract(NumberOperationHint::Number),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_ADDITIVE_SAFE_INTEGER_SUBTRACT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_additive_safe_integer_subtract_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_ADDITIVE_SAFE_INTEGER_SUBTRACT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_SpeculativeAdditiveSafeIntegerSubtract".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 556)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicitySpeculativeAdditiveSafeIntegerSubtractTest>(TestFactoryImpl::<TyperTestMonotonicitySpeculativeAdditiveSafeIntegerSubtractTest>::new_typer_test_monotonicity_speculative_additive_safe_integer_subtract_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberAddTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicitySpeculativeNumberAddTest, base: TyperTest);

impl TyperTestMonotonicitySpeculativeNumberAddTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.simplified.speculative_number_add(NumberOperationHint::Number),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_ADD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_number_add_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_ADD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_SpeculativeNumberAdd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 556)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicitySpeculativeNumberAddTest>(TestFactoryImpl::<TyperTestMonotonicitySpeculativeNumberAddTest>::new_typer_test_monotonicity_speculative_number_add_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberBitwiseAndTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicitySpeculativeNumberBitwiseAndTest, base: TyperTest);

impl TyperTestMonotonicitySpeculativeNumberBitwiseAndTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.simplified.speculative_number_bitwise_and(NumberOperationHint::Number),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_BITWISE_AND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_number_bitwise_and_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_BITWISE_AND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_SpeculativeNumberBitwiseAnd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 556)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicitySpeculativeNumberBitwiseAndTest>(TestFactoryImpl::<TyperTestMonotonicitySpeculativeNumberBitwiseAndTest>::new_typer_test_monotonicity_speculative_number_bitwise_and_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberBitwiseOrTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicitySpeculativeNumberBitwiseOrTest, base: TyperTest);

impl TyperTestMonotonicitySpeculativeNumberBitwiseOrTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.simplified.speculative_number_bitwise_or(NumberOperationHint::Number),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_BITWISE_OR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_number_bitwise_or_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_BITWISE_OR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_SpeculativeNumberBitwiseOr".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 556)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicitySpeculativeNumberBitwiseOrTest>(TestFactoryImpl::<TyperTestMonotonicitySpeculativeNumberBitwiseOrTest>::new_typer_test_monotonicity_speculative_number_bitwise_or_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberBitwiseXorTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicitySpeculativeNumberBitwiseXorTest, base: TyperTest);

impl TyperTestMonotonicitySpeculativeNumberBitwiseXorTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.simplified.speculative_number_bitwise_xor(NumberOperationHint::Number),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_BITWISE_XOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_number_bitwise_xor_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_BITWISE_XOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_SpeculativeNumberBitwiseXor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 556)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicitySpeculativeNumberBitwiseXorTest>(TestFactoryImpl::<TyperTestMonotonicitySpeculativeNumberBitwiseXorTest>::new_typer_test_monotonicity_speculative_number_bitwise_xor_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberDivideTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicitySpeculativeNumberDivideTest, base: TyperTest);

impl TyperTestMonotonicitySpeculativeNumberDivideTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.simplified.speculative_number_divide(NumberOperationHint::Number),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_DIVIDE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_number_divide_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_DIVIDE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_SpeculativeNumberDivide".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 556)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicitySpeculativeNumberDivideTest>(TestFactoryImpl::<TyperTestMonotonicitySpeculativeNumberDivideTest>::new_typer_test_monotonicity_speculative_number_divide_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberModulusTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicitySpeculativeNumberModulusTest, base: TyperTest);

impl TyperTestMonotonicitySpeculativeNumberModulusTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.simplified.speculative_number_modulus(NumberOperationHint::Number),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_MODULUS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_number_modulus_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_MODULUS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_SpeculativeNumberModulus".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 556)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicitySpeculativeNumberModulusTest>(TestFactoryImpl::<TyperTestMonotonicitySpeculativeNumberModulusTest>::new_typer_test_monotonicity_speculative_number_modulus_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberMultiplyTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicitySpeculativeNumberMultiplyTest, base: TyperTest);

impl TyperTestMonotonicitySpeculativeNumberMultiplyTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.simplified.speculative_number_multiply(NumberOperationHint::Number),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_MULTIPLY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_number_multiply_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_MULTIPLY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_SpeculativeNumberMultiply".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 556)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicitySpeculativeNumberMultiplyTest>(TestFactoryImpl::<TyperTestMonotonicitySpeculativeNumberMultiplyTest>::new_typer_test_monotonicity_speculative_number_multiply_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberPowTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicitySpeculativeNumberPowTest, base: TyperTest);

impl TyperTestMonotonicitySpeculativeNumberPowTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.simplified.speculative_number_pow(NumberOperationHint::Number),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_POW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_number_pow_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_POW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_SpeculativeNumberPow".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 556)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicitySpeculativeNumberPowTest>(TestFactoryImpl::<TyperTestMonotonicitySpeculativeNumberPowTest>::new_typer_test_monotonicity_speculative_number_pow_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberShiftLeftTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicitySpeculativeNumberShiftLeftTest, base: TyperTest);

impl TyperTestMonotonicitySpeculativeNumberShiftLeftTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.simplified.speculative_number_shift_left(NumberOperationHint::Number),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_SHIFT_LEFT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_number_shift_left_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_SHIFT_LEFT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_SpeculativeNumberShiftLeft".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 556)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicitySpeculativeNumberShiftLeftTest>(TestFactoryImpl::<TyperTestMonotonicitySpeculativeNumberShiftLeftTest>::new_typer_test_monotonicity_speculative_number_shift_left_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberShiftRightLogicalTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicitySpeculativeNumberShiftRightLogicalTest, base: TyperTest);

impl TyperTestMonotonicitySpeculativeNumberShiftRightLogicalTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.simplified.speculative_number_shift_right_logical(NumberOperationHint::Number),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_SHIFT_RIGHT_LOGICAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_number_shift_right_logical_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_SHIFT_RIGHT_LOGICAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_SpeculativeNumberShiftRightLogical".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 556)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicitySpeculativeNumberShiftRightLogicalTest>(TestFactoryImpl::<TyperTestMonotonicitySpeculativeNumberShiftRightLogicalTest>::new_typer_test_monotonicity_speculative_number_shift_right_logical_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberShiftRightTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicitySpeculativeNumberShiftRightTest, base: TyperTest);

impl TyperTestMonotonicitySpeculativeNumberShiftRightTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.simplified.speculative_number_shift_right(NumberOperationHint::Number),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_SHIFT_RIGHT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_number_shift_right_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_SHIFT_RIGHT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_SpeculativeNumberShiftRight".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 556)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicitySpeculativeNumberShiftRightTest>(TestFactoryImpl::<TyperTestMonotonicitySpeculativeNumberShiftRightTest>::new_typer_test_monotonicity_speculative_number_shift_right_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeNumberSubtractTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicitySpeculativeNumberSubtractTest, base: TyperTest);

impl TyperTestMonotonicitySpeculativeNumberSubtractTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.simplified.speculative_number_subtract(NumberOperationHint::Number),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_SUBTRACT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_number_subtract_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_SUBTRACT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_SpeculativeNumberSubtract".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 556)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicitySpeculativeNumberSubtractTest>(TestFactoryImpl::<TyperTestMonotonicitySpeculativeNumberSubtractTest>::new_typer_test_monotonicity_speculative_number_subtract_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeSmallIntegerAddTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicitySpeculativeSmallIntegerAddTest, base: TyperTest);

impl TyperTestMonotonicitySpeculativeSmallIntegerAddTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.simplified.speculative_small_integer_add(NumberOperationHint::Number),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_SMALL_INTEGER_ADD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_small_integer_add_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_SMALL_INTEGER_ADD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_SpeculativeSmallIntegerAdd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 556)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicitySpeculativeSmallIntegerAddTest>(TestFactoryImpl::<TyperTestMonotonicitySpeculativeSmallIntegerAddTest>::new_typer_test_monotonicity_speculative_small_integer_add_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicitySpeculativeSmallIntegerSubtractTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicitySpeculativeSmallIntegerSubtractTest, base: TyperTest);

impl TyperTestMonotonicitySpeculativeSmallIntegerSubtractTest {
    pub unsafe fn test_body(&self) {
        self.test_binary_monotonicity_operator(
            self.simplified.speculative_small_integer_subtract(NumberOperationHint::Number),
            Type::any(),
            Type::any(),
        );
    }
}

pub static TYPER_TEST_MONOTONICITY_SPECULATIVE_SMALL_INTEGER_SUBTRACT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_speculative_small_integer_subtract_test_test_info() {
    *TYPER_TEST_MONOTONICITY_SPECULATIVE_SMALL_INTEGER_SUBTRACT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_SpeculativeSmallIntegerSubtract".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 556)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 556), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicitySpeculativeSmallIntegerSubtractTest>(TestFactoryImpl::<TyperTestMonotonicitySpeculativeSmallIntegerSubtractTest>::new_typer_test_monotonicity_speculative_small_integer_subtract_test())).0).release().cast())
    };
}

impl TyperTestMonotonicitySpeculativeAdditiveSafeIntegerAddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_SPECULATIVE_ADDITIVE_SAFE_INTEGER_ADD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicitySpeculativeAdditiveSafeIntegerSubtractTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_SPECULATIVE_ADDITIVE_SAFE_INTEGER_SUBTRACT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicitySpeculativeNumberAddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_ADD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicitySpeculativeNumberBitwiseAndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_BITWISE_AND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicitySpeculativeNumberBitwiseOrTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_BITWISE_OR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicitySpeculativeNumberBitwiseXorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_BITWISE_XOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicitySpeculativeNumberDivideTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_DIVIDE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicitySpeculativeNumberModulusTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_MODULUS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicitySpeculativeNumberMultiplyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_MULTIPLY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicitySpeculativeNumberPowTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_POW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicitySpeculativeNumberShiftLeftTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_SHIFT_LEFT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicitySpeculativeNumberShiftRightLogicalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_SHIFT_RIGHT_LOGICAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicitySpeculativeNumberShiftRightTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_SHIFT_RIGHT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicitySpeculativeNumberSubtractTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_SPECULATIVE_NUMBER_SUBTRACT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicitySpeculativeSmallIntegerAddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_SPECULATIVE_SMALL_INTEGER_ADD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicitySpeculativeSmallIntegerSubtractTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_SPECULATIVE_SMALL_INTEGER_SUBTRACT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicitySpeculativeAdditiveSafeIntegerAddTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicitySpeculativeAdditiveSafeIntegerSubtractTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicitySpeculativeNumberAddTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicitySpeculativeNumberBitwiseAndTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicitySpeculativeNumberBitwiseOrTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicitySpeculativeNumberBitwiseXorTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicitySpeculativeNumberDivideTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicitySpeculativeNumberModulusTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicitySpeculativeNumberMultiplyTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicitySpeculativeNumberPowTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicitySpeculativeNumberShiftLeftTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicitySpeculativeNumberShiftRightLogicalTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicitySpeculativeNumberShiftRightTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicitySpeculativeNumberSubtractTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicitySpeculativeSmallIntegerAddTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicitySpeculativeSmallIntegerSubtractTestVtable {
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
pub struct TyperTestMonotonicityOperationIntegral32OrMinusZeroToBigIntTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationIntegral32OrMinusZeroToBigIntTest, base: TyperTest);

impl TyperTestMonotonicityOperationIntegral32OrMinusZeroToBigIntTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.integral32_or_minus_zero_to_bigint(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_INTEGRAL32_OR_MINUS_ZERO_TO_BIGINT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_integral32_or_minus_zero_to_bigint_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_INTEGRAL32_OR_MINUS_ZERO_TO_BIGINT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_Integral32OrMinusZeroToBigInt".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationIntegral32OrMinusZeroToBigIntTest>(TestFactoryImpl::<TyperTestMonotonicityOperationIntegral32OrMinusZeroToBigIntTest>::new_typer_test_monotonicity_operation_integral32_or_minus_zero_to_bigint_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberAbsTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberAbsTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberAbsTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_abs(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ABS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_abs_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ABS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberAbs".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberAbsTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberAbsTest>::new_typer_test_monotonicity_operation_number_abs_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberAcosTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberAcosTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberAcosTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_acos(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ACOS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_acos_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ACOS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberAcos".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberAcosTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberAcosTest>::new_typer_test_monotonicity_operation_number_acos_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberAcoshTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberAcoshTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberAcoshTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_acosh(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ACOSH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_acosh_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ACOSH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberAcosh".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberAcoshTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberAcoshTest>::new_typer_test_monotonicity_operation_number_acosh_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberAsinTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberAsinTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberAsinTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_asin(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ASIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_asin_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ASIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberAsin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberAsinTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberAsinTest>::new_typer_test_monotonicity_operation_number_asin_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberAsinhTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberAsinhTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberAsinhTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_asinh(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ASINH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_asinh_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ASINH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberAsinh".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberAsinhTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberAsinhTest>::new_typer_test_monotonicity_operation_number_asinh_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberAtanTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberAtanTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberAtanTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_atan(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ATAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_atan_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ATAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberAtan".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberAtanTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberAtanTest>::new_typer_test_monotonicity_operation_number_atan_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberAtanhTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberAtanhTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberAtanhTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_atanh(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ATANH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_atanh_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ATANH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberAtanh".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberAtanhTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberAtanhTest>::new_typer_test_monotonicity_operation_number_atanh_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberCbrtTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberCbrtTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberCbrtTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_cbrt(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_CBRT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_cbrt_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_CBRT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberCbrt".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberCbrtTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberCbrtTest>::new_typer_test_monotonicity_operation_number_cbrt_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberCeilTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberCeilTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberCeilTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_ceil(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_CEIL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_ceil_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_CEIL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberCeil".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberCeilTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberCeilTest>::new_typer_test_monotonicity_operation_number_ceil_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberClz32Test {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberClz32Test, base: TyperTest);

impl TyperTestMonotonicityOperationNumberClz32Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_clz32(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_CLZ32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_clz32_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_CLZ32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberClz32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberClz32Test>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberClz32Test>::new_typer_test_monotonicity_operation_number_clz32_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberCosTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberCosTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberCosTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_cos(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_COS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_cos_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_COS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberCos".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberCosTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberCosTest>::new_typer_test_monotonicity_operation_number_cos_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberCoshTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberCoshTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberCoshTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_cosh(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_COSH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_cosh_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_COSH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberCosh".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberCoshTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberCoshTest>::new_typer_test_monotonicity_operation_number_cosh_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberExpTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberExpTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberExpTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_exp(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_EXP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_exp_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_EXP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberExp".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberExpTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberExpTest>::new_typer_test_monotonicity_operation_number_exp_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberExpm1Test {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberExpm1Test, base: TyperTest);

impl TyperTestMonotonicityOperationNumberExpm1Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_expm1(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_EXPM1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_expm1_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_EXPM1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberExpm1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberExpm1Test>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberExpm1Test>::new_typer_test_monotonicity_operation_number_expm1_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberFloorTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberFloorTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberFloorTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_floor(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_FLOOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_floor_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_FLOOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberFloor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberFloorTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberFloorTest>::new_typer_test_monotonicity_operation_number_floor_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberFroundTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberFroundTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberFroundTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_fround(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_FROUND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_fround_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_FROUND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberFround".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberFroundTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberFroundTest>::new_typer_test_monotonicity_operation_number_fround_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberLog10Test {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberLog10Test, base: TyperTest);

impl TyperTestMonotonicityOperationNumberLog10Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_log10(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_LOG10_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_log10_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_LOG10_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberLog10".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberLog10Test>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberLog10Test>::new_typer_test_monotonicity_operation_number_log10_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberLog1pTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberLog1pTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberLog1pTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_log1p(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_LOG1P_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_log1p_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_LOG1P_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberLog1p".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberLog1pTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberLog1pTest>::new_typer_test_monotonicity_operation_number_log1p_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberLog2Test {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberLog2Test, base: TyperTest);

impl TyperTestMonotonicityOperationNumberLog2Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_log2(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_LOG2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_log2_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_LOG2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberLog2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberLog2Test>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberLog2Test>::new_typer_test_monotonicity_operation_number_log2_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberLogTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberLogTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberLogTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_log(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_LOG_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_log_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_LOG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberLog".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberLogTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberLogTest>::new_typer_test_monotonicity_operation_number_log_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberRoundTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberRoundTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberRoundTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_round(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ROUND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_round_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ROUND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberRound".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberRoundTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberRoundTest>::new_typer_test_monotonicity_operation_number_round_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSignTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberSignTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberSignTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_sign(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SIGN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_sign_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SIGN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberSign".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberSignTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberSignTest>::new_typer_test_monotonicity_operation_number_sign_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSilenceNaNTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberSilenceNaNTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberSilenceNaNTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_silence_nan(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SILENCE_NAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_silence_nan_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SILENCE_NAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberSilenceNaN".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberSilenceNaNTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberSilenceNaNTest>::new_typer_test_monotonicity_operation_number_silence_nan_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSinTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberSinTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberSinTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_sin(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_sin_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberSin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberSinTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberSinTest>::new_typer_test_monotonicity_operation_number_sin_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSinhTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberSinhTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberSinhTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_sinh(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SINH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_sinh_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SINH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberSinh".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberSinhTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberSinhTest>::new_typer_test_monotonicity_operation_number_sinh_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSqrtTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberSqrtTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberSqrtTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_sqrt(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SQRT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_sqrt_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SQRT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberSqrt".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberSqrtTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberSqrtTest>::new_typer_test_monotonicity_operation_number_sqrt_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberTanTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberTanTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberTanTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_tan(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_tan_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberTan".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberTanTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberTanTest>::new_typer_test_monotonicity_operation_number_tan_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberTanhTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberTanhTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberTanhTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_tanh(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TANH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_tanh_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TANH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberTanh".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberTanhTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberTanhTest>::new_typer_test_monotonicity_operation_number_tanh_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberToBooleanTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberToBooleanTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberToBooleanTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_to_boolean(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_BOOLEAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_to_boolean_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_BOOLEAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberToBoolean".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberToBooleanTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberToBooleanTest>::new_typer_test_monotonicity_operation_number_to_boolean_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberToInt32Test {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberToInt32Test, base: TyperTest);

impl TyperTestMonotonicityOperationNumberToInt32Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_to_int32(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_INT32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_to_int32_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_INT32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberToInt32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberToInt32Test>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberToInt32Test>::new_typer_test_monotonicity_operation_number_to_int32_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberToStringTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberToStringTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberToStringTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_to_string(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_STRING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_to_string_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_STRING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberToString".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberToStringTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberToStringTest>::new_typer_test_monotonicity_operation_number_to_string_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberToUint32Test {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberToUint32Test, base: TyperTest);

impl TyperTestMonotonicityOperationNumberToUint32Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_to_uint32(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_UINT32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_to_uint32_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_UINT32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberToUint32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberToUint32Test>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberToUint32Test>::new_typer_test_monotonicity_operation_number_to_uint32_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberToUint8ClampedTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberToUint8ClampedTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberToUint8ClampedTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_to_uint8_clamped(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_UINT8_CLAMPED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_to_uint8_clamped_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_UINT8_CLAMPED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberToUint8Clamped".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberToUint8ClampedTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberToUint8ClampedTest>::new_typer_test_monotonicity_operation_number_to_uint8_clamped_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberTruncTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberTruncTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberTruncTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_2<*mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type| -> Type {
                let type1 = *type1;
                self.operation_typer.number_trunc(type1)
            })
        );
        for _ in 0..self.repetitions {
            self.test_unary_monotonicity(Ptr::to(&mut rt::scoped(function_2::new_copy(typer.p())).0), Type::number());
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TRUNC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_trunc_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TRUNC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberTrunc".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberTruncTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberTruncTest>::new_typer_test_monotonicity_operation_number_trunc_test())).0).release().cast())
    };
}

impl TyperTestMonotonicityOperationIntegral32OrMinusZeroToBigIntTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_INTEGRAL32_OR_MINUS_ZERO_TO_BIGINT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberAbsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ABS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberAcosTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ACOS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberAcoshTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ACOSH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberAsinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ASIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberAsinhTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ASINH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberAtanTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ATAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberAtanhTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ATANH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberCbrtTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_CBRT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberCeilTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_CEIL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberClz32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_CLZ32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberCosTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_COS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberCoshTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_COSH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberExpTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_EXP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberExpm1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_EXPM1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberFloorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_FLOOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberFroundTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_FROUND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberLog10Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_LOG10_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberLog1pTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_LOG1P_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberLog2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_LOG2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberLogTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_LOG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberRoundTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ROUND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberSignTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SIGN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberSilenceNaNTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SILENCE_NAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberSinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberSinhTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SINH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberSqrtTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SQRT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberTanTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberTanhTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TANH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberToBooleanTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_BOOLEAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberToInt32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_INT32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberToStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_STRING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberToUint32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_UINT32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberToUint8ClampedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TO_UINT8_CLAMPED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberTruncTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_TRUNC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationIntegral32OrMinusZeroToBigIntTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberAbsTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberAcosTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberAcoshTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberAsinTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberAsinhTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberAtanTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberAtanhTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberCbrtTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberCeilTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberClz32TestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberCosTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberCoshTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberExpTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberExpm1TestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberFloorTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberFroundTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberLog10TestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberLog1pTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberLog2TestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberLogTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberRoundTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberSignTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberSilenceNaNTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberSinTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberSinhTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberSqrtTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberTanTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberTanhTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberToBooleanTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberToInt32TestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberToStringTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberToUint32TestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberToUint8ClampedTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberTruncTestVtable {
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
pub struct TyperTestMonotonicityOperationNumberAddTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberAddTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberAddTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.number_add(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ADD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_add_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ADD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberAdd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 585)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberAddTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberAddTest>::new_typer_test_monotonicity_operation_number_add_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberAtan2Test {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberAtan2Test, base: TyperTest);

impl TyperTestMonotonicityOperationNumberAtan2Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.number_atan2(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ATAN2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_atan2_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ATAN2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberAtan2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 585)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberAtan2Test>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberAtan2Test>::new_typer_test_monotonicity_operation_number_atan2_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberBitwiseAndTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberBitwiseAndTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberBitwiseAndTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.number_bitwise_and(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_BITWISE_AND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_bitwise_and_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_BITWISE_AND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberBitwiseAnd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 585)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberBitwiseAndTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberBitwiseAndTest>::new_typer_test_monotonicity_operation_number_bitwise_and_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberBitwiseOrTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberBitwiseOrTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberBitwiseOrTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.number_bitwise_or(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_BITWISE_OR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_bitwise_or_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_BITWISE_OR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberBitwiseOr".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 585)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberBitwiseOrTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberBitwiseOrTest>::new_typer_test_monotonicity_operation_number_bitwise_or_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberBitwiseXorTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberBitwiseXorTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberBitwiseXorTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.number_bitwise_xor(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_BITWISE_XOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_bitwise_xor_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_BITWISE_XOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberBitwiseXor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 585)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberBitwiseXorTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberBitwiseXorTest>::new_typer_test_monotonicity_operation_number_bitwise_xor_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberDivideTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberDivideTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberDivideTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.number_divide(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_DIVIDE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_divide_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_DIVIDE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberDivide".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 585)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberDivideTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberDivideTest>::new_typer_test_monotonicity_operation_number_divide_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberImulTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberImulTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberImulTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.number_imul(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_IMUL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_imul_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_IMUL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberImul".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 585)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberImulTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberImulTest>::new_typer_test_monotonicity_operation_number_imul_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberMaxTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberMaxTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberMaxTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.number_max(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_MAX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_max_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_MAX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberMax".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 585)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberMaxTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberMaxTest>::new_typer_test_monotonicity_operation_number_max_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberMinTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberMinTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberMinTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.number_min(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_MIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_min_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_MIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberMin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 585)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberMinTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberMinTest>::new_typer_test_monotonicity_operation_number_min_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberModulusTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberModulusTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberModulusTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.number_modulus(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_MODULUS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_modulus_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_MODULUS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberModulus".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 585)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberModulusTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberModulusTest>::new_typer_test_monotonicity_operation_number_modulus_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberMultiplyTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberMultiplyTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberMultiplyTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.number_multiply(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_MULTIPLY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_multiply_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_MULTIPLY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberMultiply".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 585)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberMultiplyTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberMultiplyTest>::new_typer_test_monotonicity_operation_number_multiply_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberPowTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberPowTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberPowTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.number_pow(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_POW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_pow_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_POW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberPow".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 585)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberPowTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberPowTest>::new_typer_test_monotonicity_operation_number_pow_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberShiftLeftTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberShiftLeftTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberShiftLeftTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.number_shift_left(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SHIFT_LEFT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_shift_left_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SHIFT_LEFT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberShiftLeft".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 585)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberShiftLeftTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberShiftLeftTest>::new_typer_test_monotonicity_operation_number_shift_left_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberShiftRightLogicalTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberShiftRightLogicalTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberShiftRightLogicalTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.number_shift_right_logical(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SHIFT_RIGHT_LOGICAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_shift_right_logical_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SHIFT_RIGHT_LOGICAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberShiftRightLogical".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 585)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberShiftRightLogicalTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberShiftRightLogicalTest>::new_typer_test_monotonicity_operation_number_shift_right_logical_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberShiftRightTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberShiftRightTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberShiftRightTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.number_shift_right(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SHIFT_RIGHT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_shift_right_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SHIFT_RIGHT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberShiftRight".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 585)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberShiftRightTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberShiftRightTest>::new_typer_test_monotonicity_operation_number_shift_right_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationNumberSubtractTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationNumberSubtractTest, base: TyperTest);

impl TyperTestMonotonicityOperationNumberSubtractTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.number_subtract(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::number(),
                Type::number(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SUBTRACT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_number_subtract_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SUBTRACT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_NumberSubtract".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 585)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 585), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationNumberSubtractTest>(TestFactoryImpl::<TyperTestMonotonicityOperationNumberSubtractTest>::new_typer_test_monotonicity_operation_number_subtract_test())).0).release().cast())
    };
}

impl TyperTestMonotonicityOperationNumberAddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ADD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberAtan2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_ATAN2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberBitwiseAndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_BITWISE_AND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberBitwiseOrTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_BITWISE_OR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberBitwiseXorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_BITWISE_XOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberDivideTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_DIVIDE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberImulTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_IMUL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberMaxTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_MAX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberMinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_MIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberModulusTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_MODULUS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberMultiplyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_MULTIPLY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberPowTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_POW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberShiftLeftTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SHIFT_LEFT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberShiftRightLogicalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SHIFT_RIGHT_LOGICAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberShiftRightTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SHIFT_RIGHT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationNumberSubtractTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_NUMBER_SUBTRACT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberAddTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberAtan2TestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberBitwiseAndTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberBitwiseOrTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberBitwiseXorTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberDivideTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberImulTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberMaxTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberMinTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberModulusTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberMultiplyTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberPowTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberShiftLeftTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberShiftRightLogicalTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberShiftRightTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationNumberSubtractTestVtable {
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
pub struct TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerAddTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerAddTest, base: TyperTest);

impl TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerAddTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.speculative_additive_safe_integer_add(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_ADDITIVE_SAFE_INTEGER_ADD_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_additive_safe_integer_add_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_ADDITIVE_SAFE_INTEGER_ADD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 598)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerAddTest>(TestFactoryImpl::<TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerAddTest>::new_typer_test_monotonicity_operation_speculative_additive_safe_integer_add_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerSubtractTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerSubtractTest, base: TyperTest);

impl TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerSubtractTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.speculative_additive_safe_integer_subtract(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_ADDITIVE_SAFE_INTEGER_SUBTRACT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_additive_safe_integer_subtract_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_ADDITIVE_SAFE_INTEGER_SUBTRACT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 598)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerSubtractTest>(TestFactoryImpl::<TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerSubtractTest>::new_typer_test_monotonicity_operation_speculative_additive_safe_integer_subtract_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberAddTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationSpeculativeNumberAddTest, base: TyperTest);

impl TyperTestMonotonicityOperationSpeculativeNumberAddTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.speculative_number_add(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_ADD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_number_add_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_ADD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_SpeculativeNumberAdd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 598)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationSpeculativeNumberAddTest>(TestFactoryImpl::<TyperTestMonotonicityOperationSpeculativeNumberAddTest>::new_typer_test_monotonicity_operation_speculative_number_add_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberBitwiseAndTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationSpeculativeNumberBitwiseAndTest, base: TyperTest);

impl TyperTestMonotonicityOperationSpeculativeNumberBitwiseAndTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.speculative_number_bitwise_and(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_BITWISE_AND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_number_bitwise_and_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_BITWISE_AND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_SpeculativeNumberBitwiseAnd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 598)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationSpeculativeNumberBitwiseAndTest>(TestFactoryImpl::<TyperTestMonotonicityOperationSpeculativeNumberBitwiseAndTest>::new_typer_test_monotonicity_operation_speculative_number_bitwise_and_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberBitwiseOrTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationSpeculativeNumberBitwiseOrTest, base: TyperTest);

impl TyperTestMonotonicityOperationSpeculativeNumberBitwiseOrTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.speculative_number_bitwise_or(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_BITWISE_OR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_number_bitwise_or_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_BITWISE_OR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_SpeculativeNumberBitwiseOr".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 598)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationSpeculativeNumberBitwiseOrTest>(TestFactoryImpl::<TyperTestMonotonicityOperationSpeculativeNumberBitwiseOrTest>::new_typer_test_monotonicity_operation_speculative_number_bitwise_or_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberBitwiseXorTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationSpeculativeNumberBitwiseXorTest, base: TyperTest);

impl TyperTestMonotonicityOperationSpeculativeNumberBitwiseXorTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.speculative_number_bitwise_xor(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_BITWISE_XOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_number_bitwise_xor_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_BITWISE_XOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_SpeculativeNumberBitwiseXor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 598)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationSpeculativeNumberBitwiseXorTest>(TestFactoryImpl::<TyperTestMonotonicityOperationSpeculativeNumberBitwiseXorTest>::new_typer_test_monotonicity_operation_speculative_number_bitwise_xor_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberDivideTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationSpeculativeNumberDivideTest, base: TyperTest);

impl TyperTestMonotonicityOperationSpeculativeNumberDivideTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.speculative_number_divide(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_DIVIDE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_number_divide_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_DIVIDE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_SpeculativeNumberDivide".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 598)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationSpeculativeNumberDivideTest>(TestFactoryImpl::<TyperTestMonotonicityOperationSpeculativeNumberDivideTest>::new_typer_test_monotonicity_operation_speculative_number_divide_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberModulusTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationSpeculativeNumberModulusTest, base: TyperTest);

impl TyperTestMonotonicityOperationSpeculativeNumberModulusTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.speculative_number_modulus(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_MODULUS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_number_modulus_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_MODULUS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_SpeculativeNumberModulus".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 598)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationSpeculativeNumberModulusTest>(TestFactoryImpl::<TyperTestMonotonicityOperationSpeculativeNumberModulusTest>::new_typer_test_monotonicity_operation_speculative_number_modulus_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberMultiplyTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationSpeculativeNumberMultiplyTest, base: TyperTest);

impl TyperTestMonotonicityOperationSpeculativeNumberMultiplyTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.speculative_number_multiply(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_MULTIPLY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_number_multiply_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_MULTIPLY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_SpeculativeNumberMultiply".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 598)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationSpeculativeNumberMultiplyTest>(TestFactoryImpl::<TyperTestMonotonicityOperationSpeculativeNumberMultiplyTest>::new_typer_test_monotonicity_operation_speculative_number_multiply_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberPowTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationSpeculativeNumberPowTest, base: TyperTest);

impl TyperTestMonotonicityOperationSpeculativeNumberPowTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.speculative_number_pow(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_POW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_number_pow_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_POW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_SpeculativeNumberPow".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 598)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationSpeculativeNumberPowTest>(TestFactoryImpl::<TyperTestMonotonicityOperationSpeculativeNumberPowTest>::new_typer_test_monotonicity_operation_speculative_number_pow_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberShiftLeftTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationSpeculativeNumberShiftLeftTest, base: TyperTest);

impl TyperTestMonotonicityOperationSpeculativeNumberShiftLeftTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.speculative_number_shift_left(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_SHIFT_LEFT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_number_shift_left_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_SHIFT_LEFT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_SpeculativeNumberShiftLeft".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 598)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationSpeculativeNumberShiftLeftTest>(TestFactoryImpl::<TyperTestMonotonicityOperationSpeculativeNumberShiftLeftTest>::new_typer_test_monotonicity_operation_speculative_number_shift_left_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberShiftRightLogicalTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationSpeculativeNumberShiftRightLogicalTest, base: TyperTest);

impl TyperTestMonotonicityOperationSpeculativeNumberShiftRightLogicalTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.speculative_number_shift_right_logical(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_SHIFT_RIGHT_LOGICAL_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_number_shift_right_logical_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_SHIFT_RIGHT_LOGICAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_SpeculativeNumberShiftRightLogical".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 598)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationSpeculativeNumberShiftRightLogicalTest>(TestFactoryImpl::<TyperTestMonotonicityOperationSpeculativeNumberShiftRightLogicalTest>::new_typer_test_monotonicity_operation_speculative_number_shift_right_logical_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberShiftRightTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationSpeculativeNumberShiftRightTest, base: TyperTest);

impl TyperTestMonotonicityOperationSpeculativeNumberShiftRightTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.speculative_number_shift_right(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_SHIFT_RIGHT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_number_shift_right_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_SHIFT_RIGHT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_SpeculativeNumberShiftRight".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 598)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationSpeculativeNumberShiftRightTest>(TestFactoryImpl::<TyperTestMonotonicityOperationSpeculativeNumberShiftRightTest>::new_typer_test_monotonicity_operation_speculative_number_shift_right_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeNumberSubtractTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationSpeculativeNumberSubtractTest, base: TyperTest);

impl TyperTestMonotonicityOperationSpeculativeNumberSubtractTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.speculative_number_subtract(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_SUBTRACT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_number_subtract_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_SUBTRACT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_SpeculativeNumberSubtract".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 598)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationSpeculativeNumberSubtractTest>(TestFactoryImpl::<TyperTestMonotonicityOperationSpeculativeNumberSubtractTest>::new_typer_test_monotonicity_operation_speculative_number_subtract_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTest, base: TyperTest);

impl TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.speculative_small_integer_add(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_SMALL_INTEGER_ADD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_small_integer_add_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_SMALL_INTEGER_ADD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_SpeculativeSmallIntegerAdd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 598)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationSpeculativeSmallIntegerAddTest>(TestFactoryImpl::<TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTest>::new_typer_test_monotonicity_operation_speculative_small_integer_add_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTestMonotonicityOperationSpeculativeSmallIntegerSubtractTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestMonotonicityOperationSpeculativeSmallIntegerSubtractTest, base: TyperTest);

impl TyperTestMonotonicityOperationSpeculativeSmallIntegerSubtractTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            typer = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.speculative_small_integer_subtract(type1, type2)
            })
        );
        for _ in 0..self.repetitions {
            self.test_binary_monotonicity(
                Ptr::to(&mut rt::scoped(function_4::new_copy(typer.p())).0),
                Type::any(),
                Type::any(),
            );
        }
    }
}

pub static TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_SMALL_INTEGER_SUBTRACT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_typer_test_monotonicity_operation_speculative_small_integer_subtract_test_test_info() {
    *TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_SMALL_INTEGER_SUBTRACT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Monotonicity_Operation_SpeculativeSmallIntegerSubtract".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 598)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 598), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestMonotonicityOperationSpeculativeSmallIntegerSubtractTest>(TestFactoryImpl::<TyperTestMonotonicityOperationSpeculativeSmallIntegerSubtractTest>::new_typer_test_monotonicity_operation_speculative_small_integer_subtract_test())).0).release().cast())
    };
}

impl TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerAddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_ADDITIVE_SAFE_INTEGER_ADD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerSubtractTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_ADDITIVE_SAFE_INTEGER_SUBTRACT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationSpeculativeNumberAddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_ADD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationSpeculativeNumberBitwiseAndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_BITWISE_AND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationSpeculativeNumberBitwiseOrTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_BITWISE_OR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationSpeculativeNumberBitwiseXorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_BITWISE_XOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationSpeculativeNumberDivideTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_DIVIDE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationSpeculativeNumberModulusTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_MODULUS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationSpeculativeNumberMultiplyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_MULTIPLY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationSpeculativeNumberPowTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_POW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationSpeculativeNumberShiftLeftTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_SHIFT_LEFT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationSpeculativeNumberShiftRightLogicalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_SHIFT_RIGHT_LOGICAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationSpeculativeNumberShiftRightTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_SHIFT_RIGHT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationSpeculativeNumberSubtractTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_NUMBER_SUBTRACT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_SMALL_INTEGER_ADD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
}

impl TyperTestMonotonicityOperationSpeculativeSmallIntegerSubtractTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MONOTONICITY_OPERATION_SPECULATIVE_SMALL_INTEGER_SUBTRACT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerAddTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeAdditiveSafeIntegerSubtractTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeNumberAddTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeNumberBitwiseAndTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeNumberBitwiseOrTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeNumberBitwiseXorTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeNumberDivideTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeNumberModulusTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeNumberMultiplyTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeNumberPowTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeNumberShiftLeftTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeNumberShiftRightLogicalTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeNumberShiftRightTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeNumberSubtractTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeSmallIntegerAddTestVtable {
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
    type_info: ptr::null(),
    slots: TyperTestMonotonicityOperationSpeculativeSmallIntegerSubtractTestVtable {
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
pub struct TyperTestManualOperationNumberMaxTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestManualOperationNumberMaxTest, base: TyperTest);

impl TyperTestManualOperationNumberMaxTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            t = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.number_max(type1, type2)
            })
        );
        let zero = Type::constant(0.0, self.zone());
        let zero_or_minuszero = Type::union_(zero, Type::minus_zero(), self.zone());
        let dot_five = Type::constant(0.5, self.zone());
        let a = t.call(Type::minus_zero(), Type::minus_zero());
        check!(Type::minus_zero().is(a), c"Type::MinusZero().Is(a)");
        let b = t.call(Type::minus_zero(), zero_or_minuszero);
        check!(Type::minus_zero().is(b), c"Type::MinusZero().Is(b)");
        check!(zero.is(b), c"zero.Is(b)");
        check_6!(a.is(b), c"a.Is(b)");
        let c = t.call(zero_or_minuszero, Type::minus_zero());
        check!(Type::minus_zero().is(c), c"Type::MinusZero().Is(c)");
        check!(zero.is(c), c"zero.Is(c)");
        check_6!(a.is(c), c"a.Is(c)");
        let d = t.call(zero_or_minuszero, zero_or_minuszero);
        check!(Type::minus_zero().is(d), c"Type::MinusZero().Is(d)");
        check!(zero.is(d), c"zero.Is(d)");
        check_6!(b.is(d), c"b.Is(d)");
        check_6!(c.is(d), c"c.Is(d)");
        let e = t.call(Type::minus_zero(), Type::union_(Type::minus_zero(), dot_five, self.zone()));
        check!(Type::minus_zero().is(e), c"Type::MinusZero().Is(e)");
        check!(dot_five.is(e), c"dot_five.Is(e)");
        check_6!(a.is(e), c"a.Is(e)");
        let f = t.call(Type::minus_zero(), zero);
        check!(zero.is(f), c"zero.Is(f)");
        check_6!(f.is(b), c"f.Is(b)");
        let g = t.call(zero, Type::minus_zero());
        check!(zero.is(g), c"zero.Is(g)");
        check_6!(g.is(c), c"g.Is(c)");
        let h = t.call(Type::signed32(), Type::minus_zero());
        check!(Type::minus_zero().is(h), c"Type::MinusZero().Is(h)");
        let i = t.call(Type::signed32(), zero_or_minuszero);
        check_6!(h.is(i), c"h.Is(i)");
    }
}

pub static TYPER_TEST_MANUAL_OPERATION_NUMBER_MAX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_manual_operation_number_max_test_test_info() {
    *TYPER_TEST_MANUAL_OPERATION_NUMBER_MAX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Manual_Operation_NumberMax".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 601)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 601), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 601), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestManualOperationNumberMaxTest>(TestFactoryImpl::<TyperTestManualOperationNumberMaxTest>::new_typer_test_manual_operation_number_max_test())).0).release().cast())
    };
}

impl TyperTestManualOperationNumberMaxTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MANUAL_OPERATION_NUMBER_MAX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestManualOperationNumberMaxTestVtable {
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
pub struct TyperTestManualOperationNumberMinTest {
    pub base: TyperTest,
}

rt::derives!(TyperTestManualOperationNumberMinTest, base: TyperTest);

impl TyperTestManualOperationNumberMinTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            function_4<*mut Type, *mut Type, Type>,
            t = rt::function!(move |type1: *mut Type, type2: *mut Type| -> Type {
                let type1 = *type1;
                let type2 = *type2;
                self.operation_typer.number_min(type1, type2)
            })
        );
        let zero = Type::constant(0.0, self.zone());
        let zero_or_minuszero = Type::union_(zero, Type::minus_zero(), self.zone());
        let one = Type::constant(1.0, self.zone());
        let minus_dot_five = Type::constant(-0.5, self.zone());
        let a = t.call(Type::minus_zero(), Type::minus_zero());
        check!(Type::minus_zero().is(a), c"Type::MinusZero().Is(a)");
        let b = t.call(Type::minus_zero(), zero_or_minuszero);
        check!(Type::minus_zero().is(b), c"Type::MinusZero().Is(b)");
        check!(zero.is(b), c"zero.Is(b)");
        check_6!(a.is(b), c"a.Is(b)");
        let c = t.call(zero_or_minuszero, Type::minus_zero());
        check!(Type::minus_zero().is(c), c"Type::MinusZero().Is(c)");
        check!(zero.is(c), c"zero.Is(c)");
        check_6!(a.is(c), c"a.Is(c)");
        let d = t.call(zero_or_minuszero, zero_or_minuszero);
        check!(Type::minus_zero().is(d), c"Type::MinusZero().Is(d)");
        check!(zero.is(d), c"zero.Is(d)");
        check_6!(b.is(d), c"b.Is(d)");
        check_6!(c.is(d), c"c.Is(d)");
        let e = t.call(Type::minus_zero(), Type::union_(Type::minus_zero(), minus_dot_five, self.zone()));
        check!(Type::minus_zero().is(e), c"Type::MinusZero().Is(e)");
        check!(minus_dot_five.is(e), c"minus_dot_five.Is(e)");
        check_6!(a.is(e), c"a.Is(e)");
        let f = t.call(Type::minus_zero(), zero);
        check!(Type::minus_zero().is(f), c"Type::MinusZero().Is(f)");
        check_6!(f.is(b), c"f.Is(b)");
        let g = t.call(zero, Type::minus_zero());
        check!(Type::minus_zero().is(g), c"Type::MinusZero().Is(g)");
        check_6!(g.is(c), c"g.Is(c)");
        let h = t.call(one, Type::minus_zero());
        check!(Type::minus_zero().is(h), c"Type::MinusZero().Is(h)");
        let i = t.call(Type::signed32(), Type::minus_zero());
        check!(Type::minus_zero().is(i), c"Type::MinusZero().Is(i)");
        let j = t.call(Type::signed32(), zero_or_minuszero);
        check_6!(i.is(j), c"i.Is(j)");
    }
}

pub static TYPER_TEST_MANUAL_OPERATION_NUMBER_MIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typer_test_manual_operation_number_min_test_test_info() {
    *TYPER_TEST_MANUAL_OPERATION_NUMBER_MIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TyperTest".p(), rt::zeroed!(allocator<i8>))).0), c"Manual_Operation_NumberMin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 650)).0), get_type_id_typer_test(), SuiteApiResolver::<TyperTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 650), SuiteApiResolver::<TyperTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typer-unittest.cc".p(), 650), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTyperTestManualOperationNumberMinTest>(TestFactoryImpl::<TyperTestManualOperationNumberMinTest>::new_typer_test_manual_operation_number_min_test())).0).release().cast())
    };
}

impl TyperTestManualOperationNumberMinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TyperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPER_TEST_MANUAL_OPERATION_NUMBER_MIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TyperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TyperTestManualOperationNumberMinTestVtable {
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
