// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/typer-unittest.cc

use crate::lib::__functional::function::{__Cr_function_8eaa9, __Cr_function_fn_e82cf};
use crate::lib::__functional::operations::{__Cr_equal_to_7c429, __Cr_less_755af, greater, plus};
use crate::lib::__math::traits::isnan_f64;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_0047_00047, __Cr_unique_ptr_040f_c040f, __Cr_unique_ptr_1fef_71fef, __Cr_unique_ptr_200a_0200a,
    __Cr_unique_ptr_28ee_528ee, __Cr_unique_ptr_42a2_b42a2, __Cr_unique_ptr_4823_e4823, __Cr_unique_ptr_5424_35424,
    __Cr_unique_ptr_55b7_b55b7, __Cr_unique_ptr_57c2_d57c2, __Cr_unique_ptr_594b_b594b, __Cr_unique_ptr_63b8_563b8,
    __Cr_unique_ptr_6433_06433, __Cr_unique_ptr_7085_d7085, __Cr_unique_ptr_73ff_373ff, __Cr_unique_ptr_742d_0742d,
    __Cr_unique_ptr_789d_d789d, __Cr_unique_ptr_7a88_f7a88, __Cr_unique_ptr_837e_7837e, __Cr_unique_ptr_9ae5_69ae5,
    __Cr_unique_ptr_a77b_2a77b, __Cr_unique_ptr_b034_bb034, __Cr_unique_ptr_bb27_8bb27, __Cr_unique_ptr_cc01_ccc01,
    __Cr_unique_ptr_d18d_9d18d, __Cr_unique_ptr_dc5f_1e0653f432cddc5f, __Cr_unique_ptr_df56_1df56,
    __Cr_unique_ptr_df56_fdf56, __Cr_unique_ptr_eb89_1eb89, __Cr_unique_ptr_fe0e_bfe0e, make_unique_T_712,
    unique_ptr_003b, unique_ptr_018b, unique_ptr_0307, unique_ptr_051a, unique_ptr_07a8, unique_ptr_07c8,
    unique_ptr_0cfe, unique_ptr_0d8d, unique_ptr_0da2, unique_ptr_0dae, unique_ptr_0ecc, unique_ptr_0f71,
    unique_ptr_1137, unique_ptr_152a, unique_ptr_195b, unique_ptr_1985, unique_ptr_1a85, unique_ptr_1d37,
    unique_ptr_1edb, unique_ptr_210b, unique_ptr_2212, unique_ptr_2236, unique_ptr_2304, unique_ptr_24e9,
    unique_ptr_2fbd, unique_ptr_3086, unique_ptr_3177, unique_ptr_3209, unique_ptr_3214, unique_ptr_3218,
    unique_ptr_32a4, unique_ptr_3aee, unique_ptr_3bae, unique_ptr_3c23, unique_ptr_4268, unique_ptr_42cf,
    unique_ptr_42d2, unique_ptr_42fe, unique_ptr_4426, unique_ptr_4447, unique_ptr_46c9, unique_ptr_49a9,
    unique_ptr_4aa7, unique_ptr_4bfc, unique_ptr_4c65, unique_ptr_4c6c, unique_ptr_506a, unique_ptr_5397,
    unique_ptr_55ab, unique_ptr_564c, unique_ptr_57f2, unique_ptr_5844, unique_ptr_58a1, unique_ptr_596a,
    unique_ptr_5aa0, unique_ptr_5ba4, unique_ptr_5fd5, unique_ptr_65f4, unique_ptr_68d1, unique_ptr_6a74,
    unique_ptr_6c2f, unique_ptr_6c91, unique_ptr_70fd, unique_ptr_7520, unique_ptr_7537, unique_ptr_76f5,
    unique_ptr_79f5, unique_ptr_7a67, unique_ptr_7c7d, unique_ptr_8031, unique_ptr_81f3, unique_ptr_887d,
    unique_ptr_89d2, unique_ptr_8d71, unique_ptr_8f55, unique_ptr_9086, unique_ptr_924b, unique_ptr_9707,
    unique_ptr_9ae7, unique_ptr_9b47, unique_ptr_9c0f, unique_ptr_9e53, unique_ptr_9f1f, unique_ptr_9fbb,
    unique_ptr_a1b9, unique_ptr_a4fc, unique_ptr_a511, unique_ptr_a53b, unique_ptr_a588, unique_ptr_a59b,
    unique_ptr_a614, unique_ptr_a669, unique_ptr_a7ce, unique_ptr_a941, unique_ptr_aa52, unique_ptr_ab71,
    unique_ptr_aedd, unique_ptr_af0d, unique_ptr_afcb, unique_ptr_b28c, unique_ptr_b332, unique_ptr_b3a1,
    unique_ptr_b741, unique_ptr_b83e, unique_ptr_b9bd, unique_ptr_b9d6, unique_ptr_bbc7, unique_ptr_bd3b,
    unique_ptr_c07f, unique_ptr_c7e0, unique_ptr_c805, unique_ptr_c81b, unique_ptr_c86d, unique_ptr_cadc,
    unique_ptr_cbf8, unique_ptr_cc96, unique_ptr_d18f, unique_ptr_d2f9, unique_ptr_d3dd, unique_ptr_d419,
    unique_ptr_d436, unique_ptr_d444, unique_ptr_d8a6, unique_ptr_dc3c, unique_ptr_dcde, unique_ptr_dd47,
    unique_ptr_dd87, unique_ptr_e948, unique_ptr_eab9, unique_ptr_ee4f, unique_ptr_ef4f, unique_ptr_f020,
    unique_ptr_f071, unique_ptr_f107, unique_ptr_f1f0, unique_ptr_f64f, unique_ptr_fc42, unique_ptr_fd93,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::__vector::vector::{__Cr_vector_Node_ptr_6063a, vector_f64};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::common::globals::{kMaxInt, kMinInt};
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::js_heap_broker::{CurrentHeapBrokerScope, JSHeapBroker};
use crate::src::compiler::js_operator::{JSOperator, JSOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::operation_typer::OperationTyper;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::simplified_operator::{SimplifiedOperatorBuilder, number_operation_hint};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::{RangeType, Type};
use crate::src::copies::base::overflowing_math::Divide_f64;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::IsMinusZero;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::type_hints::compare_operation_hint;
use crate::src::utils::utils::{FeedbackSlot, Modulo};
use crate::test_::common::types_fuzz::Types;
use crate::test_::unittests::compiler::graph_unittest::{GraphTest, TypedGraphTest};
use crate::test_::unittests::copies::lib::__functional::operations::{
    greater_equal_f64, less_equal_f64, minus_f64, multiplies_f64,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TyperTest;
use crate::test_::unittests::test_utils::{
    TestWithIsolate, TestWithNativeContextAndZone, WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

/// TODO(titzer): generate a large set of deterministic inputs for these tests.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest {
    pub base: TypedGraphTest,
    pub kRepetitions: i32,
    pub current_broker_: CurrentHeapBrokerScope,
    pub operation_typer_: OperationTyper,
    pub types_: Types,
    pub javascript_: JSOperatorBuilder,
    pub simplified_: SimplifiedOperatorBuilder,
    pub context_node_: *mut Node,
    pub rng_: *mut RandomNumberGenerator,
    pub integers: vector_f64,
    pub int32s: vector_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_vtable {
    pub destroy: unsafe fn(*mut TyperTest),
    pub delete: unsafe fn(*mut TyperTest),
    pub SetUp: unsafe fn(*mut TyperTest),
    pub TearDown: unsafe fn(*mut TyperTest),
    pub TestBody: unsafe fn(*mut TyperTest),
    pub Setup: unsafe fn(*mut TyperTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_VTABLE: rt::Const<(rt::VTable<TyperTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_vtable {
        destroy: TyperTest::dtor,
        delete: |p0| unsafe {
            TyperTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const TyperTest_VTABLE.0.0.slots as *const rt::Table;
        vector_f64::__Cr_dtor_6810b(&raw mut (*this).int32s);
        vector_f64::__Cr_dtor_6810b(&raw mut (*this).integers);
        Types::dtor(&raw mut (*this).types_);
        TypedGraphTest::dtor(this as *mut TypedGraphTest);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypedGraphTest::ctor(this as *mut TypedGraphTest, 3);
        *(this as *mut *const rt::Table) = &raw const TyperTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).kRepetitions = 50;
        _ = CurrentHeapBrokerScope::new(GraphTest::broker(this as *mut GraphTest));
        OperationTyper::ctor(
            &raw mut (*this).operation_typer_,
            GraphTest::broker(this as *mut GraphTest),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        Types::ctor(
            &raw mut (*this).types_,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::random_number_generator(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
        );
        JSOperatorBuilder::ctor(
            &raw mut (*this).javascript_,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        SimplifiedOperatorBuilder::ctor(
            &raw mut (*this).simplified_,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        (*this).integers = vector_f64::new();
        (*this).int32s = vector_f64::new();
        (*this).context_node_ = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Parameter(GraphTest::common(this as *mut GraphTest), 2, std::ptr::null::<i8>()),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        (*this).rng_ = WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::random_number_generator(
            this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        vector_f64::__Cr_push_back_T_780bf(&raw mut (*this).integers, 0.0);
        vector_f64::__Cr_push_back_T_780bf(&raw mut (*this).integers, 0.0);
        vector_f64::__Cr_push_back_T_780bf(&raw mut (*this).integers, -1.0);
        vector_f64::__Cr_push_back_T_780bf(&raw mut (*this).integers, 1.0);
        vector_f64::__Cr_push_back_T_780bf(&raw mut (*this).integers, -f64::INFINITY);
        vector_f64::__Cr_push_back_T_780bf(&raw mut (*this).integers, f64::INFINITY);
        for _ in 0..5i32 {
            let mut x = RandomNumberGenerator::NextInt((*this).rng_) as f64;
            vector_f64::__Cr_push_back_T_7444b(&raw mut (*this).integers, x);
            x *= RandomNumberGenerator::NextInt((*this).rng_) as f64;
            if !IsMinusZero(x) {
                vector_f64::__Cr_push_back_T_7444b(&raw mut (*this).integers, x);
            }
        }
        vector_f64::__Cr_push_back_T_780bf(&raw mut (*this).int32s, 0.0);
        vector_f64::__Cr_push_back_T_780bf(&raw mut (*this).int32s, 0.0);
        vector_f64::__Cr_push_back_T_780bf(&raw mut (*this).int32s, -1.0);
        vector_f64::__Cr_push_back_T_780bf(&raw mut (*this).int32s, 1.0);
        vector_f64::__Cr_push_back_T_780bf(&raw mut (*this).int32s, kMinInt as f64);
        vector_f64::__Cr_push_back_T_780bf(&raw mut (*this).int32s, kMaxInt as f64);
        for _ in 0..10i32 {
            vector_f64::__Cr_push_back_T_780bf(
                &raw mut (*this).int32s,
                RandomNumberGenerator::NextInt((*this).rng_) as f64,
            );
        }
    }

    #[inline]
    pub unsafe fn TypeUnaryOp(this: *mut Self, op: *const Operator, type0: Type) -> Type {
        let p0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        NodeProperties::SetType(p0, type0);
        let mut inputs = __Cr_vector_Node_ptr_6063a::new();
        let _inputs = rt::guard(&raw mut inputs);
        __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(&raw mut inputs, p0);
        if OperatorProperties::HasContextInput(op) {
            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(&raw mut inputs, (*this).context_node_);
        }
        let mut i: i32 = 0;
        while i < OperatorProperties::GetFrameStateInputCount(op) {
            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_780bf(
                &raw mut inputs,
                GraphTest::EmptyFrameState(this as *mut GraphTest),
            );
            i = i.wrapping_add(1);
        }
        let mut i: i32 = 0;
        while i < Operator::EffectInputCount(op) {
            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_780bf(
                &raw mut inputs,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            i = i.wrapping_add(1);
        }
        let mut i: i32 = 0;
        while i < Operator::ControlInputCount(op) {
            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_780bf(
                &raw mut inputs,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            i = i.wrapping_add(1);
        }
        let n = TFGraph::NewNode_i32(
            GraphTest::graph(this as *mut GraphTest),
            op,
            __Cr_vector_Node_ptr_6063a::size(&raw const inputs) as i32,
            __Cr_vector_Node_ptr_6063a::front(&raw mut inputs),
            false,
        );
        NodeProperties::GetType(n)
    }

    #[inline]
    pub unsafe fn UndefinedConstant(this: *mut Self) -> *mut Node {
        let value =
            Handle::<HeapObject>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>
                )) as *mut FactoryBase<Factory>,
            ));
        TFGraph::NewNode(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::HeapConstant(GraphTest::common(this as *mut GraphTest), &raw const value),
        )
    }

    #[inline]
    pub unsafe fn TypeBinaryOp(this: *mut Self, op: *const Operator, lhs: Type, rhs: Type) -> Type {
        let p0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let p1 = GraphTest::Parameter(this as *mut GraphTest, 1);
        NodeProperties::SetType(p0, lhs);
        NodeProperties::SetType(p1, rhs);
        let mut inputs = __Cr_vector_Node_ptr_6063a::new();
        let _inputs = rt::guard(&raw mut inputs);
        __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(&raw mut inputs, p0);
        __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(&raw mut inputs, p1);
        if JSOperator::IsBinaryWithFeedback(Operator::opcode(op)) {
            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_780bf(&raw mut inputs, Self::UndefinedConstant(this)); // Feedback vector.
        }
        if OperatorProperties::HasContextInput(op) {
            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(&raw mut inputs, (*this).context_node_);
        }
        let mut i: i32 = 0;
        while i < OperatorProperties::GetFrameStateInputCount(op) {
            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_780bf(
                &raw mut inputs,
                GraphTest::EmptyFrameState(this as *mut GraphTest),
            );
            i = i.wrapping_add(1);
        }
        let mut i: i32 = 0;
        while i < Operator::EffectInputCount(op) {
            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_780bf(
                &raw mut inputs,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            i = i.wrapping_add(1);
        }
        let mut i: i32 = 0;
        while i < Operator::ControlInputCount(op) {
            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_780bf(
                &raw mut inputs,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            i = i.wrapping_add(1);
        }
        let n = TFGraph::NewNode_i32(
            GraphTest::graph(this as *mut GraphTest),
            op,
            __Cr_vector_Node_ptr_6063a::size(&raw const inputs) as i32,
            __Cr_vector_Node_ptr_6063a::front(&raw mut inputs),
            false,
        );
        NodeProperties::GetType(n)
    }

    #[inline]
    pub unsafe fn RandomRange(this: *mut Self, int32: bool) -> Type {
        let numbers: *mut vector_f64 = if int32 { &raw mut (*this).int32s } else { &raw mut (*this).integers };
        let i = *vector_f64::op_index(
            numbers,
            RandomNumberGenerator::NextInt_i32((*this).rng_, vector_f64::size(numbers) as i32) as usize,
        );
        let j = *vector_f64::op_index(
            numbers,
            RandomNumberGenerator::NextInt_i32((*this).rng_, vector_f64::size(numbers) as i32) as usize,
        );
        Self::NewRange(this, i, j)
    }

    #[inline]
    pub unsafe fn NewRange(this: *mut Self, mut i: f64, mut j: f64) -> Type {
        if i > j {
            __Cr_swap_T_T_41_4e003::<f64>(&raw mut i, &raw mut j);
        }
        Type::Range_f64(i, j, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone))
    }

    #[inline]
    pub unsafe fn RandomInt_f64(this: *mut Self, min: f64, max: f64) -> f64 {
        match RandomNumberGenerator::NextInt_i32((*this).rng_, 4) {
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
            return RandomNumberGenerator::NextInt((*this).rng_) as f64
                * RandomNumberGenerator::NextInt((*this).rng_) as f64;
        }
        let result: f64 = rt::math::nearbyint(min + (max - min) * RandomNumberGenerator::NextDouble((*this).rng_));
        if IsMinusZero(result) {
            return 0.0;
        }
        if isnan_f64(result) {
            return if RandomNumberGenerator::NextInt_i32((*this).rng_, 2) != 0 { min } else { max };
        }
        result
    }

    #[inline]
    pub unsafe fn RandomInt(this: *mut Self, range: *const RangeType) -> f64 {
        Self::RandomInt_f64(this, RangeType::Min(range), RangeType::Max(range))
    }

    #[inline]
    pub unsafe fn RandomSubtype(this: *mut Self, type_: Type) -> Type {
        let mut subtype = Type::new();
        loop {
            subtype = Types::Fuzz(&raw mut (*this).types_, 4);
            if Type::Is(&raw const subtype, type_) {
                break;
            }
        }
        subtype
    }

    /// Careful, this function runs O(max_width^5) trials.
    #[inline]
    pub unsafe fn TestBinaryArithOpCloseToZero_fn(
        this: *mut Self,
        op: *const Operator,
        opfun: Option<unsafe fn(f64, f64) -> f64>,
        max_width: i32,
    ) {
        let min_min: i32 = (-2i32).wrapping_sub(max_width / 2);
        let max_min: i32 = 2i32.wrapping_add(max_width / 2);
        for width in 0..max_width {
            let mut lmin = min_min;
            while lmin <= max_min {
                let mut rmin = min_min;
                while rmin <= max_min {
                    let r1 = Self::NewRange(this, lmin as f64, lmin.wrapping_add(width) as f64);
                    let r2 = Self::NewRange(this, rmin as f64, rmin.wrapping_add(width) as f64);
                    let expected_type = Self::TypeBinaryOp(this, op, r1, r2);
                    for x1 in lmin..lmin.wrapping_add(width) {
                        for x2 in rmin..rmin.wrapping_add(width) {
                            let result_value: f64 = rt::known(opfun)(x1 as f64, x2 as f64);
                            let result_type = Type::Constant(
                                result_value,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            );
                            {
                                let mut gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::new_bool_0(Type::Is(
                                        &raw const result_type,
                                        expected_type,
                                    )),
                                    expected_result: true,
                                };
                                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t_1, Message);
                                        rt::temp!(t_4, basic_string<i8>);
                                        rt::temp!(t_3, AssertHelper);
                                        Message::ctor(t_1.p());
                                        let a_2 = t_1.live() as *const Message;
                                        AssertHelper::ctor_string_view(
                                            t_3.p(),
                                            TestPartResult::kNonFatalFailure,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                                                __size_: 47,
                                                _of: std::marker::PhantomData,
                                            },
                                            187,
                                            <basic_string<i8>>::to_string_view({
                                                GetBoolAssertionFailureMessage(
                                                    t_4.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"result_type.Is(expected_type)".as_ptr(),
                                                    c"false".as_ptr(),
                                                    c"true".as_ptr(),
                                                );
                                                t_4.live()
                                            }),
                                        );
                                        AssertHelper::op_assign(t_3.live(), a_2);
                                    }
                                }
                            }
                        }
                    }
                    rmin = rmin.wrapping_add(1);
                }
                lmin = lmin.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn TestBinaryArithOpCloseToZero_minus_f64(
        this: *mut Self,
        op: *const Operator,
        opfun: minus_f64,
        max_width: i32,
    ) {
        let min_min: i32 = (-2i32).wrapping_sub(max_width / 2);
        let max_min: i32 = 2i32.wrapping_add(max_width / 2);
        for width in 0..max_width {
            let mut lmin = min_min;
            while lmin <= max_min {
                let mut rmin = min_min;
                while rmin <= max_min {
                    let r1 = Self::NewRange(this, lmin as f64, lmin.wrapping_add(width) as f64);
                    let r2 = Self::NewRange(this, rmin as f64, rmin.wrapping_add(width) as f64);
                    let expected_type = Self::TypeBinaryOp(this, op, r1, r2);
                    for x1 in lmin..lmin.wrapping_add(width) {
                        for x2 in rmin..rmin.wrapping_add(width) {
                            let result_value = opfun.call(x1 as f64, x2 as f64);
                            let result_type = Type::Constant(
                                result_value,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            );
                            {
                                let mut gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::new_bool_0(Type::Is(
                                        &raw const result_type,
                                        expected_type,
                                    )),
                                    expected_result: true,
                                };
                                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t_1, Message);
                                        rt::temp!(t_4, basic_string<i8>);
                                        rt::temp!(t_3, AssertHelper);
                                        Message::ctor(t_1.p());
                                        let a_2 = t_1.live() as *const Message;
                                        AssertHelper::ctor_string_view(
                                            t_3.p(),
                                            TestPartResult::kNonFatalFailure,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                                                __size_: 47,
                                                _of: std::marker::PhantomData,
                                            },
                                            187,
                                            <basic_string<i8>>::to_string_view({
                                                GetBoolAssertionFailureMessage(
                                                    t_4.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"result_type.Is(expected_type)".as_ptr(),
                                                    c"false".as_ptr(),
                                                    c"true".as_ptr(),
                                                );
                                                t_4.live()
                                            }),
                                        );
                                        AssertHelper::op_assign(t_3.live(), a_2);
                                    }
                                }
                            }
                        }
                    }
                    rmin = rmin.wrapping_add(1);
                }
                lmin = lmin.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn TestBinaryArithOpCloseToZero_multiplies_f64(
        this: *mut Self,
        op: *const Operator,
        opfun: multiplies_f64,
        max_width: i32,
    ) {
        let min_min: i32 = (-2i32).wrapping_sub(max_width / 2);
        let max_min: i32 = 2i32.wrapping_add(max_width / 2);
        for width in 0..max_width {
            let mut lmin = min_min;
            while lmin <= max_min {
                let mut rmin = min_min;
                while rmin <= max_min {
                    let r1 = Self::NewRange(this, lmin as f64, lmin.wrapping_add(width) as f64);
                    let r2 = Self::NewRange(this, rmin as f64, rmin.wrapping_add(width) as f64);
                    let expected_type = Self::TypeBinaryOp(this, op, r1, r2);
                    for x1 in lmin..lmin.wrapping_add(width) {
                        for x2 in rmin..rmin.wrapping_add(width) {
                            let result_value = opfun.call(x1 as f64, x2 as f64);
                            let result_type = Type::Constant(
                                result_value,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            );
                            {
                                let mut gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::new_bool_0(Type::Is(
                                        &raw const result_type,
                                        expected_type,
                                    )),
                                    expected_result: true,
                                };
                                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t_1, Message);
                                        rt::temp!(t_4, basic_string<i8>);
                                        rt::temp!(t_3, AssertHelper);
                                        Message::ctor(t_1.p());
                                        let a_2 = t_1.live() as *const Message;
                                        AssertHelper::ctor_string_view(
                                            t_3.p(),
                                            TestPartResult::kNonFatalFailure,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                                                __size_: 47,
                                                _of: std::marker::PhantomData,
                                            },
                                            187,
                                            <basic_string<i8>>::to_string_view({
                                                GetBoolAssertionFailureMessage(
                                                    t_4.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"result_type.Is(expected_type)".as_ptr(),
                                                    c"false".as_ptr(),
                                                    c"true".as_ptr(),
                                                );
                                                t_4.live()
                                            }),
                                        );
                                        AssertHelper::op_assign(t_3.live(), a_2);
                                    }
                                }
                            }
                        }
                    }
                    rmin = rmin.wrapping_add(1);
                }
                lmin = lmin.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn TestBinaryArithOpCloseToZero_plus_f64(
        this: *mut Self,
        op: *const Operator,
        opfun: plus<f64>,
        max_width: i32,
    ) {
        let min_min: i32 = (-2i32).wrapping_sub(max_width / 2);
        let max_min: i32 = 2i32.wrapping_add(max_width / 2);
        for width in 0..max_width {
            let mut lmin = min_min;
            while lmin <= max_min {
                let mut rmin = min_min;
                while rmin <= max_min {
                    let r1 = Self::NewRange(this, lmin as f64, lmin.wrapping_add(width) as f64);
                    let r2 = Self::NewRange(this, rmin as f64, rmin.wrapping_add(width) as f64);
                    let expected_type = Self::TypeBinaryOp(this, op, r1, r2);
                    for x1 in lmin..lmin.wrapping_add(width) {
                        for x2 in rmin..rmin.wrapping_add(width) {
                            let result_value = opfun.call(x1 as f64, x2 as f64);
                            let result_type = Type::Constant(
                                result_value,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            );
                            {
                                let mut gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::new_bool_0(Type::Is(
                                        &raw const result_type,
                                        expected_type,
                                    )),
                                    expected_result: true,
                                };
                                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t_1, Message);
                                        rt::temp!(t_4, basic_string<i8>);
                                        rt::temp!(t_3, AssertHelper);
                                        Message::ctor(t_1.p());
                                        let a_2 = t_1.live() as *const Message;
                                        AssertHelper::ctor_string_view(
                                            t_3.p(),
                                            TestPartResult::kNonFatalFailure,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                                                __size_: 47,
                                                _of: std::marker::PhantomData,
                                            },
                                            187,
                                            <basic_string<i8>>::to_string_view({
                                                GetBoolAssertionFailureMessage(
                                                    t_4.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"result_type.Is(expected_type)".as_ptr(),
                                                    c"false".as_ptr(),
                                                    c"true".as_ptr(),
                                                );
                                                t_4.live()
                                            }),
                                        );
                                        AssertHelper::op_assign(t_3.live(), a_2);
                                    }
                                }
                            }
                        }
                    }
                    rmin = rmin.wrapping_add(1);
                }
                lmin = lmin.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn TestBinaryArithOp_fn(
        this: *mut Self,
        op: *const Operator,
        opfun: Option<unsafe fn(f64, f64) -> f64>,
    ) {
        Self::TestBinaryArithOpCloseToZero_fn(this, op, opfun, 8);
        for _ in 0..100i32 {
            let r1 = Self::RandomRange(this, false);
            let r2 = Self::RandomRange(this, false);
            let expected_type = Self::TypeBinaryOp(this, op, r1, r2);
            for _ in 0..10i32 {
                let x1 = Self::RandomInt(this, Type::AsRange(&raw const r1));
                let x2 = Self::RandomInt(this, Type::AsRange(&raw const r2));
                let result_value: f64 = rt::known(opfun)(x1, x2);
                let result_type = Type::Constant(
                    result_value,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                );
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Type::Is(&raw const result_type, expected_type)),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_4, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_3.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                                    __size_: 47,
                                    _of: std::marker::PhantomData,
                                },
                                207,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"result_type.Is(expected_type)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
            }
        }
        // Test extreme cases.
        let x1: f64 = 1e-308;
        let x2: f64 = -1e-308;
        let r1 = Type::Constant(x1, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone));
        let r2 = Type::Constant(x2, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone));
        let expected_type = Self::TypeBinaryOp(this, op, r1, r2);
        let result_value: f64 = rt::known(opfun)(x1, x2);
        let result_type =
            Type::Constant(result_value, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Type::Is(&raw const result_type, expected_type)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        218,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result_type.Is(expected_type)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn TestBinaryArithOp_minus_f64(this: *mut Self, op: *const Operator, opfun: minus_f64) {
        Self::TestBinaryArithOpCloseToZero_minus_f64(this, op, opfun, 8);
        for _ in 0..100i32 {
            let r1 = Self::RandomRange(this, false);
            let r2 = Self::RandomRange(this, false);
            let expected_type = Self::TypeBinaryOp(this, op, r1, r2);
            for _ in 0..10i32 {
                let x1 = Self::RandomInt(this, Type::AsRange(&raw const r1));
                let x2 = Self::RandomInt(this, Type::AsRange(&raw const r2));
                let result_value = opfun.call(x1, x2);
                let result_type = Type::Constant(
                    result_value,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                );
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Type::Is(&raw const result_type, expected_type)),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_4, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_3.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                                    __size_: 47,
                                    _of: std::marker::PhantomData,
                                },
                                207,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"result_type.Is(expected_type)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
            }
        }
        // Test extreme cases.
        let x1: f64 = 1e-308;
        let x2: f64 = -1e-308;
        let r1 = Type::Constant(x1, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone));
        let r2 = Type::Constant(x2, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone));
        let expected_type = Self::TypeBinaryOp(this, op, r1, r2);
        let result_value = opfun.call(x1, x2);
        let result_type =
            Type::Constant(result_value, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Type::Is(&raw const result_type, expected_type)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        218,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result_type.Is(expected_type)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn TestBinaryArithOp_multiplies_f64(this: *mut Self, op: *const Operator, opfun: multiplies_f64) {
        Self::TestBinaryArithOpCloseToZero_multiplies_f64(this, op, opfun, 8);
        for _ in 0..100i32 {
            let r1 = Self::RandomRange(this, false);
            let r2 = Self::RandomRange(this, false);
            let expected_type = Self::TypeBinaryOp(this, op, r1, r2);
            for _ in 0..10i32 {
                let x1 = Self::RandomInt(this, Type::AsRange(&raw const r1));
                let x2 = Self::RandomInt(this, Type::AsRange(&raw const r2));
                let result_value = opfun.call(x1, x2);
                let result_type = Type::Constant(
                    result_value,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                );
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Type::Is(&raw const result_type, expected_type)),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_4, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_3.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                                    __size_: 47,
                                    _of: std::marker::PhantomData,
                                },
                                207,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"result_type.Is(expected_type)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
            }
        }
        // Test extreme cases.
        let x1: f64 = 1e-308;
        let x2: f64 = -1e-308;
        let r1 = Type::Constant(x1, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone));
        let r2 = Type::Constant(x2, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone));
        let expected_type = Self::TypeBinaryOp(this, op, r1, r2);
        let result_value = opfun.call(x1, x2);
        let result_type =
            Type::Constant(result_value, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Type::Is(&raw const result_type, expected_type)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        218,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result_type.Is(expected_type)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn TestBinaryArithOp_plus_f64(this: *mut Self, op: *const Operator, opfun: plus<f64>) {
        Self::TestBinaryArithOpCloseToZero_plus_f64(this, op, opfun, 8);
        for _ in 0..100i32 {
            let r1 = Self::RandomRange(this, false);
            let r2 = Self::RandomRange(this, false);
            let expected_type = Self::TypeBinaryOp(this, op, r1, r2);
            for _ in 0..10i32 {
                let x1 = Self::RandomInt(this, Type::AsRange(&raw const r1));
                let x2 = Self::RandomInt(this, Type::AsRange(&raw const r2));
                let result_value = opfun.call(x1, x2);
                let result_type = Type::Constant(
                    result_value,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                );
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Type::Is(&raw const result_type, expected_type)),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_4, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_3.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                                    __size_: 47,
                                    _of: std::marker::PhantomData,
                                },
                                207,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"result_type.Is(expected_type)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
            }
        }
        // Test extreme cases.
        let x1: f64 = 1e-308;
        let x2: f64 = -1e-308;
        let r1 = Type::Constant(x1, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone));
        let r2 = Type::Constant(x2, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone));
        let expected_type = Self::TypeBinaryOp(this, op, r1, r2);
        let result_value = opfun.call(x1, x2);
        let result_type =
            Type::Constant(result_value, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Type::Is(&raw const result_type, expected_type)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        218,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result_type.Is(expected_type)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn TestBinaryCompareOp_equal_to_f64(
        this: *mut Self,
        op: *const Operator,
        opfun: __Cr_equal_to_7c429<f64>,
    ) {
        for _ in 0..100i32 {
            let r1 = Self::RandomRange(this, false);
            let r2 = Self::RandomRange(this, false);
            let expected_type = Self::TypeBinaryOp(this, op, r1, r2);
            for _ in 0..10i32 {
                let x1 = Self::RandomInt(this, Type::AsRange(&raw const r1));
                let x2 = Self::RandomInt(this, Type::AsRange(&raw const r2));
                let result_value = opfun.call_f64_ref(x1, x2);
                let result_type = Type::Constant_JSHeapBroker_ptr_ObjectRef_Zone_ptr(
                    GraphTest::broker(this as *mut GraphTest),
                    (if result_value {
                        JSHeapBroker::true_value(GraphTest::broker(this as *mut GraphTest))
                    } else {
                        JSHeapBroker::false_value(GraphTest::broker(this as *mut GraphTest))
                    })
                    .base,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                );
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Type::Is(&raw const result_type, expected_type)),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_4, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_3.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                                    __size_: 47,
                                    _of: std::marker::PhantomData,
                                },
                                235,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"result_type.Is(expected_type)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn TestBinaryCompareOp_greater_f64(this: *mut Self, op: *const Operator, opfun: greater<f64>) {
        for _ in 0..100i32 {
            let r1 = Self::RandomRange(this, false);
            let r2 = Self::RandomRange(this, false);
            let expected_type = Self::TypeBinaryOp(this, op, r1, r2);
            for _ in 0..10i32 {
                let x1 = Self::RandomInt(this, Type::AsRange(&raw const r1));
                let x2 = Self::RandomInt(this, Type::AsRange(&raw const r2));
                let result_value = opfun.call(x1, x2);
                let result_type = Type::Constant_JSHeapBroker_ptr_ObjectRef_Zone_ptr(
                    GraphTest::broker(this as *mut GraphTest),
                    (if result_value {
                        JSHeapBroker::true_value(GraphTest::broker(this as *mut GraphTest))
                    } else {
                        JSHeapBroker::false_value(GraphTest::broker(this as *mut GraphTest))
                    })
                    .base,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                );
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Type::Is(&raw const result_type, expected_type)),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_4, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_3.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                                    __size_: 47,
                                    _of: std::marker::PhantomData,
                                },
                                235,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"result_type.Is(expected_type)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn TestBinaryCompareOp_greater_equal_f64(
        this: *mut Self,
        op: *const Operator,
        opfun: greater_equal_f64,
    ) {
        for _ in 0..100i32 {
            let r1 = Self::RandomRange(this, false);
            let r2 = Self::RandomRange(this, false);
            let expected_type = Self::TypeBinaryOp(this, op, r1, r2);
            for _ in 0..10i32 {
                let x1 = Self::RandomInt(this, Type::AsRange(&raw const r1));
                let x2 = Self::RandomInt(this, Type::AsRange(&raw const r2));
                let result_value = opfun.call(x1, x2);
                let result_type = Type::Constant_JSHeapBroker_ptr_ObjectRef_Zone_ptr(
                    GraphTest::broker(this as *mut GraphTest),
                    (if result_value {
                        JSHeapBroker::true_value(GraphTest::broker(this as *mut GraphTest))
                    } else {
                        JSHeapBroker::false_value(GraphTest::broker(this as *mut GraphTest))
                    })
                    .base,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                );
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Type::Is(&raw const result_type, expected_type)),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_4, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_3.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                                    __size_: 47,
                                    _of: std::marker::PhantomData,
                                },
                                235,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"result_type.Is(expected_type)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn TestBinaryCompareOp_less_f64(this: *mut Self, op: *const Operator, opfun: __Cr_less_755af<f64>) {
        for _ in 0..100i32 {
            let r1 = Self::RandomRange(this, false);
            let r2 = Self::RandomRange(this, false);
            let expected_type = Self::TypeBinaryOp(this, op, r1, r2);
            for _ in 0..10i32 {
                let x1 = Self::RandomInt(this, Type::AsRange(&raw const r1));
                let x2 = Self::RandomInt(this, Type::AsRange(&raw const r2));
                let result_value = opfun.call_f64_ref(x1, x2);
                let result_type = Type::Constant_JSHeapBroker_ptr_ObjectRef_Zone_ptr(
                    GraphTest::broker(this as *mut GraphTest),
                    (if result_value {
                        JSHeapBroker::true_value(GraphTest::broker(this as *mut GraphTest))
                    } else {
                        JSHeapBroker::false_value(GraphTest::broker(this as *mut GraphTest))
                    })
                    .base,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                );
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Type::Is(&raw const result_type, expected_type)),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_4, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_3.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                                    __size_: 47,
                                    _of: std::marker::PhantomData,
                                },
                                235,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"result_type.Is(expected_type)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn TestBinaryCompareOp_less_equal_f64(this: *mut Self, op: *const Operator, opfun: less_equal_f64) {
        for _ in 0..100i32 {
            let r1 = Self::RandomRange(this, false);
            let r2 = Self::RandomRange(this, false);
            let expected_type = Self::TypeBinaryOp(this, op, r1, r2);
            for _ in 0..10i32 {
                let x1 = Self::RandomInt(this, Type::AsRange(&raw const r1));
                let x2 = Self::RandomInt(this, Type::AsRange(&raw const r2));
                let result_value = opfun.call(x1, x2);
                let result_type = Type::Constant_JSHeapBroker_ptr_ObjectRef_Zone_ptr(
                    GraphTest::broker(this as *mut GraphTest),
                    (if result_value {
                        JSHeapBroker::true_value(GraphTest::broker(this as *mut GraphTest))
                    } else {
                        JSHeapBroker::false_value(GraphTest::broker(this as *mut GraphTest))
                    })
                    .base,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                );
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Type::Is(&raw const result_type, expected_type)),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_4, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_3.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                                    __size_: 47,
                                    _of: std::marker::PhantomData,
                                },
                                235,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"result_type.Is(expected_type)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn TestBinaryBitOp_fn(this: *mut Self, op: *const Operator, opfun: Option<unsafe fn(i32, i32) -> i32>) {
        for _ in 0..100i32 {
            let r1 = Self::RandomRange(this, true);
            let r2 = Self::RandomRange(this, true);
            let expected_type = Self::TypeBinaryOp(this, op, r1, r2);
            for _ in 0..10i32 {
                let x1: i32 = rt::f64_to_i32(Self::RandomInt(this, Type::AsRange(&raw const r1)));
                let x2: i32 = rt::f64_to_i32(Self::RandomInt(this, Type::AsRange(&raw const r2)));
                let result_value = rt::known(opfun)(x1, x2) as f64;
                let result_type = Type::Constant(
                    result_value,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                );
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Type::Is(&raw const result_type, expected_type)),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_4, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_3.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                                    __size_: 47,
                                    _of: std::marker::PhantomData,
                                },
                                251,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"result_type.Is(expected_type)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn TestUnaryMonotonicity(
        this: *mut Self,
        typer: *mut __Cr_function_8eaa9<*mut Type, Type>,
        upper1: Type,
    ) {
        let type1 = Type::Intersect(
            Types::Fuzz(&raw mut (*this).types_, 4),
            upper1,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let type_ = __Cr_function_8eaa9::<*mut Type, Type>::__Cr_call_T_const_bc355(typer, type1);
        let subtype1 = Self::RandomSubtype(this, type1);
        let subtype = __Cr_function_8eaa9::<*mut Type, Type>::__Cr_call_T_const_bc355(typer, subtype1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Type::Is(&raw const subtype, type_)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        267,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtype.Is(type)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn TestBinaryMonotonicity(
        this: *mut Self,
        typer: *mut __Cr_function_fn_e82cf,
        upper1: Type,
        upper2: Type,
    ) {
        let type1 = Type::Intersect(
            Types::Fuzz(&raw mut (*this).types_, 4),
            upper1,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let type2 = Type::Intersect(
            Types::Fuzz(&raw mut (*this).types_, 4),
            upper2,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let type_ = __Cr_function_fn_e82cf::__Cr_call_T_T_const_9d2b7(typer, type1, type2);
        let subtype1 = Self::RandomSubtype(this, type1);
        let subtype2 = Self::RandomSubtype(this, type2);
        let subtype = __Cr_function_fn_e82cf::__Cr_call_T_T_const_9d2b7(typer, subtype1, subtype2);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Type::Is(&raw const subtype, type_)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        282,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtype.Is(type)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn TestUnaryMonotonicity_Operator_ptr(this: *mut Self, mut op: *const Operator, upper1: Type) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_9fc7e(
            typer,
            TyperTest_TestUnaryMonotonicity_Lambda { this_: this, op: &raw mut op },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).kRepetitions {
            Self::TestUnaryMonotonicity(
                this,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                upper1,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TestUnaryMonotonicity_Lambda {
    pub this_: *mut TyperTest,
    pub op: *mut *const Operator,
}

impl TyperTest_TestUnaryMonotonicity_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        TyperTest::TypeUnaryOp((*this).this_, *(*this).op, type1)
    }
}

impl TyperTest {
    #[inline]
    pub unsafe fn TestBinaryMonotonicity_Operator_ptr(
        this: *mut Self,
        mut op: *const Operator,
        upper1: Type,
        upper2: Type,
    ) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_12fb2(
            typer,
            TyperTest_TestBinaryMonotonicity_Lambda { this_: this, op: &raw mut op },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).kRepetitions {
            Self::TestBinaryMonotonicity(
                this,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                upper1,
                upper2,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TestBinaryMonotonicity_Lambda {
    pub this_: *mut TyperTest,
    pub op: *mut *const Operator,
}

impl TyperTest_TestBinaryMonotonicity_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        TyperTest::TypeBinaryOp((*this).this_, *(*this).op, type1, type2)
    }
}

pub unsafe fn shift_left(x: i32, y: i32) -> i32 { (x as u32).wrapping_shl((y & 0x1F) as u32) as i32 }

pub unsafe fn shift_right(x: i32, y: i32) -> i32 { x.wrapping_shr((y & 0x1F) as u32) }

pub unsafe fn bit_or(x: i32, y: i32) -> i32 { x | y }

pub unsafe fn bit_and(x: i32, y: i32) -> i32 { x & y }

pub unsafe fn bit_xor(x: i32, y: i32) -> i32 { x ^ y }

pub unsafe fn divide_double_double(x: f64, y: f64) -> f64 { Divide_f64(x, y) }

pub unsafe fn modulo_double_double(x: f64, y: f64) -> f64 { Modulo(x, y) }

pub unsafe fn FeedbackSourceWithOneBinarySlot(R: *mut TyperTest) -> FeedbackSource {
    rt::local!(v_1, FeedbackSource);
    FeedbackSource::ctor_Handle_FeedbackVector(
        v_1,
        FeedbackVector::NewWithOneBinarySlotForTesting(
            TestWithNativeContextAndZone::zone(R as *mut TestWithNativeContextAndZone),
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                R as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
        ),
        FeedbackSlot::new_i32(0),
    );
    *v_1
}

// ------------------------------------------------------------------------------
// Soundness
//   For simplicity, we currently only test soundness on expression operators
//   that have a direct equivalent in C++.  Also, testing is currently limited
//   to ranges as input types.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSAdd_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSAdd_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_TypeJSAdd_Test),
    pub delete: unsafe fn(*mut TyperTest_TypeJSAdd_Test),
    pub SetUp: unsafe fn(*mut TyperTest_TypeJSAdd_Test),
    pub TearDown: unsafe fn(*mut TyperTest_TypeJSAdd_Test),
    pub TestBody: unsafe fn(*mut TyperTest_TypeJSAdd_Test),
    pub Setup: unsafe fn(*mut TyperTest_TypeJSAdd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_TypeJSAdd_Test_VTABLE: rt::Const<(rt::VTable<TyperTest_TypeJSAdd_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTest_TypeJSAdd_Test_vtable {
            destroy: TyperTest_TypeJSAdd_Test::dtor,
            delete: |p0| unsafe {
                TyperTest_TypeJSAdd_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TyperTest_TypeJSAdd_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TyperTest_TypeJSAdd_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryArithOp_plus_f64(
            this as *mut TyperTest,
            JSOperatorBuilder::Add(
                &raw mut (*this).base.javascript_,
                &FeedbackSourceWithOneBinarySlot(this as *mut TyperTest),
            ),
            rt::zeroed!(plus<f64>),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) = &raw const TyperTest_TypeJSAdd_Test_VTABLE.0.0.slots as *const rt::Table;
        // ------------------------------------------------------------------------------
        // Soundness
        //   For simplicity, we currently only test soundness on expression operators
        //   that have a direct equivalent in C++.  Also, testing is currently limited
        //   to ranges as input types.
    }
}

pub static TyperTest_TypeJSAdd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_TypeJSAdd_Test_test_info_() {
    *TyperTest_TypeJSAdd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9ae7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TypeJSAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                331,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                331,
            ),
            unique_ptr_9ae7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_TypeJSAdd_Test>>(TestFactoryImpl::<
                    TyperTest_TypeJSAdd_Test,
                >::internal_new_9f453(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_TypeJSAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSSubtract_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSSubtract_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_TypeJSSubtract_Test),
    pub delete: unsafe fn(*mut TyperTest_TypeJSSubtract_Test),
    pub SetUp: unsafe fn(*mut TyperTest_TypeJSSubtract_Test),
    pub TearDown: unsafe fn(*mut TyperTest_TypeJSSubtract_Test),
    pub TestBody: unsafe fn(*mut TyperTest_TypeJSSubtract_Test),
    pub Setup: unsafe fn(*mut TyperTest_TypeJSSubtract_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_TypeJSSubtract_Test_VTABLE: rt::Const<(rt::VTable<TyperTest_TypeJSSubtract_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTest_TypeJSSubtract_Test_vtable {
            destroy: TyperTest_TypeJSSubtract_Test::dtor,
            delete: |p0| unsafe {
                TyperTest_TypeJSSubtract_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TyperTest_TypeJSSubtract_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TyperTest_TypeJSSubtract_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryArithOp_minus_f64(
            this as *mut TyperTest,
            JSOperatorBuilder::Subtract(
                &raw mut (*this).base.javascript_,
                &FeedbackSourceWithOneBinarySlot(this as *mut TyperTest),
            ),
            rt::zeroed!(minus_f64),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_TypeJSSubtract_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_TypeJSSubtract_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_TypeJSSubtract_Test_test_info_() {
    *TyperTest_TypeJSSubtract_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_cc01_ccc01);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TypeJSSubtract".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                336,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                336,
            ),
            __Cr_unique_ptr_cc01_ccc01::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_TypeJSSubtract_Test>>(TestFactoryImpl::<
                    TyperTest_TypeJSSubtract_Test,
                >::internal_new_7615a(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_TypeJSSubtract_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSMultiply_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSMultiply_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_TypeJSMultiply_Test),
    pub delete: unsafe fn(*mut TyperTest_TypeJSMultiply_Test),
    pub SetUp: unsafe fn(*mut TyperTest_TypeJSMultiply_Test),
    pub TearDown: unsafe fn(*mut TyperTest_TypeJSMultiply_Test),
    pub TestBody: unsafe fn(*mut TyperTest_TypeJSMultiply_Test),
    pub Setup: unsafe fn(*mut TyperTest_TypeJSMultiply_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_TypeJSMultiply_Test_VTABLE: rt::Const<(rt::VTable<TyperTest_TypeJSMultiply_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTest_TypeJSMultiply_Test_vtable {
            destroy: TyperTest_TypeJSMultiply_Test::dtor,
            delete: |p0| unsafe {
                TyperTest_TypeJSMultiply_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TyperTest_TypeJSMultiply_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TyperTest_TypeJSMultiply_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryArithOp_multiplies_f64(
            this as *mut TyperTest,
            JSOperatorBuilder::Multiply(
                &raw mut (*this).base.javascript_,
                &FeedbackSourceWithOneBinarySlot(this as *mut TyperTest),
            ),
            rt::zeroed!(multiplies_f64),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_TypeJSMultiply_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_TypeJSMultiply_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_TypeJSMultiply_Test_test_info_() {
    *TyperTest_TypeJSMultiply_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a53b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TypeJSMultiply".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                341,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                341,
            ),
            unique_ptr_a53b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_TypeJSMultiply_Test>>(TestFactoryImpl::<
                    TyperTest_TypeJSMultiply_Test,
                >::internal_new_1f2a4(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_TypeJSMultiply_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSDivide_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSDivide_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_TypeJSDivide_Test),
    pub delete: unsafe fn(*mut TyperTest_TypeJSDivide_Test),
    pub SetUp: unsafe fn(*mut TyperTest_TypeJSDivide_Test),
    pub TearDown: unsafe fn(*mut TyperTest_TypeJSDivide_Test),
    pub TestBody: unsafe fn(*mut TyperTest_TypeJSDivide_Test),
    pub Setup: unsafe fn(*mut TyperTest_TypeJSDivide_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_TypeJSDivide_Test_VTABLE: rt::Const<(rt::VTable<TyperTest_TypeJSDivide_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTest_TypeJSDivide_Test_vtable {
            destroy: TyperTest_TypeJSDivide_Test::dtor,
            delete: |p0| unsafe {
                TyperTest_TypeJSDivide_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TyperTest_TypeJSDivide_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TyperTest_TypeJSDivide_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryArithOp_fn(
            this as *mut TyperTest,
            JSOperatorBuilder::Divide(
                &raw mut (*this).base.javascript_,
                &FeedbackSourceWithOneBinarySlot(this as *mut TyperTest),
            ),
            Some(divide_double_double),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) = &raw const TyperTest_TypeJSDivide_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_TypeJSDivide_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_TypeJSDivide_Test_test_info_() {
    *TyperTest_TypeJSDivide_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2236);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TypeJSDivide".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                346,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                346,
            ),
            unique_ptr_2236::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_TypeJSDivide_Test>>(TestFactoryImpl::<
                    TyperTest_TypeJSDivide_Test,
                >::internal_new_daac9(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_TypeJSDivide_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSModulus_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSModulus_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_TypeJSModulus_Test),
    pub delete: unsafe fn(*mut TyperTest_TypeJSModulus_Test),
    pub SetUp: unsafe fn(*mut TyperTest_TypeJSModulus_Test),
    pub TearDown: unsafe fn(*mut TyperTest_TypeJSModulus_Test),
    pub TestBody: unsafe fn(*mut TyperTest_TypeJSModulus_Test),
    pub Setup: unsafe fn(*mut TyperTest_TypeJSModulus_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_TypeJSModulus_Test_VTABLE: rt::Const<(rt::VTable<TyperTest_TypeJSModulus_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTest_TypeJSModulus_Test_vtable {
            destroy: TyperTest_TypeJSModulus_Test::dtor,
            delete: |p0| unsafe {
                TyperTest_TypeJSModulus_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TyperTest_TypeJSModulus_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TyperTest_TypeJSModulus_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryArithOp_fn(
            this as *mut TyperTest,
            JSOperatorBuilder::Modulus(
                &raw mut (*this).base.javascript_,
                &FeedbackSourceWithOneBinarySlot(this as *mut TyperTest),
            ),
            Some(modulo_double_double),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) = &raw const TyperTest_TypeJSModulus_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_TypeJSModulus_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_TypeJSModulus_Test_test_info_() {
    *TyperTest_TypeJSModulus_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9086);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TypeJSModulus".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                351,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                351,
            ),
            unique_ptr_9086::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_TypeJSModulus_Test>>(TestFactoryImpl::<
                    TyperTest_TypeJSModulus_Test,
                >::internal_new_9064e(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_TypeJSModulus_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSBitwiseOr_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSBitwiseOr_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_TypeJSBitwiseOr_Test),
    pub delete: unsafe fn(*mut TyperTest_TypeJSBitwiseOr_Test),
    pub SetUp: unsafe fn(*mut TyperTest_TypeJSBitwiseOr_Test),
    pub TearDown: unsafe fn(*mut TyperTest_TypeJSBitwiseOr_Test),
    pub TestBody: unsafe fn(*mut TyperTest_TypeJSBitwiseOr_Test),
    pub Setup: unsafe fn(*mut TyperTest_TypeJSBitwiseOr_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_TypeJSBitwiseOr_Test_VTABLE: rt::Const<(rt::VTable<TyperTest_TypeJSBitwiseOr_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTest_TypeJSBitwiseOr_Test_vtable {
            destroy: TyperTest_TypeJSBitwiseOr_Test::dtor,
            delete: |p0| unsafe {
                TyperTest_TypeJSBitwiseOr_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TyperTest_TypeJSBitwiseOr_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TyperTest_TypeJSBitwiseOr_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryBitOp_fn(
            this as *mut TyperTest,
            JSOperatorBuilder::BitwiseOr(
                &raw mut (*this).base.javascript_,
                &FeedbackSourceWithOneBinarySlot(this as *mut TyperTest),
            ),
            Some(bit_or),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_TypeJSBitwiseOr_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_TypeJSBitwiseOr_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_TypeJSBitwiseOr_Test_test_info_() {
    *TyperTest_TypeJSBitwiseOr_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aedd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TypeJSBitwiseOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                356,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                356,
            ),
            unique_ptr_aedd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_TypeJSBitwiseOr_Test>>(TestFactoryImpl::<
                    TyperTest_TypeJSBitwiseOr_Test,
                >::internal_new_3744a(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_TypeJSBitwiseOr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSBitwiseAnd_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSBitwiseAnd_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_TypeJSBitwiseAnd_Test),
    pub delete: unsafe fn(*mut TyperTest_TypeJSBitwiseAnd_Test),
    pub SetUp: unsafe fn(*mut TyperTest_TypeJSBitwiseAnd_Test),
    pub TearDown: unsafe fn(*mut TyperTest_TypeJSBitwiseAnd_Test),
    pub TestBody: unsafe fn(*mut TyperTest_TypeJSBitwiseAnd_Test),
    pub Setup: unsafe fn(*mut TyperTest_TypeJSBitwiseAnd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_TypeJSBitwiseAnd_Test_VTABLE: rt::Const<(rt::VTable<TyperTest_TypeJSBitwiseAnd_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTest_TypeJSBitwiseAnd_Test_vtable {
            destroy: TyperTest_TypeJSBitwiseAnd_Test::dtor,
            delete: |p0| unsafe {
                TyperTest_TypeJSBitwiseAnd_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TyperTest_TypeJSBitwiseAnd_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TyperTest_TypeJSBitwiseAnd_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryBitOp_fn(
            this as *mut TyperTest,
            JSOperatorBuilder::BitwiseAnd(
                &raw mut (*this).base.javascript_,
                &FeedbackSourceWithOneBinarySlot(this as *mut TyperTest),
            ),
            Some(bit_and),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_TypeJSBitwiseAnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_TypeJSBitwiseAnd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_TypeJSBitwiseAnd_Test_test_info_() {
    *TyperTest_TypeJSBitwiseAnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5ba4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TypeJSBitwiseAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                361,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                361,
            ),
            unique_ptr_5ba4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_TypeJSBitwiseAnd_Test>>(TestFactoryImpl::<
                    TyperTest_TypeJSBitwiseAnd_Test,
                >::internal_new_7d41b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_TypeJSBitwiseAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSBitwiseXor_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSBitwiseXor_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_TypeJSBitwiseXor_Test),
    pub delete: unsafe fn(*mut TyperTest_TypeJSBitwiseXor_Test),
    pub SetUp: unsafe fn(*mut TyperTest_TypeJSBitwiseXor_Test),
    pub TearDown: unsafe fn(*mut TyperTest_TypeJSBitwiseXor_Test),
    pub TestBody: unsafe fn(*mut TyperTest_TypeJSBitwiseXor_Test),
    pub Setup: unsafe fn(*mut TyperTest_TypeJSBitwiseXor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_TypeJSBitwiseXor_Test_VTABLE: rt::Const<(rt::VTable<TyperTest_TypeJSBitwiseXor_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTest_TypeJSBitwiseXor_Test_vtable {
            destroy: TyperTest_TypeJSBitwiseXor_Test::dtor,
            delete: |p0| unsafe {
                TyperTest_TypeJSBitwiseXor_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TyperTest_TypeJSBitwiseXor_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TyperTest_TypeJSBitwiseXor_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryBitOp_fn(
            this as *mut TyperTest,
            JSOperatorBuilder::BitwiseXor(
                &raw mut (*this).base.javascript_,
                &FeedbackSourceWithOneBinarySlot(this as *mut TyperTest),
            ),
            Some(bit_xor),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_TypeJSBitwiseXor_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_TypeJSBitwiseXor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_TypeJSBitwiseXor_Test_test_info_() {
    *TyperTest_TypeJSBitwiseXor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_79f5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TypeJSBitwiseXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                366,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                366,
            ),
            unique_ptr_79f5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_TypeJSBitwiseXor_Test>>(TestFactoryImpl::<
                    TyperTest_TypeJSBitwiseXor_Test,
                >::internal_new_39f1b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_TypeJSBitwiseXor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSShiftLeft_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSShiftLeft_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_TypeJSShiftLeft_Test),
    pub delete: unsafe fn(*mut TyperTest_TypeJSShiftLeft_Test),
    pub SetUp: unsafe fn(*mut TyperTest_TypeJSShiftLeft_Test),
    pub TearDown: unsafe fn(*mut TyperTest_TypeJSShiftLeft_Test),
    pub TestBody: unsafe fn(*mut TyperTest_TypeJSShiftLeft_Test),
    pub Setup: unsafe fn(*mut TyperTest_TypeJSShiftLeft_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_TypeJSShiftLeft_Test_VTABLE: rt::Const<(rt::VTable<TyperTest_TypeJSShiftLeft_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTest_TypeJSShiftLeft_Test_vtable {
            destroy: TyperTest_TypeJSShiftLeft_Test::dtor,
            delete: |p0| unsafe {
                TyperTest_TypeJSShiftLeft_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TyperTest_TypeJSShiftLeft_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TyperTest_TypeJSShiftLeft_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryBitOp_fn(
            this as *mut TyperTest,
            JSOperatorBuilder::ShiftLeft(
                &raw mut (*this).base.javascript_,
                &FeedbackSourceWithOneBinarySlot(this as *mut TyperTest),
            ),
            Some(shift_left),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_TypeJSShiftLeft_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_TypeJSShiftLeft_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_TypeJSShiftLeft_Test_test_info_() {
    *TyperTest_TypeJSShiftLeft_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b741);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TypeJSShiftLeft".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                371,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                371,
            ),
            unique_ptr_b741::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_TypeJSShiftLeft_Test>>(TestFactoryImpl::<
                    TyperTest_TypeJSShiftLeft_Test,
                >::internal_new_24dc7(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_TypeJSShiftLeft_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSShiftRight_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSShiftRight_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_TypeJSShiftRight_Test),
    pub delete: unsafe fn(*mut TyperTest_TypeJSShiftRight_Test),
    pub SetUp: unsafe fn(*mut TyperTest_TypeJSShiftRight_Test),
    pub TearDown: unsafe fn(*mut TyperTest_TypeJSShiftRight_Test),
    pub TestBody: unsafe fn(*mut TyperTest_TypeJSShiftRight_Test),
    pub Setup: unsafe fn(*mut TyperTest_TypeJSShiftRight_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_TypeJSShiftRight_Test_VTABLE: rt::Const<(rt::VTable<TyperTest_TypeJSShiftRight_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTest_TypeJSShiftRight_Test_vtable {
            destroy: TyperTest_TypeJSShiftRight_Test::dtor,
            delete: |p0| unsafe {
                TyperTest_TypeJSShiftRight_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TyperTest_TypeJSShiftRight_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TyperTest_TypeJSShiftRight_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryBitOp_fn(
            this as *mut TyperTest,
            JSOperatorBuilder::ShiftRight(
                &raw mut (*this).base.javascript_,
                &FeedbackSourceWithOneBinarySlot(this as *mut TyperTest),
            ),
            Some(shift_right),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_TypeJSShiftRight_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_TypeJSShiftRight_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_TypeJSShiftRight_Test_test_info_() {
    *TyperTest_TypeJSShiftRight_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ee4f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TypeJSShiftRight".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                376,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                376,
            ),
            unique_ptr_ee4f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_TypeJSShiftRight_Test>>(TestFactoryImpl::<
                    TyperTest_TypeJSShiftRight_Test,
                >::internal_new_1d13d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_TypeJSShiftRight_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSLessThan_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSLessThan_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_TypeJSLessThan_Test),
    pub delete: unsafe fn(*mut TyperTest_TypeJSLessThan_Test),
    pub SetUp: unsafe fn(*mut TyperTest_TypeJSLessThan_Test),
    pub TearDown: unsafe fn(*mut TyperTest_TypeJSLessThan_Test),
    pub TestBody: unsafe fn(*mut TyperTest_TypeJSLessThan_Test),
    pub Setup: unsafe fn(*mut TyperTest_TypeJSLessThan_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_TypeJSLessThan_Test_VTABLE: rt::Const<(rt::VTable<TyperTest_TypeJSLessThan_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTest_TypeJSLessThan_Test_vtable {
            destroy: TyperTest_TypeJSLessThan_Test::dtor,
            delete: |p0| unsafe {
                TyperTest_TypeJSLessThan_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TyperTest_TypeJSLessThan_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TyperTest_TypeJSLessThan_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryCompareOp_less_f64(
            this as *mut TyperTest,
            JSOperatorBuilder::LessThan(&raw mut (*this).base.javascript_, compare_operation_hint::kNone),
            rt::zeroed!(__Cr_less_755af<f64>),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_TypeJSLessThan_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_TypeJSLessThan_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_TypeJSLessThan_Test_test_info_() {
    *TyperTest_TypeJSLessThan_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8f55);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TypeJSLessThan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                381,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                381,
            ),
            unique_ptr_8f55::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_TypeJSLessThan_Test>>(TestFactoryImpl::<
                    TyperTest_TypeJSLessThan_Test,
                >::internal_new_fe82d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_TypeJSLessThan_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeNumberLessThan_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeNumberLessThan_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_TypeNumberLessThan_Test),
    pub delete: unsafe fn(*mut TyperTest_TypeNumberLessThan_Test),
    pub SetUp: unsafe fn(*mut TyperTest_TypeNumberLessThan_Test),
    pub TearDown: unsafe fn(*mut TyperTest_TypeNumberLessThan_Test),
    pub TestBody: unsafe fn(*mut TyperTest_TypeNumberLessThan_Test),
    pub Setup: unsafe fn(*mut TyperTest_TypeNumberLessThan_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_TypeNumberLessThan_Test_VTABLE: rt::Const<
    (rt::VTable<TyperTest_TypeNumberLessThan_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_TypeNumberLessThan_Test_vtable {
        destroy: TyperTest_TypeNumberLessThan_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_TypeNumberLessThan_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_TypeNumberLessThan_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_TypeNumberLessThan_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryCompareOp_less_f64(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::NumberLessThan(&raw mut (*this).base.simplified_),
            rt::zeroed!(__Cr_less_755af<f64>),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_TypeNumberLessThan_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_TypeNumberLessThan_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_TypeNumberLessThan_Test_test_info_() {
    *TyperTest_TypeNumberLessThan_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a4fc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TypeNumberLessThan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                386,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                386,
            ),
            unique_ptr_a4fc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_TypeNumberLessThan_Test>>(TestFactoryImpl::<
                    TyperTest_TypeNumberLessThan_Test,
                >::internal_new_f2df1(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_TypeNumberLessThan_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeSpeculativeNumberLessThan_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeSpeculativeNumberLessThan_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_TypeSpeculativeNumberLessThan_Test),
    pub delete: unsafe fn(*mut TyperTest_TypeSpeculativeNumberLessThan_Test),
    pub SetUp: unsafe fn(*mut TyperTest_TypeSpeculativeNumberLessThan_Test),
    pub TearDown: unsafe fn(*mut TyperTest_TypeSpeculativeNumberLessThan_Test),
    pub TestBody: unsafe fn(*mut TyperTest_TypeSpeculativeNumberLessThan_Test),
    pub Setup: unsafe fn(*mut TyperTest_TypeSpeculativeNumberLessThan_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_TypeSpeculativeNumberLessThan_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_TypeSpeculativeNumberLessThan_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_TypeSpeculativeNumberLessThan_Test_vtable {
        destroy: TyperTest_TypeSpeculativeNumberLessThan_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_TypeSpeculativeNumberLessThan_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_TypeSpeculativeNumberLessThan_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_TypeSpeculativeNumberLessThan_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryCompareOp_less_f64(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::SpeculativeNumberLessThan(
                &raw mut (*this).base.simplified_,
                number_operation_hint::kNumberOrOddball,
            ),
            rt::zeroed!(__Cr_less_755af<f64>),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_TypeSpeculativeNumberLessThan_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_TypeSpeculativeNumberLessThan_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_TypeSpeculativeNumberLessThan_Test_test_info_() {
    *TyperTest_TypeSpeculativeNumberLessThan_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ab71);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TypeSpeculativeNumberLessThan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                390,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                390,
            ),
            unique_ptr_ab71::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_TypeSpeculativeNumberLessThan_Test>>(
                    TestFactoryImpl::<TyperTest_TypeSpeculativeNumberLessThan_Test>::internal_new_47643(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_TypeSpeculativeNumberLessThan_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSLessThanOrEqual_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSLessThanOrEqual_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_TypeJSLessThanOrEqual_Test),
    pub delete: unsafe fn(*mut TyperTest_TypeJSLessThanOrEqual_Test),
    pub SetUp: unsafe fn(*mut TyperTest_TypeJSLessThanOrEqual_Test),
    pub TearDown: unsafe fn(*mut TyperTest_TypeJSLessThanOrEqual_Test),
    pub TestBody: unsafe fn(*mut TyperTest_TypeJSLessThanOrEqual_Test),
    pub Setup: unsafe fn(*mut TyperTest_TypeJSLessThanOrEqual_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_TypeJSLessThanOrEqual_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_TypeJSLessThanOrEqual_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_TypeJSLessThanOrEqual_Test_vtable {
        destroy: TyperTest_TypeJSLessThanOrEqual_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_TypeJSLessThanOrEqual_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_TypeJSLessThanOrEqual_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_TypeJSLessThanOrEqual_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryCompareOp_less_equal_f64(
            this as *mut TyperTest,
            JSOperatorBuilder::LessThanOrEqual(&raw mut (*this).base.javascript_, compare_operation_hint::kNone),
            rt::zeroed!(less_equal_f64),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_TypeJSLessThanOrEqual_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_TypeJSLessThanOrEqual_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_TypeJSLessThanOrEqual_Test_test_info_() {
    *TyperTest_TypeJSLessThanOrEqual_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_28ee_528ee);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TypeJSLessThanOrEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                396,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                396,
            ),
            __Cr_unique_ptr_28ee_528ee::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<TyperTest_TypeJSLessThanOrEqual_Test>>(TestFactoryImpl::<
                        TyperTest_TypeJSLessThanOrEqual_Test,
                    >::internal_new_701cb(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_TypeJSLessThanOrEqual_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeNumberLessThanOrEqual_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeNumberLessThanOrEqual_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_TypeNumberLessThanOrEqual_Test),
    pub delete: unsafe fn(*mut TyperTest_TypeNumberLessThanOrEqual_Test),
    pub SetUp: unsafe fn(*mut TyperTest_TypeNumberLessThanOrEqual_Test),
    pub TearDown: unsafe fn(*mut TyperTest_TypeNumberLessThanOrEqual_Test),
    pub TestBody: unsafe fn(*mut TyperTest_TypeNumberLessThanOrEqual_Test),
    pub Setup: unsafe fn(*mut TyperTest_TypeNumberLessThanOrEqual_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_TypeNumberLessThanOrEqual_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_TypeNumberLessThanOrEqual_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_TypeNumberLessThanOrEqual_Test_vtable {
        destroy: TyperTest_TypeNumberLessThanOrEqual_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_TypeNumberLessThanOrEqual_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_TypeNumberLessThanOrEqual_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_TypeNumberLessThanOrEqual_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryCompareOp_less_equal_f64(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::NumberLessThanOrEqual(&raw mut (*this).base.simplified_),
            rt::zeroed!(less_equal_f64),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_TypeNumberLessThanOrEqual_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_TypeNumberLessThanOrEqual_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_TypeNumberLessThanOrEqual_Test_test_info_() {
    *TyperTest_TypeNumberLessThanOrEqual_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_a941);
            <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TypeNumberLessThanOrEqual".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_TyperTest(),
                SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    401,
                ),
                SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    401,
                ),
                unique_ptr_a941::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_TypeNumberLessThanOrEqual_Test>>(
                        TestFactoryImpl::<TyperTest_TypeNumberLessThanOrEqual_Test>::internal_new_70e88(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TyperTest_TypeNumberLessThanOrEqual_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeSpeculativeNumberLessThanOrEqual_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeSpeculativeNumberLessThanOrEqual_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_TypeSpeculativeNumberLessThanOrEqual_Test),
    pub delete: unsafe fn(*mut TyperTest_TypeSpeculativeNumberLessThanOrEqual_Test),
    pub SetUp: unsafe fn(*mut TyperTest_TypeSpeculativeNumberLessThanOrEqual_Test),
    pub TearDown: unsafe fn(*mut TyperTest_TypeSpeculativeNumberLessThanOrEqual_Test),
    pub TestBody: unsafe fn(*mut TyperTest_TypeSpeculativeNumberLessThanOrEqual_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_TypeSpeculativeNumberLessThanOrEqual_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_TypeSpeculativeNumberLessThanOrEqual_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_TypeSpeculativeNumberLessThanOrEqual_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_TypeSpeculativeNumberLessThanOrEqual_Test_vtable {
        destroy: TyperTest_TypeSpeculativeNumberLessThanOrEqual_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_TypeSpeculativeNumberLessThanOrEqual_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_TypeSpeculativeNumberLessThanOrEqual_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_TypeSpeculativeNumberLessThanOrEqual_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryCompareOp_less_equal_f64(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::SpeculativeNumberLessThanOrEqual(
                &raw mut (*this).base.simplified_,
                number_operation_hint::kNumberOrOddball,
            ),
            rt::zeroed!(less_equal_f64),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_TypeSpeculativeNumberLessThanOrEqual_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_TypeSpeculativeNumberLessThanOrEqual_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_TypeSpeculativeNumberLessThanOrEqual_Test_test_info_() {
    *TyperTest_TypeSpeculativeNumberLessThanOrEqual_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cbf8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TypeSpeculativeNumberLessThanOrEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                406,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                406,
            ),
            unique_ptr_cbf8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_TypeSpeculativeNumberLessThanOrEqual_Test>>(
                    TestFactoryImpl::<TyperTest_TypeSpeculativeNumberLessThanOrEqual_Test>::internal_new_ea061(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_TypeSpeculativeNumberLessThanOrEqual_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSGreaterThan_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSGreaterThan_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_TypeJSGreaterThan_Test),
    pub delete: unsafe fn(*mut TyperTest_TypeJSGreaterThan_Test),
    pub SetUp: unsafe fn(*mut TyperTest_TypeJSGreaterThan_Test),
    pub TearDown: unsafe fn(*mut TyperTest_TypeJSGreaterThan_Test),
    pub TestBody: unsafe fn(*mut TyperTest_TypeJSGreaterThan_Test),
    pub Setup: unsafe fn(*mut TyperTest_TypeJSGreaterThan_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_TypeJSGreaterThan_Test_VTABLE: rt::Const<(rt::VTable<TyperTest_TypeJSGreaterThan_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTest_TypeJSGreaterThan_Test_vtable {
            destroy: TyperTest_TypeJSGreaterThan_Test::dtor,
            delete: |p0| unsafe {
                TyperTest_TypeJSGreaterThan_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TyperTest_TypeJSGreaterThan_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TyperTest_TypeJSGreaterThan_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryCompareOp_greater_f64(
            this as *mut TyperTest,
            JSOperatorBuilder::GreaterThan(&raw mut (*this).base.javascript_, compare_operation_hint::kNone),
            rt::zeroed!(greater<f64>),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_TypeJSGreaterThan_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_TypeJSGreaterThan_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_TypeJSGreaterThan_Test_test_info_() {
    *TyperTest_TypeJSGreaterThan_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7c7d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TypeJSGreaterThan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                412,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                412,
            ),
            unique_ptr_7c7d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_TypeJSGreaterThan_Test>>(TestFactoryImpl::<
                    TyperTest_TypeJSGreaterThan_Test,
                >::internal_new_a1daf(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_TypeJSGreaterThan_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSGreaterThanOrEqual_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSGreaterThanOrEqual_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_TypeJSGreaterThanOrEqual_Test),
    pub delete: unsafe fn(*mut TyperTest_TypeJSGreaterThanOrEqual_Test),
    pub SetUp: unsafe fn(*mut TyperTest_TypeJSGreaterThanOrEqual_Test),
    pub TearDown: unsafe fn(*mut TyperTest_TypeJSGreaterThanOrEqual_Test),
    pub TestBody: unsafe fn(*mut TyperTest_TypeJSGreaterThanOrEqual_Test),
    pub Setup: unsafe fn(*mut TyperTest_TypeJSGreaterThanOrEqual_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_TypeJSGreaterThanOrEqual_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_TypeJSGreaterThanOrEqual_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_TypeJSGreaterThanOrEqual_Test_vtable {
        destroy: TyperTest_TypeJSGreaterThanOrEqual_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_TypeJSGreaterThanOrEqual_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_TypeJSGreaterThanOrEqual_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_TypeJSGreaterThanOrEqual_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryCompareOp_greater_equal_f64(
            this as *mut TyperTest,
            JSOperatorBuilder::GreaterThanOrEqual(&raw mut (*this).base.javascript_, compare_operation_hint::kNone),
            rt::zeroed!(greater_equal_f64),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_TypeJSGreaterThanOrEqual_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_TypeJSGreaterThanOrEqual_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_TypeJSGreaterThanOrEqual_Test_test_info_() {
    *TyperTest_TypeJSGreaterThanOrEqual_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_7520);
            <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TypeJSGreaterThanOrEqual".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_TyperTest(),
                SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    418,
                ),
                SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    418,
                ),
                unique_ptr_7520::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_TypeJSGreaterThanOrEqual_Test>>(
                        TestFactoryImpl::<TyperTest_TypeJSGreaterThanOrEqual_Test>::internal_new_e79ec(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TyperTest_TypeJSGreaterThanOrEqual_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSEqual_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSEqual_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_TypeJSEqual_Test),
    pub delete: unsafe fn(*mut TyperTest_TypeJSEqual_Test),
    pub SetUp: unsafe fn(*mut TyperTest_TypeJSEqual_Test),
    pub TearDown: unsafe fn(*mut TyperTest_TypeJSEqual_Test),
    pub TestBody: unsafe fn(*mut TyperTest_TypeJSEqual_Test),
    pub Setup: unsafe fn(*mut TyperTest_TypeJSEqual_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_TypeJSEqual_Test_VTABLE: rt::Const<(rt::VTable<TyperTest_TypeJSEqual_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTest_TypeJSEqual_Test_vtable {
            destroy: TyperTest_TypeJSEqual_Test::dtor,
            delete: |p0| unsafe {
                TyperTest_TypeJSEqual_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TyperTest_TypeJSEqual_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TyperTest_TypeJSEqual_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryCompareOp_equal_to_f64(
            this as *mut TyperTest,
            JSOperatorBuilder::Equal(&raw mut (*this).base.javascript_, compare_operation_hint::kNone),
            rt::zeroed!(__Cr_equal_to_7c429<f64>),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) = &raw const TyperTest_TypeJSEqual_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_TypeJSEqual_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_TypeJSEqual_Test_test_info_() {
    *TyperTest_TypeJSEqual_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1985);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TypeJSEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                424,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                424,
            ),
            unique_ptr_1985::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_TypeJSEqual_Test>>(TestFactoryImpl::<
                    TyperTest_TypeJSEqual_Test,
                >::internal_new_73002(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_TypeJSEqual_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeNumberEqual_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeNumberEqual_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_TypeNumberEqual_Test),
    pub delete: unsafe fn(*mut TyperTest_TypeNumberEqual_Test),
    pub SetUp: unsafe fn(*mut TyperTest_TypeNumberEqual_Test),
    pub TearDown: unsafe fn(*mut TyperTest_TypeNumberEqual_Test),
    pub TestBody: unsafe fn(*mut TyperTest_TypeNumberEqual_Test),
    pub Setup: unsafe fn(*mut TyperTest_TypeNumberEqual_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_TypeNumberEqual_Test_VTABLE: rt::Const<(rt::VTable<TyperTest_TypeNumberEqual_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTest_TypeNumberEqual_Test_vtable {
            destroy: TyperTest_TypeNumberEqual_Test::dtor,
            delete: |p0| unsafe {
                TyperTest_TypeNumberEqual_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TyperTest_TypeNumberEqual_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TyperTest_TypeNumberEqual_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryCompareOp_equal_to_f64(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::NumberEqual(&raw mut (*this).base.simplified_),
            rt::zeroed!(__Cr_equal_to_7c429<f64>),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_TypeNumberEqual_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_TypeNumberEqual_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_TypeNumberEqual_Test_test_info_() {
    *TyperTest_TypeNumberEqual_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1d37);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TypeNumberEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                429,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                429,
            ),
            unique_ptr_1d37::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_TypeNumberEqual_Test>>(TestFactoryImpl::<
                    TyperTest_TypeNumberEqual_Test,
                >::internal_new_ff955(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_TypeNumberEqual_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeSpeculativeNumberEqual_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeSpeculativeNumberEqual_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_TypeSpeculativeNumberEqual_Test),
    pub delete: unsafe fn(*mut TyperTest_TypeSpeculativeNumberEqual_Test),
    pub SetUp: unsafe fn(*mut TyperTest_TypeSpeculativeNumberEqual_Test),
    pub TearDown: unsafe fn(*mut TyperTest_TypeSpeculativeNumberEqual_Test),
    pub TestBody: unsafe fn(*mut TyperTest_TypeSpeculativeNumberEqual_Test),
    pub Setup: unsafe fn(*mut TyperTest_TypeSpeculativeNumberEqual_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_TypeSpeculativeNumberEqual_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_TypeSpeculativeNumberEqual_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_TypeSpeculativeNumberEqual_Test_vtable {
        destroy: TyperTest_TypeSpeculativeNumberEqual_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_TypeSpeculativeNumberEqual_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_TypeSpeculativeNumberEqual_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_TypeSpeculativeNumberEqual_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryCompareOp_equal_to_f64(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::SpeculativeNumberEqual(
                &raw mut (*this).base.simplified_,
                number_operation_hint::kNumberOrOddball,
            ),
            rt::zeroed!(__Cr_equal_to_7c429<f64>),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_TypeSpeculativeNumberEqual_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_TypeSpeculativeNumberEqual_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_TypeSpeculativeNumberEqual_Test_test_info_() {
    *TyperTest_TypeSpeculativeNumberEqual_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_68d1);
            <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TypeSpeculativeNumberEqual".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_TyperTest(),
                SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    433,
                ),
                SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    433,
                ),
                unique_ptr_68d1::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_TypeSpeculativeNumberEqual_Test>>(
                        TestFactoryImpl::<TyperTest_TypeSpeculativeNumberEqual_Test>::internal_new_b0a1c(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TyperTest_TypeSpeculativeNumberEqual_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

/// For numbers there's no difference between strict and non-strict equality.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSStrictEqual_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_TypeJSStrictEqual_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_TypeJSStrictEqual_Test),
    pub delete: unsafe fn(*mut TyperTest_TypeJSStrictEqual_Test),
    pub SetUp: unsafe fn(*mut TyperTest_TypeJSStrictEqual_Test),
    pub TearDown: unsafe fn(*mut TyperTest_TypeJSStrictEqual_Test),
    pub TestBody: unsafe fn(*mut TyperTest_TypeJSStrictEqual_Test),
    pub Setup: unsafe fn(*mut TyperTest_TypeJSStrictEqual_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_TypeJSStrictEqual_Test_VTABLE: rt::Const<(rt::VTable<TyperTest_TypeJSStrictEqual_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTest_TypeJSStrictEqual_Test_vtable {
            destroy: TyperTest_TypeJSStrictEqual_Test::dtor,
            delete: |p0| unsafe {
                TyperTest_TypeJSStrictEqual_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TyperTest_TypeJSStrictEqual_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TyperTest_TypeJSStrictEqual_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryCompareOp_equal_to_f64(
            this as *mut TyperTest,
            JSOperatorBuilder::StrictEqual(&raw mut (*this).base.javascript_, compare_operation_hint::kNone),
            rt::zeroed!(__Cr_equal_to_7c429<f64>),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_TypeJSStrictEqual_Test_VTABLE.0.0.slots as *const rt::Table;
        // For numbers there's no difference between strict and non-strict equality.
    }
}

pub static TyperTest_TypeJSStrictEqual_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_TypeJSStrictEqual_Test_test_info_() {
    *TyperTest_TypeJSStrictEqual_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d18f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TypeJSStrictEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                440,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                440,
            ),
            unique_ptr_d18f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_TypeJSStrictEqual_Test>>(TestFactoryImpl::<
                    TyperTest_TypeJSStrictEqual_Test,
                >::internal_new_0cda9(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_TypeJSStrictEqual_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ToLength_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ToLength_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_ToLength_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_ToLength_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_ToLength_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_ToLength_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_ToLength_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_ToLength_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_ToLength_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_ToLength_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_ToLength_Test_vtable {
        destroy: TyperTest_Monotonicity_ToLength_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_ToLength_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_ToLength_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_ToLength_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestUnaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            JSOperatorBuilder::ToLength(&raw mut (*this).base.javascript_),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_ToLength_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_ToLength_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_ToLength_Test_test_info_() {
    *TyperTest_Monotonicity_ToLength_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_df56_fdf56);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_ToLength".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                453,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                453,
            ),
            __Cr_unique_ptr_df56_fdf56::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_ToLength_Test>>(TestFactoryImpl::<
                        TyperTest_Monotonicity_ToLength_Test,
                    >::internal_new_b64c7(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_ToLength_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ToName_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ToName_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_ToName_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_ToName_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_ToName_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_ToName_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_ToName_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_ToName_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_ToName_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_ToName_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_ToName_Test_vtable {
        destroy: TyperTest_Monotonicity_ToName_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_ToName_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_ToName_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_ToName_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestUnaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            JSOperatorBuilder::ToName(&raw mut (*this).base.javascript_),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_ToName_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_ToName_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_ToName_Test_test_info_() {
    *TyperTest_Monotonicity_ToName_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1edb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_ToName".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                454,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                454,
            ),
            unique_ptr_1edb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_ToName_Test>>(TestFactoryImpl::<
                    TyperTest_Monotonicity_ToName_Test,
                >::internal_new_217fb(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_ToName_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ToNumber_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ToNumber_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_ToNumber_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_ToNumber_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_ToNumber_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_ToNumber_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_ToNumber_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_ToNumber_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_ToNumber_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_ToNumber_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_ToNumber_Test_vtable {
        destroy: TyperTest_Monotonicity_ToNumber_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_ToNumber_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_ToNumber_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_ToNumber_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestUnaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            JSOperatorBuilder::ToNumber(&raw mut (*this).base.javascript_),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_ToNumber_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_ToNumber_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_ToNumber_Test_test_info_() {
    *TyperTest_Monotonicity_ToNumber_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dd47);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_ToNumber".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                455,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                455,
            ),
            unique_ptr_dd47::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_ToNumber_Test>>(TestFactoryImpl::<
                        TyperTest_Monotonicity_ToNumber_Test,
                    >::internal_new_4959b(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_ToNumber_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ToObject_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ToObject_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_ToObject_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_ToObject_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_ToObject_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_ToObject_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_ToObject_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_ToObject_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_ToObject_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_ToObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_ToObject_Test_vtable {
        destroy: TyperTest_Monotonicity_ToObject_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_ToObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_ToObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_ToObject_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestUnaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            JSOperatorBuilder::ToObject(&raw mut (*this).base.javascript_),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_ToObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_ToObject_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_ToObject_Test_test_info_() {
    *TyperTest_Monotonicity_ToObject_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_afcb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_ToObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                456,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                456,
            ),
            unique_ptr_afcb::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_ToObject_Test>>(TestFactoryImpl::<
                        TyperTest_Monotonicity_ToObject_Test,
                    >::internal_new_1ee53(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_ToObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ToString_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ToString_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_ToString_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_ToString_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_ToString_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_ToString_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_ToString_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_ToString_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_ToString_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_ToString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_ToString_Test_vtable {
        destroy: TyperTest_Monotonicity_ToString_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_ToString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_ToString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_ToString_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestUnaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            JSOperatorBuilder::ToString(&raw mut (*this).base.javascript_),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_ToString_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_ToString_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_ToString_Test_test_info_() {
    *TyperTest_Monotonicity_ToString_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_eb89_1eb89);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_ToString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                457,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                457,
            ),
            __Cr_unique_ptr_eb89_1eb89::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_ToString_Test>>(TestFactoryImpl::<
                        TyperTest_Monotonicity_ToString_Test,
                    >::internal_new_b0aaf(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_ToString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Equal_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Equal_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Equal_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Equal_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Equal_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Equal_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Equal_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_Equal_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Equal_Test_VTABLE: rt::Const<
    (rt::VTable<TyperTest_Monotonicity_Equal_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Equal_Test_vtable {
        destroy: TyperTest_Monotonicity_Equal_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Equal_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Equal_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Equal_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            JSOperatorBuilder::Equal(&raw mut (*this).base.javascript_, compare_operation_hint::kNone),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Equal_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Equal_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Equal_Test_test_info_() {
    *TyperTest_Monotonicity_Equal_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3aee);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Equal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                465,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                465,
            ),
            unique_ptr_3aee::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Equal_Test>>(TestFactoryImpl::<
                    TyperTest_Monotonicity_Equal_Test,
                >::internal_new_0eb34(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Equal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_StrictEqual_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_StrictEqual_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_StrictEqual_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_StrictEqual_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_StrictEqual_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_StrictEqual_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_StrictEqual_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_StrictEqual_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_StrictEqual_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_StrictEqual_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_StrictEqual_Test_vtable {
        destroy: TyperTest_Monotonicity_StrictEqual_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_StrictEqual_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_StrictEqual_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_StrictEqual_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            JSOperatorBuilder::StrictEqual(&raw mut (*this).base.javascript_, compare_operation_hint::kNone),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_StrictEqual_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_StrictEqual_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_StrictEqual_Test_test_info_() {
    *TyperTest_Monotonicity_StrictEqual_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_0f71);
            <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Monotonicity_StrictEqual".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_TyperTest(),
                SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    466,
                ),
                SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    466,
                ),
                unique_ptr_0f71::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_StrictEqual_Test>>(
                        TestFactoryImpl::<TyperTest_Monotonicity_StrictEqual_Test>::internal_new_e55ac(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TyperTest_Monotonicity_StrictEqual_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_LessThan_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_LessThan_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_LessThan_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_LessThan_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_LessThan_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_LessThan_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_LessThan_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_LessThan_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_LessThan_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_LessThan_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_LessThan_Test_vtable {
        destroy: TyperTest_Monotonicity_LessThan_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_LessThan_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_LessThan_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_LessThan_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            JSOperatorBuilder::LessThan(&raw mut (*this).base.javascript_, compare_operation_hint::kNone),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_LessThan_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_LessThan_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_LessThan_Test_test_info_() {
    *TyperTest_Monotonicity_LessThan_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c86d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_LessThan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                467,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                467,
            ),
            unique_ptr_c86d::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_LessThan_Test>>(TestFactoryImpl::<
                        TyperTest_Monotonicity_LessThan_Test,
                    >::internal_new_b4087(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_LessThan_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_GreaterThan_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_GreaterThan_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_GreaterThan_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_GreaterThan_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_GreaterThan_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_GreaterThan_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_GreaterThan_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_GreaterThan_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_GreaterThan_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_GreaterThan_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_GreaterThan_Test_vtable {
        destroy: TyperTest_Monotonicity_GreaterThan_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_GreaterThan_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_GreaterThan_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_GreaterThan_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            JSOperatorBuilder::GreaterThan(&raw mut (*this).base.javascript_, compare_operation_hint::kNone),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_GreaterThan_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_GreaterThan_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_GreaterThan_Test_test_info_() {
    *TyperTest_Monotonicity_GreaterThan_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_596a);
            <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Monotonicity_GreaterThan".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_TyperTest(),
                SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    468,
                ),
                SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    468,
                ),
                unique_ptr_596a::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_GreaterThan_Test>>(
                        TestFactoryImpl::<TyperTest_Monotonicity_GreaterThan_Test>::internal_new_304af(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TyperTest_Monotonicity_GreaterThan_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_LessThanOrEqual_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_LessThanOrEqual_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_LessThanOrEqual_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_LessThanOrEqual_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_LessThanOrEqual_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_LessThanOrEqual_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_LessThanOrEqual_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_LessThanOrEqual_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_LessThanOrEqual_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_LessThanOrEqual_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_LessThanOrEqual_Test_vtable {
        destroy: TyperTest_Monotonicity_LessThanOrEqual_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_LessThanOrEqual_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_LessThanOrEqual_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_LessThanOrEqual_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            JSOperatorBuilder::LessThanOrEqual(&raw mut (*this).base.javascript_, compare_operation_hint::kNone),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_LessThanOrEqual_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_LessThanOrEqual_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_LessThanOrEqual_Test_test_info_() {
    *TyperTest_Monotonicity_LessThanOrEqual_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_200a_0200a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_LessThanOrEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                469,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                469,
            ),
            __Cr_unique_ptr_200a_0200a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_LessThanOrEqual_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_LessThanOrEqual_Test>::internal_new_70fee(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_LessThanOrEqual_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_GreaterThanOrEqual_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_GreaterThanOrEqual_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_GreaterThanOrEqual_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_GreaterThanOrEqual_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_GreaterThanOrEqual_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_GreaterThanOrEqual_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_GreaterThanOrEqual_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_GreaterThanOrEqual_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_GreaterThanOrEqual_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_GreaterThanOrEqual_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_GreaterThanOrEqual_Test_vtable {
        destroy: TyperTest_Monotonicity_GreaterThanOrEqual_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_GreaterThanOrEqual_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_GreaterThanOrEqual_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_GreaterThanOrEqual_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            JSOperatorBuilder::GreaterThanOrEqual(&raw mut (*this).base.javascript_, compare_operation_hint::kNone),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_GreaterThanOrEqual_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_GreaterThanOrEqual_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_GreaterThanOrEqual_Test_test_info_() {
    *TyperTest_Monotonicity_GreaterThanOrEqual_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d18d_9d18d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_GreaterThanOrEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                470,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                470,
            ),
            __Cr_unique_ptr_d18d_9d18d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_GreaterThanOrEqual_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_GreaterThanOrEqual_Test>::internal_new_a1dc8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_GreaterThanOrEqual_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Add_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Add_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Add_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Add_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Add_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Add_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Add_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_Add_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Add_Test_VTABLE: rt::Const<(rt::VTable<TyperTest_Monotonicity_Add_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TyperTest_Monotonicity_Add_Test_vtable {
            destroy: TyperTest_Monotonicity_Add_Test::dtor,
            delete: |p0| unsafe {
                TyperTest_Monotonicity_Add_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TyperTest_Monotonicity_Add_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TyperTest_Monotonicity_Add_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            JSOperatorBuilder::Add(
                &raw mut (*this).base.javascript_,
                &FeedbackSourceWithOneBinarySlot(this as *mut TyperTest),
            ),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Add_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Add_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Add_Test_test_info_() {
    *TyperTest_Monotonicity_Add_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3c23);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Add".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                479,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                479,
            ),
            unique_ptr_3c23::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Add_Test>>(TestFactoryImpl::<
                    TyperTest_Monotonicity_Add_Test,
                >::internal_new_e9007(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Add_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_BitwiseAnd_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_BitwiseAnd_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_BitwiseAnd_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_BitwiseAnd_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_BitwiseAnd_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_BitwiseAnd_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_BitwiseAnd_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_BitwiseAnd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_BitwiseAnd_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_BitwiseAnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_BitwiseAnd_Test_vtable {
        destroy: TyperTest_Monotonicity_BitwiseAnd_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_BitwiseAnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_BitwiseAnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_BitwiseAnd_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            JSOperatorBuilder::BitwiseAnd(
                &raw mut (*this).base.javascript_,
                &FeedbackSourceWithOneBinarySlot(this as *mut TyperTest),
            ),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_BitwiseAnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_BitwiseAnd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_BitwiseAnd_Test_test_info_() {
    *TyperTest_Monotonicity_BitwiseAnd_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_65f4);
            <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Monotonicity_BitwiseAnd".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_TyperTest(),
                SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    480,
                ),
                SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    480,
                ),
                unique_ptr_65f4::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_BitwiseAnd_Test>>(
                        TestFactoryImpl::<TyperTest_Monotonicity_BitwiseAnd_Test>::internal_new_ca8ce(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TyperTest_Monotonicity_BitwiseAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_BitwiseOr_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_BitwiseOr_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_BitwiseOr_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_BitwiseOr_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_BitwiseOr_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_BitwiseOr_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_BitwiseOr_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_BitwiseOr_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_BitwiseOr_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_BitwiseOr_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_BitwiseOr_Test_vtable {
        destroy: TyperTest_Monotonicity_BitwiseOr_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_BitwiseOr_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_BitwiseOr_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_BitwiseOr_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            JSOperatorBuilder::BitwiseOr(
                &raw mut (*this).base.javascript_,
                &FeedbackSourceWithOneBinarySlot(this as *mut TyperTest),
            ),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_BitwiseOr_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_BitwiseOr_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_BitwiseOr_Test_test_info_() {
    *TyperTest_Monotonicity_BitwiseOr_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b9d6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_BitwiseOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_b9d6::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_BitwiseOr_Test>>(TestFactoryImpl::<
                        TyperTest_Monotonicity_BitwiseOr_Test,
                    >::internal_new_6f5a6(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_BitwiseOr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_BitwiseXor_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_BitwiseXor_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_BitwiseXor_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_BitwiseXor_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_BitwiseXor_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_BitwiseXor_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_BitwiseXor_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_BitwiseXor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_BitwiseXor_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_BitwiseXor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_BitwiseXor_Test_vtable {
        destroy: TyperTest_Monotonicity_BitwiseXor_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_BitwiseXor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_BitwiseXor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_BitwiseXor_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            JSOperatorBuilder::BitwiseXor(
                &raw mut (*this).base.javascript_,
                &FeedbackSourceWithOneBinarySlot(this as *mut TyperTest),
            ),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_BitwiseXor_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_BitwiseXor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_BitwiseXor_Test_test_info_() {
    *TyperTest_Monotonicity_BitwiseXor_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_9ae5_69ae5);
            <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Monotonicity_BitwiseXor".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_TyperTest(),
                SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    482,
                ),
                SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    482,
                ),
                __Cr_unique_ptr_9ae5_69ae5::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_BitwiseXor_Test>>(
                        TestFactoryImpl::<TyperTest_Monotonicity_BitwiseXor_Test>::internal_new_49c38(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TyperTest_Monotonicity_BitwiseXor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Divide_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Divide_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Divide_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Divide_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Divide_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Divide_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Divide_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_Divide_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Divide_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Divide_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Divide_Test_vtable {
        destroy: TyperTest_Monotonicity_Divide_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Divide_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Divide_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Divide_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            JSOperatorBuilder::Divide(
                &raw mut (*this).base.javascript_,
                &FeedbackSourceWithOneBinarySlot(this as *mut TyperTest),
            ),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Divide_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Divide_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Divide_Test_test_info_() {
    *TyperTest_Monotonicity_Divide_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_837e_7837e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Divide".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                483,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                483,
            ),
            __Cr_unique_ptr_837e_7837e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Divide_Test>>(TestFactoryImpl::<
                    TyperTest_Monotonicity_Divide_Test,
                >::internal_new_47e8d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Divide_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Modulus_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Modulus_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Modulus_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Modulus_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Modulus_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Modulus_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Modulus_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_Modulus_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Modulus_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Modulus_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Modulus_Test_vtable {
        destroy: TyperTest_Monotonicity_Modulus_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Modulus_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Modulus_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Modulus_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            JSOperatorBuilder::Modulus(
                &raw mut (*this).base.javascript_,
                &FeedbackSourceWithOneBinarySlot(this as *mut TyperTest),
            ),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Modulus_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Modulus_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Modulus_Test_test_info_() {
    *TyperTest_Monotonicity_Modulus_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_152a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Modulus".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                484,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                484,
            ),
            unique_ptr_152a::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Modulus_Test>>(TestFactoryImpl::<
                        TyperTest_Monotonicity_Modulus_Test,
                    >::internal_new_32806(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Modulus_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Multiply_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Multiply_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Multiply_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Multiply_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Multiply_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Multiply_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Multiply_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_Multiply_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Multiply_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Multiply_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Multiply_Test_vtable {
        destroy: TyperTest_Monotonicity_Multiply_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Multiply_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Multiply_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Multiply_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            JSOperatorBuilder::Multiply(
                &raw mut (*this).base.javascript_,
                &FeedbackSourceWithOneBinarySlot(this as *mut TyperTest),
            ),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Multiply_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Multiply_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Multiply_Test_test_info_() {
    *TyperTest_Monotonicity_Multiply_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a588);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Multiply".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                485,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                485,
            ),
            unique_ptr_a588::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Multiply_Test>>(TestFactoryImpl::<
                        TyperTest_Monotonicity_Multiply_Test,
                    >::internal_new_19625(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Multiply_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ShiftLeft_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ShiftLeft_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_ShiftLeft_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_ShiftLeft_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_ShiftLeft_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_ShiftLeft_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_ShiftLeft_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_ShiftLeft_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_ShiftLeft_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_ShiftLeft_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_ShiftLeft_Test_vtable {
        destroy: TyperTest_Monotonicity_ShiftLeft_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_ShiftLeft_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_ShiftLeft_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_ShiftLeft_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            JSOperatorBuilder::ShiftLeft(
                &raw mut (*this).base.javascript_,
                &FeedbackSourceWithOneBinarySlot(this as *mut TyperTest),
            ),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_ShiftLeft_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_ShiftLeft_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_ShiftLeft_Test_test_info_() {
    *TyperTest_Monotonicity_ShiftLeft_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dd87);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_ShiftLeft".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                486,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                486,
            ),
            unique_ptr_dd87::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_ShiftLeft_Test>>(TestFactoryImpl::<
                        TyperTest_Monotonicity_ShiftLeft_Test,
                    >::internal_new_44316(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_ShiftLeft_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ShiftRight_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ShiftRight_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_ShiftRight_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_ShiftRight_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_ShiftRight_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_ShiftRight_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_ShiftRight_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_ShiftRight_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_ShiftRight_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_ShiftRight_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_ShiftRight_Test_vtable {
        destroy: TyperTest_Monotonicity_ShiftRight_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_ShiftRight_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_ShiftRight_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_ShiftRight_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            JSOperatorBuilder::ShiftRight(
                &raw mut (*this).base.javascript_,
                &FeedbackSourceWithOneBinarySlot(this as *mut TyperTest),
            ),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_ShiftRight_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_ShiftRight_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_ShiftRight_Test_test_info_() {
    *TyperTest_Monotonicity_ShiftRight_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_46c9);
            <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Monotonicity_ShiftRight".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_TyperTest(),
                SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    487,
                ),
                SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    487,
                ),
                unique_ptr_46c9::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_ShiftRight_Test>>(
                        TestFactoryImpl::<TyperTest_Monotonicity_ShiftRight_Test>::internal_new_25fe6(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TyperTest_Monotonicity_ShiftRight_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ShiftRightLogical_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ShiftRightLogical_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_ShiftRightLogical_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_ShiftRightLogical_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_ShiftRightLogical_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_ShiftRightLogical_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_ShiftRightLogical_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_ShiftRightLogical_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_ShiftRightLogical_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_ShiftRightLogical_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_ShiftRightLogical_Test_vtable {
        destroy: TyperTest_Monotonicity_ShiftRightLogical_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_ShiftRightLogical_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_ShiftRightLogical_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_ShiftRightLogical_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            JSOperatorBuilder::ShiftRightLogical(
                &raw mut (*this).base.javascript_,
                &FeedbackSourceWithOneBinarySlot(this as *mut TyperTest),
            ),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_ShiftRightLogical_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_ShiftRightLogical_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_ShiftRightLogical_Test_test_info_() {
    *TyperTest_Monotonicity_ShiftRightLogical_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_07a8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_ShiftRightLogical".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                488,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                488,
            ),
            unique_ptr_07a8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_ShiftRightLogical_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_ShiftRightLogical_Test>::internal_new_de26e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_ShiftRightLogical_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Subtract_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Subtract_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Subtract_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Subtract_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Subtract_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Subtract_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Subtract_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_Subtract_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Subtract_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Subtract_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Subtract_Test_vtable {
        destroy: TyperTest_Monotonicity_Subtract_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Subtract_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Subtract_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Subtract_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            JSOperatorBuilder::Subtract(
                &raw mut (*this).base.javascript_,
                &FeedbackSourceWithOneBinarySlot(this as *mut TyperTest),
            ),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Subtract_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Subtract_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Subtract_Test_test_info_() {
    *TyperTest_Monotonicity_Subtract_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aa52);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Subtract".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                489,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                489,
            ),
            unique_ptr_aa52::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Subtract_Test>>(TestFactoryImpl::<
                        TyperTest_Monotonicity_Subtract_Test,
                    >::internal_new_3334e(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Subtract_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_InstanceOf_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_InstanceOf_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_InstanceOf_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_InstanceOf_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_InstanceOf_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_InstanceOf_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_InstanceOf_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_InstanceOf_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_InstanceOf_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_InstanceOf_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_InstanceOf_Test_vtable {
        destroy: TyperTest_Monotonicity_InstanceOf_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_InstanceOf_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_InstanceOf_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_InstanceOf_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            JSOperatorBuilder::InstanceOf(&raw mut (*this).base.javascript_, &FeedbackSource::new()),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_InstanceOf_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_InstanceOf_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_InstanceOf_Test_test_info_() {
    *TyperTest_Monotonicity_InstanceOf_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_81f3);
            <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Monotonicity_InstanceOf".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_TyperTest(),
                SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    492,
                ),
                SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    492,
                ),
                unique_ptr_81f3::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_InstanceOf_Test>>(
                        TestFactoryImpl::<TyperTest_Monotonicity_InstanceOf_Test>::internal_new_7d644(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TyperTest_Monotonicity_InstanceOf_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_OrdinaryHasInstance_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_OrdinaryHasInstance_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_OrdinaryHasInstance_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_OrdinaryHasInstance_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_OrdinaryHasInstance_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_OrdinaryHasInstance_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_OrdinaryHasInstance_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_OrdinaryHasInstance_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_OrdinaryHasInstance_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_OrdinaryHasInstance_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_OrdinaryHasInstance_Test_vtable {
        destroy: TyperTest_Monotonicity_OrdinaryHasInstance_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_OrdinaryHasInstance_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_OrdinaryHasInstance_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_OrdinaryHasInstance_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            JSOperatorBuilder::OrdinaryHasInstance(&raw mut (*this).base.javascript_),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_OrdinaryHasInstance_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_OrdinaryHasInstance_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_OrdinaryHasInstance_Test_test_info_() {
    *TyperTest_Monotonicity_OrdinaryHasInstance_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_564c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_OrdinaryHasInstance".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                496,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                496,
            ),
            unique_ptr_564c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_OrdinaryHasInstance_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_OrdinaryHasInstance_Test>::internal_new_78566(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_OrdinaryHasInstance_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ObjectIsDetectableCallable_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ObjectIsDetectableCallable_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsDetectableCallable_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsDetectableCallable_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsDetectableCallable_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsDetectableCallable_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsDetectableCallable_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_ObjectIsDetectableCallable_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_ObjectIsDetectableCallable_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_ObjectIsDetectableCallable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_ObjectIsDetectableCallable_Test_vtable {
        destroy: TyperTest_Monotonicity_ObjectIsDetectableCallable_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_ObjectIsDetectableCallable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_ObjectIsDetectableCallable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_ObjectIsDetectableCallable_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestUnaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::ObjectIsDetectableCallable(&raw mut (*this).base.simplified_),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_ObjectIsDetectableCallable_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_ObjectIsDetectableCallable_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_ObjectIsDetectableCallable_Test_test_info_() {
    *TyperTest_Monotonicity_ObjectIsDetectableCallable_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a7ce);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_ObjectIsDetectableCallable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                505,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                505,
            ),
            unique_ptr_a7ce::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_ObjectIsDetectableCallable_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_ObjectIsDetectableCallable_Test>::internal_new_ec35f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_ObjectIsDetectableCallable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ObjectIsNaN_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ObjectIsNaN_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsNaN_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsNaN_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsNaN_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsNaN_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsNaN_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsNaN_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_ObjectIsNaN_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_ObjectIsNaN_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_ObjectIsNaN_Test_vtable {
        destroy: TyperTest_Monotonicity_ObjectIsNaN_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_ObjectIsNaN_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_ObjectIsNaN_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_ObjectIsNaN_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestUnaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::ObjectIsNaN(&raw mut (*this).base.simplified_),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_ObjectIsNaN_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_ObjectIsNaN_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_ObjectIsNaN_Test_test_info_() {
    *TyperTest_Monotonicity_ObjectIsNaN_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_7537);
            <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Monotonicity_ObjectIsNaN".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_TyperTest(),
                SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    506,
                ),
                SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    506,
                ),
                unique_ptr_7537::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_ObjectIsNaN_Test>>(
                        TestFactoryImpl::<TyperTest_Monotonicity_ObjectIsNaN_Test>::internal_new_79ce7(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TyperTest_Monotonicity_ObjectIsNaN_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ObjectIsNonCallable_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ObjectIsNonCallable_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsNonCallable_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsNonCallable_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsNonCallable_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsNonCallable_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsNonCallable_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_ObjectIsNonCallable_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_ObjectIsNonCallable_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_ObjectIsNonCallable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_ObjectIsNonCallable_Test_vtable {
        destroy: TyperTest_Monotonicity_ObjectIsNonCallable_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_ObjectIsNonCallable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_ObjectIsNonCallable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_ObjectIsNonCallable_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestUnaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::ObjectIsNonCallable(&raw mut (*this).base.simplified_),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_ObjectIsNonCallable_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_ObjectIsNonCallable_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_ObjectIsNonCallable_Test_test_info_() {
    *TyperTest_Monotonicity_ObjectIsNonCallable_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_73ff_373ff);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_ObjectIsNonCallable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                507,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                507,
            ),
            __Cr_unique_ptr_73ff_373ff::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_ObjectIsNonCallable_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_ObjectIsNonCallable_Test>::internal_new_572b3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_ObjectIsNonCallable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ObjectIsNumber_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ObjectIsNumber_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsNumber_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsNumber_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsNumber_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsNumber_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsNumber_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsNumber_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_ObjectIsNumber_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_ObjectIsNumber_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_ObjectIsNumber_Test_vtable {
        destroy: TyperTest_Monotonicity_ObjectIsNumber_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_ObjectIsNumber_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_ObjectIsNumber_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_ObjectIsNumber_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestUnaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::ObjectIsNumber(&raw mut (*this).base.simplified_),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_ObjectIsNumber_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_ObjectIsNumber_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_ObjectIsNumber_Test_test_info_() {
    *TyperTest_Monotonicity_ObjectIsNumber_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5fd5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_ObjectIsNumber".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                508,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                508,
            ),
            unique_ptr_5fd5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_ObjectIsNumber_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_ObjectIsNumber_Test>::internal_new_c8e91(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_ObjectIsNumber_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ObjectIsReceiver_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ObjectIsReceiver_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsReceiver_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsReceiver_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsReceiver_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsReceiver_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsReceiver_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsReceiver_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_ObjectIsReceiver_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_ObjectIsReceiver_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_ObjectIsReceiver_Test_vtable {
        destroy: TyperTest_Monotonicity_ObjectIsReceiver_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_ObjectIsReceiver_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_ObjectIsReceiver_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_ObjectIsReceiver_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestUnaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::ObjectIsReceiver(&raw mut (*this).base.simplified_),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_ObjectIsReceiver_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_ObjectIsReceiver_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_ObjectIsReceiver_Test_test_info_() {
    *TyperTest_Monotonicity_ObjectIsReceiver_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_b034_bb034);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_ObjectIsReceiver".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                509,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                509,
            ),
            __Cr_unique_ptr_b034_bb034::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_ObjectIsReceiver_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_ObjectIsReceiver_Test>::internal_new_7e3d8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_ObjectIsReceiver_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ObjectIsSmi_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ObjectIsSmi_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsSmi_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsSmi_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsSmi_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsSmi_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsSmi_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsSmi_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_ObjectIsSmi_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_ObjectIsSmi_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_ObjectIsSmi_Test_vtable {
        destroy: TyperTest_Monotonicity_ObjectIsSmi_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_ObjectIsSmi_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_ObjectIsSmi_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_ObjectIsSmi_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestUnaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::ObjectIsSmi(&raw mut (*this).base.simplified_),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_ObjectIsSmi_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_ObjectIsSmi_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_ObjectIsSmi_Test_test_info_() {
    *TyperTest_Monotonicity_ObjectIsSmi_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_3086);
            <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Monotonicity_ObjectIsSmi".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_TyperTest(),
                SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    510,
                ),
                SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    510,
                ),
                unique_ptr_3086::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_ObjectIsSmi_Test>>(
                        TestFactoryImpl::<TyperTest_Monotonicity_ObjectIsSmi_Test>::internal_new_42959(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TyperTest_Monotonicity_ObjectIsSmi_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ObjectIsString_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ObjectIsString_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsString_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsString_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsString_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsString_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsString_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsString_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_ObjectIsString_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_ObjectIsString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_ObjectIsString_Test_vtable {
        destroy: TyperTest_Monotonicity_ObjectIsString_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_ObjectIsString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_ObjectIsString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_ObjectIsString_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestUnaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::ObjectIsString(&raw mut (*this).base.simplified_),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_ObjectIsString_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_ObjectIsString_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_ObjectIsString_Test_test_info_() {
    *TyperTest_Monotonicity_ObjectIsString_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a1b9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_ObjectIsString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                511,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                511,
            ),
            unique_ptr_a1b9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_ObjectIsString_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_ObjectIsString_Test>::internal_new_6c0cc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_ObjectIsString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ObjectIsSymbol_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ObjectIsSymbol_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsSymbol_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsSymbol_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsSymbol_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsSymbol_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsSymbol_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsSymbol_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_ObjectIsSymbol_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_ObjectIsSymbol_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_ObjectIsSymbol_Test_vtable {
        destroy: TyperTest_Monotonicity_ObjectIsSymbol_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_ObjectIsSymbol_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_ObjectIsSymbol_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_ObjectIsSymbol_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestUnaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::ObjectIsSymbol(&raw mut (*this).base.simplified_),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_ObjectIsSymbol_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_ObjectIsSymbol_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_ObjectIsSymbol_Test_test_info_() {
    *TyperTest_Monotonicity_ObjectIsSymbol_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0d8d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_ObjectIsSymbol".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                512,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                512,
            ),
            unique_ptr_0d8d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_ObjectIsSymbol_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_ObjectIsSymbol_Test>::internal_new_96e73(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_ObjectIsSymbol_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ObjectIsUndetectable_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ObjectIsUndetectable_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsUndetectable_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsUndetectable_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsUndetectable_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsUndetectable_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_ObjectIsUndetectable_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_ObjectIsUndetectable_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_ObjectIsUndetectable_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_ObjectIsUndetectable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_ObjectIsUndetectable_Test_vtable {
        destroy: TyperTest_Monotonicity_ObjectIsUndetectable_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_ObjectIsUndetectable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_ObjectIsUndetectable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_ObjectIsUndetectable_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestUnaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::ObjectIsUndetectable(&raw mut (*this).base.simplified_),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_ObjectIsUndetectable_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_ObjectIsUndetectable_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_ObjectIsUndetectable_Test_test_info_() {
    *TyperTest_Monotonicity_ObjectIsUndetectable_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d444);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_ObjectIsUndetectable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                513,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                513,
            ),
            unique_ptr_d444::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_ObjectIsUndetectable_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_ObjectIsUndetectable_Test>::internal_new_ea24c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_ObjectIsUndetectable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_TypeOf_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_TypeOf_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_TypeOf_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_TypeOf_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_TypeOf_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_TypeOf_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_TypeOf_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_TypeOf_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_TypeOf_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_TypeOf_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_TypeOf_Test_vtable {
        destroy: TyperTest_Monotonicity_TypeOf_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_TypeOf_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_TypeOf_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_TypeOf_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestUnaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::TypeOf(&raw mut (*this).base.simplified_),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_TypeOf_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_TypeOf_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_TypeOf_Test_test_info_() {
    *TyperTest_Monotonicity_TypeOf_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f64f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_TypeOf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                514,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                514,
            ),
            unique_ptr_f64f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_TypeOf_Test>>(TestFactoryImpl::<
                    TyperTest_Monotonicity_TypeOf_Test,
                >::internal_new_54785(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_TypeOf_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ToBoolean_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ToBoolean_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_ToBoolean_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_ToBoolean_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_ToBoolean_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_ToBoolean_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_ToBoolean_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_ToBoolean_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_ToBoolean_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_ToBoolean_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_ToBoolean_Test_vtable {
        destroy: TyperTest_Monotonicity_ToBoolean_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_ToBoolean_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_ToBoolean_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_ToBoolean_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestUnaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::ToBoolean(&raw mut (*this).base.simplified_),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_ToBoolean_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_ToBoolean_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_ToBoolean_Test_test_info_() {
    *TyperTest_Monotonicity_ToBoolean_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0307);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_ToBoolean".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                515,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                515,
            ),
            unique_ptr_0307::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_ToBoolean_Test>>(TestFactoryImpl::<
                        TyperTest_Monotonicity_ToBoolean_Test,
                    >::internal_new_4d069(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_ToBoolean_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberAdd_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberAdd_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_NumberAdd_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_NumberAdd_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_NumberAdd_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_NumberAdd_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_NumberAdd_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_NumberAdd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_NumberAdd_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_NumberAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_NumberAdd_Test_vtable {
        destroy: TyperTest_Monotonicity_NumberAdd_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_NumberAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_NumberAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_NumberAdd_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::NumberAdd(&raw mut (*this).base.simplified_),
            Type::Number(),
            Type::Number(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_NumberAdd_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_NumberAdd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_NumberAdd_Test_test_info_() {
    *TyperTest_Monotonicity_NumberAdd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3bae);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_NumberAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            unique_ptr_3bae::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_NumberAdd_Test>>(TestFactoryImpl::<
                        TyperTest_Monotonicity_NumberAdd_Test,
                    >::internal_new_1563f(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_NumberAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberAtan2_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberAtan2_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_NumberAtan2_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_NumberAtan2_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_NumberAtan2_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_NumberAtan2_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_NumberAtan2_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_NumberAtan2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_NumberAtan2_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_NumberAtan2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_NumberAtan2_Test_vtable {
        destroy: TyperTest_Monotonicity_NumberAtan2_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_NumberAtan2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_NumberAtan2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_NumberAtan2_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::NumberAtan2(&raw mut (*this).base.simplified_),
            Type::Number(),
            Type::Number(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_NumberAtan2_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_NumberAtan2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_NumberAtan2_Test_test_info_() {
    *TyperTest_Monotonicity_NumberAtan2_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_fc42);
            <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Monotonicity_NumberAtan2".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_TyperTest(),
                SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    524,
                ),
                SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    524,
                ),
                unique_ptr_fc42::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_NumberAtan2_Test>>(
                        TestFactoryImpl::<TyperTest_Monotonicity_NumberAtan2_Test>::internal_new_77d47(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TyperTest_Monotonicity_NumberAtan2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberBitwiseAnd_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberBitwiseAnd_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_NumberBitwiseAnd_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_NumberBitwiseAnd_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_NumberBitwiseAnd_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_NumberBitwiseAnd_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_NumberBitwiseAnd_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_NumberBitwiseAnd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_NumberBitwiseAnd_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_NumberBitwiseAnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_NumberBitwiseAnd_Test_vtable {
        destroy: TyperTest_Monotonicity_NumberBitwiseAnd_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_NumberBitwiseAnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_NumberBitwiseAnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_NumberBitwiseAnd_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::NumberBitwiseAnd(&raw mut (*this).base.simplified_),
            Type::Number(),
            Type::Number(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_NumberBitwiseAnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_NumberBitwiseAnd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_NumberBitwiseAnd_Test_test_info_() {
    *TyperTest_Monotonicity_NumberBitwiseAnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_018b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_NumberBitwiseAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            unique_ptr_018b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_NumberBitwiseAnd_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_NumberBitwiseAnd_Test>::internal_new_697d7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_NumberBitwiseAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberBitwiseOr_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberBitwiseOr_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_NumberBitwiseOr_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_NumberBitwiseOr_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_NumberBitwiseOr_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_NumberBitwiseOr_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_NumberBitwiseOr_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_NumberBitwiseOr_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_NumberBitwiseOr_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_NumberBitwiseOr_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_NumberBitwiseOr_Test_vtable {
        destroy: TyperTest_Monotonicity_NumberBitwiseOr_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_NumberBitwiseOr_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_NumberBitwiseOr_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_NumberBitwiseOr_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::NumberBitwiseOr(&raw mut (*this).base.simplified_),
            Type::Number(),
            Type::Number(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_NumberBitwiseOr_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_NumberBitwiseOr_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_NumberBitwiseOr_Test_test_info_() {
    *TyperTest_Monotonicity_NumberBitwiseOr_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d436);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_NumberBitwiseOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            unique_ptr_d436::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_NumberBitwiseOr_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_NumberBitwiseOr_Test>::internal_new_4d160(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_NumberBitwiseOr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberBitwiseXor_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberBitwiseXor_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_NumberBitwiseXor_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_NumberBitwiseXor_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_NumberBitwiseXor_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_NumberBitwiseXor_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_NumberBitwiseXor_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_NumberBitwiseXor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_NumberBitwiseXor_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_NumberBitwiseXor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_NumberBitwiseXor_Test_vtable {
        destroy: TyperTest_Monotonicity_NumberBitwiseXor_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_NumberBitwiseXor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_NumberBitwiseXor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_NumberBitwiseXor_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::NumberBitwiseXor(&raw mut (*this).base.simplified_),
            Type::Number(),
            Type::Number(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_NumberBitwiseXor_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_NumberBitwiseXor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_NumberBitwiseXor_Test_test_info_() {
    *TyperTest_Monotonicity_NumberBitwiseXor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f107);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_NumberBitwiseXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            unique_ptr_f107::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_NumberBitwiseXor_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_NumberBitwiseXor_Test>::internal_new_5e5f9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_NumberBitwiseXor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberDivide_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberDivide_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_NumberDivide_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_NumberDivide_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_NumberDivide_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_NumberDivide_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_NumberDivide_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_NumberDivide_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_NumberDivide_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_NumberDivide_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_NumberDivide_Test_vtable {
        destroy: TyperTest_Monotonicity_NumberDivide_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_NumberDivide_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_NumberDivide_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_NumberDivide_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::NumberDivide(&raw mut (*this).base.simplified_),
            Type::Number(),
            Type::Number(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_NumberDivide_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_NumberDivide_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_NumberDivide_Test_test_info_() {
    *TyperTest_Monotonicity_NumberDivide_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_3214);
            <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Monotonicity_NumberDivide".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_TyperTest(),
                SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    524,
                ),
                SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    524,
                ),
                unique_ptr_3214::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_NumberDivide_Test>>(
                        TestFactoryImpl::<TyperTest_Monotonicity_NumberDivide_Test>::internal_new_1af90(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TyperTest_Monotonicity_NumberDivide_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberImul_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberImul_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_NumberImul_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_NumberImul_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_NumberImul_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_NumberImul_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_NumberImul_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_NumberImul_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_NumberImul_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_NumberImul_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_NumberImul_Test_vtable {
        destroy: TyperTest_Monotonicity_NumberImul_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_NumberImul_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_NumberImul_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_NumberImul_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::NumberImul(&raw mut (*this).base.simplified_),
            Type::Number(),
            Type::Number(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_NumberImul_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_NumberImul_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_NumberImul_Test_test_info_() {
    *TyperTest_Monotonicity_NumberImul_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_195b);
            <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Monotonicity_NumberImul".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_TyperTest(),
                SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    524,
                ),
                SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    524,
                ),
                unique_ptr_195b::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_NumberImul_Test>>(
                        TestFactoryImpl::<TyperTest_Monotonicity_NumberImul_Test>::internal_new_ac5d5(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TyperTest_Monotonicity_NumberImul_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberMax_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberMax_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_NumberMax_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_NumberMax_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_NumberMax_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_NumberMax_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_NumberMax_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_NumberMax_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_NumberMax_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_NumberMax_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_NumberMax_Test_vtable {
        destroy: TyperTest_Monotonicity_NumberMax_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_NumberMax_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_NumberMax_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_NumberMax_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::NumberMax(&raw mut (*this).base.simplified_),
            Type::Number(),
            Type::Number(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_NumberMax_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_NumberMax_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_NumberMax_Test_test_info_() {
    *TyperTest_Monotonicity_NumberMax_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_07c8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_NumberMax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            unique_ptr_07c8::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_NumberMax_Test>>(TestFactoryImpl::<
                        TyperTest_Monotonicity_NumberMax_Test,
                    >::internal_new_0df10(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_NumberMax_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberMin_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberMin_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_NumberMin_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_NumberMin_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_NumberMin_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_NumberMin_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_NumberMin_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_NumberMin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_NumberMin_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_NumberMin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_NumberMin_Test_vtable {
        destroy: TyperTest_Monotonicity_NumberMin_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_NumberMin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_NumberMin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_NumberMin_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::NumberMin(&raw mut (*this).base.simplified_),
            Type::Number(),
            Type::Number(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_NumberMin_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_NumberMin_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_NumberMin_Test_test_info_() {
    *TyperTest_Monotonicity_NumberMin_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_76f5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_NumberMin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            unique_ptr_76f5::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_NumberMin_Test>>(TestFactoryImpl::<
                        TyperTest_Monotonicity_NumberMin_Test,
                    >::internal_new_9386c(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_NumberMin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberModulus_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberModulus_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_NumberModulus_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_NumberModulus_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_NumberModulus_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_NumberModulus_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_NumberModulus_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_NumberModulus_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_NumberModulus_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_NumberModulus_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_NumberModulus_Test_vtable {
        destroy: TyperTest_Monotonicity_NumberModulus_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_NumberModulus_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_NumberModulus_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_NumberModulus_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::NumberModulus(&raw mut (*this).base.simplified_),
            Type::Number(),
            Type::Number(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_NumberModulus_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_NumberModulus_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_NumberModulus_Test_test_info_() {
    *TyperTest_Monotonicity_NumberModulus_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_6c2f);
            <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Monotonicity_NumberModulus".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_TyperTest(),
                SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    524,
                ),
                SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    524,
                ),
                unique_ptr_6c2f::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_NumberModulus_Test>>(
                        TestFactoryImpl::<TyperTest_Monotonicity_NumberModulus_Test>::internal_new_fe936(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TyperTest_Monotonicity_NumberModulus_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberMultiply_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberMultiply_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_NumberMultiply_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_NumberMultiply_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_NumberMultiply_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_NumberMultiply_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_NumberMultiply_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_NumberMultiply_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_NumberMultiply_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_NumberMultiply_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_NumberMultiply_Test_vtable {
        destroy: TyperTest_Monotonicity_NumberMultiply_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_NumberMultiply_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_NumberMultiply_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_NumberMultiply_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::NumberMultiply(&raw mut (*this).base.simplified_),
            Type::Number(),
            Type::Number(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_NumberMultiply_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_NumberMultiply_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_NumberMultiply_Test_test_info_() {
    *TyperTest_Monotonicity_NumberMultiply_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4268);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_NumberMultiply".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            unique_ptr_4268::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_NumberMultiply_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_NumberMultiply_Test>::internal_new_b1688(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_NumberMultiply_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberPow_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberPow_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_NumberPow_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_NumberPow_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_NumberPow_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_NumberPow_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_NumberPow_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_NumberPow_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_NumberPow_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_NumberPow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_NumberPow_Test_vtable {
        destroy: TyperTest_Monotonicity_NumberPow_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_NumberPow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_NumberPow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_NumberPow_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::NumberPow(&raw mut (*this).base.simplified_),
            Type::Number(),
            Type::Number(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_NumberPow_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_NumberPow_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_NumberPow_Test_test_info_() {
    *TyperTest_Monotonicity_NumberPow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5aa0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_NumberPow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            unique_ptr_5aa0::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_NumberPow_Test>>(TestFactoryImpl::<
                        TyperTest_Monotonicity_NumberPow_Test,
                    >::internal_new_bd681(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_NumberPow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberShiftLeft_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberShiftLeft_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_NumberShiftLeft_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_NumberShiftLeft_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_NumberShiftLeft_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_NumberShiftLeft_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_NumberShiftLeft_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_NumberShiftLeft_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_NumberShiftLeft_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_NumberShiftLeft_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_NumberShiftLeft_Test_vtable {
        destroy: TyperTest_Monotonicity_NumberShiftLeft_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_NumberShiftLeft_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_NumberShiftLeft_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_NumberShiftLeft_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::NumberShiftLeft(&raw mut (*this).base.simplified_),
            Type::Number(),
            Type::Number(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_NumberShiftLeft_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_NumberShiftLeft_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_NumberShiftLeft_Test_test_info_() {
    *TyperTest_Monotonicity_NumberShiftLeft_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ef4f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_NumberShiftLeft".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            unique_ptr_ef4f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_NumberShiftLeft_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_NumberShiftLeft_Test>::internal_new_91cb8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_NumberShiftLeft_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberShiftRightLogical_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberShiftRightLogical_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_NumberShiftRightLogical_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_NumberShiftRightLogical_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_NumberShiftRightLogical_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_NumberShiftRightLogical_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_NumberShiftRightLogical_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_NumberShiftRightLogical_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_NumberShiftRightLogical_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_NumberShiftRightLogical_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_NumberShiftRightLogical_Test_vtable {
        destroy: TyperTest_Monotonicity_NumberShiftRightLogical_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_NumberShiftRightLogical_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_NumberShiftRightLogical_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_NumberShiftRightLogical_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::NumberShiftRightLogical(&raw mut (*this).base.simplified_),
            Type::Number(),
            Type::Number(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_NumberShiftRightLogical_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_NumberShiftRightLogical_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_NumberShiftRightLogical_Test_test_info_() {
    *TyperTest_Monotonicity_NumberShiftRightLogical_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4447);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_NumberShiftRightLogical".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            unique_ptr_4447::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_NumberShiftRightLogical_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_NumberShiftRightLogical_Test>::internal_new_a40c0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_NumberShiftRightLogical_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberShiftRight_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberShiftRight_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_NumberShiftRight_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_NumberShiftRight_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_NumberShiftRight_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_NumberShiftRight_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_NumberShiftRight_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_NumberShiftRight_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_NumberShiftRight_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_NumberShiftRight_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_NumberShiftRight_Test_vtable {
        destroy: TyperTest_Monotonicity_NumberShiftRight_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_NumberShiftRight_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_NumberShiftRight_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_NumberShiftRight_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::NumberShiftRight(&raw mut (*this).base.simplified_),
            Type::Number(),
            Type::Number(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_NumberShiftRight_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_NumberShiftRight_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_NumberShiftRight_Test_test_info_() {
    *TyperTest_Monotonicity_NumberShiftRight_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f071);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_NumberShiftRight".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            unique_ptr_f071::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_NumberShiftRight_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_NumberShiftRight_Test>::internal_new_e4bb0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_NumberShiftRight_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberSubtract_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberSubtract_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_NumberSubtract_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_NumberSubtract_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_NumberSubtract_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_NumberSubtract_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_NumberSubtract_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_NumberSubtract_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_NumberSubtract_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_NumberSubtract_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_NumberSubtract_Test_vtable {
        destroy: TyperTest_Monotonicity_NumberSubtract_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_NumberSubtract_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_NumberSubtract_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_NumberSubtract_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::NumberSubtract(&raw mut (*this).base.simplified_),
            Type::Number(),
            Type::Number(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_NumberSubtract_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_NumberSubtract_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_NumberSubtract_Test_test_info_() {
    *TyperTest_Monotonicity_NumberSubtract_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a669);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_NumberSubtract".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                524,
            ),
            unique_ptr_a669::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_NumberSubtract_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_NumberSubtract_Test>::internal_new_7de91(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_NumberSubtract_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberLessThan_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberLessThan_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_NumberLessThan_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_NumberLessThan_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_NumberLessThan_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_NumberLessThan_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_NumberLessThan_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_NumberLessThan_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_NumberLessThan_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_NumberLessThan_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_NumberLessThan_Test_vtable {
        destroy: TyperTest_Monotonicity_NumberLessThan_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_NumberLessThan_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_NumberLessThan_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_NumberLessThan_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::NumberLessThan(&raw mut (*this).base.simplified_),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_NumberLessThan_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_NumberLessThan_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_NumberLessThan_Test_test_info_() {
    *TyperTest_Monotonicity_NumberLessThan_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_32a4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_NumberLessThan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                532,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                532,
            ),
            unique_ptr_32a4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_NumberLessThan_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_NumberLessThan_Test>::internal_new_ea2c3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_NumberLessThan_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberLessThanOrEqual_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberLessThanOrEqual_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_NumberLessThanOrEqual_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_NumberLessThanOrEqual_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_NumberLessThanOrEqual_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_NumberLessThanOrEqual_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_NumberLessThanOrEqual_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_NumberLessThanOrEqual_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_NumberLessThanOrEqual_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_NumberLessThanOrEqual_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_NumberLessThanOrEqual_Test_vtable {
        destroy: TyperTest_Monotonicity_NumberLessThanOrEqual_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_NumberLessThanOrEqual_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_NumberLessThanOrEqual_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_NumberLessThanOrEqual_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::NumberLessThanOrEqual(&raw mut (*this).base.simplified_),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_NumberLessThanOrEqual_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_NumberLessThanOrEqual_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_NumberLessThanOrEqual_Test_test_info_() {
    *TyperTest_Monotonicity_NumberLessThanOrEqual_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4426);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_NumberLessThanOrEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                533,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                533,
            ),
            unique_ptr_4426::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_NumberLessThanOrEqual_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_NumberLessThanOrEqual_Test>::internal_new_b43ad(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_NumberLessThanOrEqual_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberEqual_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_NumberEqual_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_NumberEqual_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_NumberEqual_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_NumberEqual_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_NumberEqual_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_NumberEqual_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_NumberEqual_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_NumberEqual_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_NumberEqual_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_NumberEqual_Test_vtable {
        destroy: TyperTest_Monotonicity_NumberEqual_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_NumberEqual_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_NumberEqual_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_NumberEqual_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::NumberEqual(&raw mut (*this).base.simplified_),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_NumberEqual_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_NumberEqual_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_NumberEqual_Test_test_info_() {
    *TyperTest_Monotonicity_NumberEqual_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_a614);
            <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Monotonicity_NumberEqual".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_TyperTest(),
                SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    534,
                ),
                SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    534,
                ),
                unique_ptr_a614::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_NumberEqual_Test>>(
                        TestFactoryImpl::<TyperTest_Monotonicity_NumberEqual_Test>::internal_new_4682b(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TyperTest_Monotonicity_NumberEqual_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ReferenceEqual_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_ReferenceEqual_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_ReferenceEqual_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_ReferenceEqual_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_ReferenceEqual_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_ReferenceEqual_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_ReferenceEqual_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_ReferenceEqual_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_ReferenceEqual_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_ReferenceEqual_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_ReferenceEqual_Test_vtable {
        destroy: TyperTest_Monotonicity_ReferenceEqual_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_ReferenceEqual_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_ReferenceEqual_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_ReferenceEqual_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::ReferenceEqual(&raw mut (*this).base.simplified_),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_ReferenceEqual_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_ReferenceEqual_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_ReferenceEqual_Test_test_info_() {
    *TyperTest_Monotonicity_ReferenceEqual_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dcde);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_ReferenceEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                535,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                535,
            ),
            unique_ptr_dcde::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_ReferenceEqual_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_ReferenceEqual_Test>::internal_new_40811(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_ReferenceEqual_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_StringEqual_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_StringEqual_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_StringEqual_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_StringEqual_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_StringEqual_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_StringEqual_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_StringEqual_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_StringEqual_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_StringEqual_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_StringEqual_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_StringEqual_Test_vtable {
        destroy: TyperTest_Monotonicity_StringEqual_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_StringEqual_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_StringEqual_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_StringEqual_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::StringEqual(&raw mut (*this).base.simplified_),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_StringEqual_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_StringEqual_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_StringEqual_Test_test_info_() {
    *TyperTest_Monotonicity_StringEqual_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_c07f);
            <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Monotonicity_StringEqual".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_TyperTest(),
                SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    536,
                ),
                SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    536,
                ),
                unique_ptr_c07f::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_StringEqual_Test>>(
                        TestFactoryImpl::<TyperTest_Monotonicity_StringEqual_Test>::internal_new_df754(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TyperTest_Monotonicity_StringEqual_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_StringLessThan_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_StringLessThan_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_StringLessThan_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_StringLessThan_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_StringLessThan_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_StringLessThan_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_StringLessThan_Test),
    pub Setup: unsafe fn(*mut TyperTest_Monotonicity_StringLessThan_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_StringLessThan_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_StringLessThan_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_StringLessThan_Test_vtable {
        destroy: TyperTest_Monotonicity_StringLessThan_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_StringLessThan_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_StringLessThan_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_StringLessThan_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::StringLessThan(&raw mut (*this).base.simplified_),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_StringLessThan_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_StringLessThan_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_StringLessThan_Test_test_info_() {
    *TyperTest_Monotonicity_StringLessThan_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9707);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_StringLessThan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                537,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                537,
            ),
            unique_ptr_9707::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_StringLessThan_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_StringLessThan_Test>::internal_new_1aff8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_StringLessThan_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_StringLessThanOrEqual_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_StringLessThanOrEqual_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_StringLessThanOrEqual_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_StringLessThanOrEqual_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_StringLessThanOrEqual_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_StringLessThanOrEqual_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_StringLessThanOrEqual_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_StringLessThanOrEqual_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_StringLessThanOrEqual_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_StringLessThanOrEqual_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_StringLessThanOrEqual_Test_vtable {
        destroy: TyperTest_Monotonicity_StringLessThanOrEqual_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_StringLessThanOrEqual_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_StringLessThanOrEqual_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_StringLessThanOrEqual_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::StringLessThanOrEqual(&raw mut (*this).base.simplified_),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_StringLessThanOrEqual_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_StringLessThanOrEqual_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_StringLessThanOrEqual_Test_test_info_() {
    *TyperTest_Monotonicity_StringLessThanOrEqual_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4c65);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_StringLessThanOrEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                538,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                538,
            ),
            unique_ptr_4c65::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_StringLessThanOrEqual_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_StringLessThanOrEqual_Test>::internal_new_b244a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_StringLessThanOrEqual_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeNumberEqual_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeNumberEqual_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberEqual_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberEqual_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberEqual_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberEqual_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberEqual_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberEqual_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_SpeculativeNumberEqual_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_SpeculativeNumberEqual_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_SpeculativeNumberEqual_Test_vtable {
        destroy: TyperTest_Monotonicity_SpeculativeNumberEqual_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_SpeculativeNumberEqual_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_SpeculativeNumberEqual_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_SpeculativeNumberEqual_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::SpeculativeNumberEqual(
                &raw mut (*this).base.simplified_,
                number_operation_hint::kNumber,
            ),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_SpeculativeNumberEqual_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_SpeculativeNumberEqual_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_SpeculativeNumberEqual_Test_test_info_() {
    *TyperTest_Monotonicity_SpeculativeNumberEqual_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_70fd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_SpeculativeNumberEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                546,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                546,
            ),
            unique_ptr_70fd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_SpeculativeNumberEqual_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_SpeculativeNumberEqual_Test>::internal_new_8f476(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_SpeculativeNumberEqual_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeNumberLessThan_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeNumberLessThan_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberLessThan_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberLessThan_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberLessThan_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberLessThan_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberLessThan_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_SpeculativeNumberLessThan_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_SpeculativeNumberLessThan_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_SpeculativeNumberLessThan_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_SpeculativeNumberLessThan_Test_vtable {
        destroy: TyperTest_Monotonicity_SpeculativeNumberLessThan_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_SpeculativeNumberLessThan_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_SpeculativeNumberLessThan_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_SpeculativeNumberLessThan_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::SpeculativeNumberLessThan(
                &raw mut (*this).base.simplified_,
                number_operation_hint::kNumber,
            ),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_SpeculativeNumberLessThan_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_SpeculativeNumberLessThan_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_SpeculativeNumberLessThan_Test_test_info_() {
    *TyperTest_Monotonicity_SpeculativeNumberLessThan_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9e53);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_SpeculativeNumberLessThan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                547,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                547,
            ),
            unique_ptr_9e53::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_SpeculativeNumberLessThan_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_SpeculativeNumberLessThan_Test>::internal_new_4e796(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_SpeculativeNumberLessThan_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeNumberLessThanOrEqual_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeNumberLessThanOrEqual_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberLessThanOrEqual_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberLessThanOrEqual_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberLessThanOrEqual_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberLessThanOrEqual_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberLessThanOrEqual_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_SpeculativeNumberLessThanOrEqual_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_SpeculativeNumberLessThanOrEqual_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_SpeculativeNumberLessThanOrEqual_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_SpeculativeNumberLessThanOrEqual_Test_vtable {
        destroy: TyperTest_Monotonicity_SpeculativeNumberLessThanOrEqual_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_SpeculativeNumberLessThanOrEqual_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_SpeculativeNumberLessThanOrEqual_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_SpeculativeNumberLessThanOrEqual_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::SpeculativeNumberLessThanOrEqual(
                &raw mut (*this).base.simplified_,
                number_operation_hint::kNumber,
            ),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_SpeculativeNumberLessThanOrEqual_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_SpeculativeNumberLessThanOrEqual_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_SpeculativeNumberLessThanOrEqual_Test_test_info_() {
    *TyperTest_Monotonicity_SpeculativeNumberLessThanOrEqual_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_58a1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_SpeculativeNumberLessThanOrEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                548,
            ),
            unique_ptr_58a1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TyperTest_Monotonicity_SpeculativeNumberLessThanOrEqual_Test>,
                >(TestFactoryImpl::<
                    TyperTest_Monotonicity_SpeculativeNumberLessThanOrEqual_Test,
                >::internal_new_00508());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_SpeculativeNumberLessThanOrEqual_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerAdd_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerAdd_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerAdd_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerAdd_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerAdd_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerAdd_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerAdd_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerAdd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerAdd_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerAdd_Test_vtable {
        destroy: TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerAdd_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerAdd_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::SpeculativeAdditiveSafeIntegerAdd(
                &raw mut (*this).base.simplified_,
                number_operation_hint::kNumber,
            ),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerAdd_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerAdd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerAdd_Test_test_info_() {
    *TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerAdd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_af0d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_SpeculativeAdditiveSafeIntegerAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            unique_ptr_af0d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerAdd_Test>,
                >(TestFactoryImpl::<
                    TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerAdd_Test,
                >::internal_new_2f74c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerSubtract_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerSubtract_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerSubtract_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerSubtract_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerSubtract_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerSubtract_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerSubtract_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerSubtract_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerSubtract_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerSubtract_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerSubtract_Test_vtable {
        destroy: TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerSubtract_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerSubtract_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerSubtract_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerSubtract_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::SpeculativeAdditiveSafeIntegerSubtract(
                &raw mut (*this).base.simplified_,
                number_operation_hint::kNumber,
            ),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerSubtract_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerSubtract_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerSubtract_Test_test_info_() {
    *TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerSubtract_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0da2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_SpeculativeAdditiveSafeIntegerSubtract".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            unique_ptr_0da2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerSubtract_Test>,
                >(TestFactoryImpl::<
                    TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerSubtract_Test,
                >::internal_new_f9ec3());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_SpeculativeAdditiveSafeIntegerSubtract_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeNumberAdd_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeNumberAdd_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberAdd_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberAdd_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberAdd_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberAdd_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberAdd_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberAdd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_SpeculativeNumberAdd_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_SpeculativeNumberAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_SpeculativeNumberAdd_Test_vtable {
        destroy: TyperTest_Monotonicity_SpeculativeNumberAdd_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_SpeculativeNumberAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_SpeculativeNumberAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_SpeculativeNumberAdd_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::SpeculativeNumberAdd(
                &raw mut (*this).base.simplified_,
                number_operation_hint::kNumber,
            ),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_SpeculativeNumberAdd_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_SpeculativeNumberAdd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_SpeculativeNumberAdd_Test_test_info_() {
    *TyperTest_Monotonicity_SpeculativeNumberAdd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_210b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_SpeculativeNumberAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            unique_ptr_210b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_SpeculativeNumberAdd_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_SpeculativeNumberAdd_Test>::internal_new_c70ce(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_SpeculativeNumberAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeNumberBitwiseAnd_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeNumberBitwiseAnd_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberBitwiseAnd_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberBitwiseAnd_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberBitwiseAnd_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberBitwiseAnd_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberBitwiseAnd_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_SpeculativeNumberBitwiseAnd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_SpeculativeNumberBitwiseAnd_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_SpeculativeNumberBitwiseAnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_SpeculativeNumberBitwiseAnd_Test_vtable {
        destroy: TyperTest_Monotonicity_SpeculativeNumberBitwiseAnd_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_SpeculativeNumberBitwiseAnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_SpeculativeNumberBitwiseAnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_SpeculativeNumberBitwiseAnd_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::SpeculativeNumberBitwiseAnd(
                &raw mut (*this).base.simplified_,
                number_operation_hint::kNumber,
            ),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_SpeculativeNumberBitwiseAnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_SpeculativeNumberBitwiseAnd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_SpeculativeNumberBitwiseAnd_Test_test_info_() {
    *TyperTest_Monotonicity_SpeculativeNumberBitwiseAnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_89d2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_SpeculativeNumberBitwiseAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            unique_ptr_89d2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_SpeculativeNumberBitwiseAnd_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_SpeculativeNumberBitwiseAnd_Test>::internal_new_3ff53(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_SpeculativeNumberBitwiseAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeNumberBitwiseOr_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeNumberBitwiseOr_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberBitwiseOr_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberBitwiseOr_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberBitwiseOr_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberBitwiseOr_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberBitwiseOr_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_SpeculativeNumberBitwiseOr_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_SpeculativeNumberBitwiseOr_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_SpeculativeNumberBitwiseOr_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_SpeculativeNumberBitwiseOr_Test_vtable {
        destroy: TyperTest_Monotonicity_SpeculativeNumberBitwiseOr_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_SpeculativeNumberBitwiseOr_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_SpeculativeNumberBitwiseOr_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_SpeculativeNumberBitwiseOr_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::SpeculativeNumberBitwiseOr(
                &raw mut (*this).base.simplified_,
                number_operation_hint::kNumber,
            ),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_SpeculativeNumberBitwiseOr_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_SpeculativeNumberBitwiseOr_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_SpeculativeNumberBitwiseOr_Test_test_info_() {
    *TyperTest_Monotonicity_SpeculativeNumberBitwiseOr_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_42cf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_SpeculativeNumberBitwiseOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            unique_ptr_42cf::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_SpeculativeNumberBitwiseOr_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_SpeculativeNumberBitwiseOr_Test>::internal_new_1c66a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_SpeculativeNumberBitwiseOr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeNumberBitwiseXor_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeNumberBitwiseXor_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberBitwiseXor_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberBitwiseXor_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberBitwiseXor_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberBitwiseXor_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberBitwiseXor_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_SpeculativeNumberBitwiseXor_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_SpeculativeNumberBitwiseXor_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_SpeculativeNumberBitwiseXor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_SpeculativeNumberBitwiseXor_Test_vtable {
        destroy: TyperTest_Monotonicity_SpeculativeNumberBitwiseXor_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_SpeculativeNumberBitwiseXor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_SpeculativeNumberBitwiseXor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_SpeculativeNumberBitwiseXor_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::SpeculativeNumberBitwiseXor(
                &raw mut (*this).base.simplified_,
                number_operation_hint::kNumber,
            ),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_SpeculativeNumberBitwiseXor_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_SpeculativeNumberBitwiseXor_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_SpeculativeNumberBitwiseXor_Test_test_info_() {
    *TyperTest_Monotonicity_SpeculativeNumberBitwiseXor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e948);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_SpeculativeNumberBitwiseXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            unique_ptr_e948::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_SpeculativeNumberBitwiseXor_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_SpeculativeNumberBitwiseXor_Test>::internal_new_b101c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_SpeculativeNumberBitwiseXor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeNumberDivide_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeNumberDivide_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberDivide_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberDivide_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberDivide_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberDivide_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberDivide_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberDivide_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_SpeculativeNumberDivide_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_SpeculativeNumberDivide_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_SpeculativeNumberDivide_Test_vtable {
        destroy: TyperTest_Monotonicity_SpeculativeNumberDivide_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_SpeculativeNumberDivide_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_SpeculativeNumberDivide_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_SpeculativeNumberDivide_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::SpeculativeNumberDivide(
                &raw mut (*this).base.simplified_,
                number_operation_hint::kNumber,
            ),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_SpeculativeNumberDivide_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_SpeculativeNumberDivide_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_SpeculativeNumberDivide_Test_test_info_() {
    *TyperTest_Monotonicity_SpeculativeNumberDivide_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4823_e4823);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_SpeculativeNumberDivide".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            __Cr_unique_ptr_4823_e4823::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_SpeculativeNumberDivide_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_SpeculativeNumberDivide_Test>::internal_new_7823a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_SpeculativeNumberDivide_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeNumberModulus_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeNumberModulus_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberModulus_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberModulus_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberModulus_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberModulus_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberModulus_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberModulus_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_SpeculativeNumberModulus_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_SpeculativeNumberModulus_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_SpeculativeNumberModulus_Test_vtable {
        destroy: TyperTest_Monotonicity_SpeculativeNumberModulus_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_SpeculativeNumberModulus_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_SpeculativeNumberModulus_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_SpeculativeNumberModulus_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::SpeculativeNumberModulus(
                &raw mut (*this).base.simplified_,
                number_operation_hint::kNumber,
            ),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_SpeculativeNumberModulus_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_SpeculativeNumberModulus_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_SpeculativeNumberModulus_Test_test_info_() {
    *TyperTest_Monotonicity_SpeculativeNumberModulus_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_bb27_8bb27);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_SpeculativeNumberModulus".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            __Cr_unique_ptr_bb27_8bb27::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_SpeculativeNumberModulus_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_SpeculativeNumberModulus_Test>::internal_new_f3954(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_SpeculativeNumberModulus_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeNumberMultiply_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeNumberMultiply_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberMultiply_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberMultiply_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberMultiply_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberMultiply_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberMultiply_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_SpeculativeNumberMultiply_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_SpeculativeNumberMultiply_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_SpeculativeNumberMultiply_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_SpeculativeNumberMultiply_Test_vtable {
        destroy: TyperTest_Monotonicity_SpeculativeNumberMultiply_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_SpeculativeNumberMultiply_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_SpeculativeNumberMultiply_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_SpeculativeNumberMultiply_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::SpeculativeNumberMultiply(
                &raw mut (*this).base.simplified_,
                number_operation_hint::kNumber,
            ),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_SpeculativeNumberMultiply_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_SpeculativeNumberMultiply_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_SpeculativeNumberMultiply_Test_test_info_() {
    *TyperTest_Monotonicity_SpeculativeNumberMultiply_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6433_06433);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_SpeculativeNumberMultiply".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            __Cr_unique_ptr_6433_06433::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_SpeculativeNumberMultiply_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_SpeculativeNumberMultiply_Test>::internal_new_82409(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_SpeculativeNumberMultiply_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeNumberPow_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeNumberPow_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberPow_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberPow_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberPow_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberPow_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberPow_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberPow_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_SpeculativeNumberPow_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_SpeculativeNumberPow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_SpeculativeNumberPow_Test_vtable {
        destroy: TyperTest_Monotonicity_SpeculativeNumberPow_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_SpeculativeNumberPow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_SpeculativeNumberPow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_SpeculativeNumberPow_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::SpeculativeNumberPow(
                &raw mut (*this).base.simplified_,
                number_operation_hint::kNumber,
            ),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_SpeculativeNumberPow_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_SpeculativeNumberPow_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_SpeculativeNumberPow_Test_test_info_() {
    *TyperTest_Monotonicity_SpeculativeNumberPow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5424_35424);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_SpeculativeNumberPow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            __Cr_unique_ptr_5424_35424::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_SpeculativeNumberPow_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_SpeculativeNumberPow_Test>::internal_new_48d06(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_SpeculativeNumberPow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeNumberShiftLeft_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeNumberShiftLeft_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberShiftLeft_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberShiftLeft_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberShiftLeft_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberShiftLeft_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberShiftLeft_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_SpeculativeNumberShiftLeft_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_SpeculativeNumberShiftLeft_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_SpeculativeNumberShiftLeft_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_SpeculativeNumberShiftLeft_Test_vtable {
        destroy: TyperTest_Monotonicity_SpeculativeNumberShiftLeft_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_SpeculativeNumberShiftLeft_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_SpeculativeNumberShiftLeft_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_SpeculativeNumberShiftLeft_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::SpeculativeNumberShiftLeft(
                &raw mut (*this).base.simplified_,
                number_operation_hint::kNumber,
            ),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_SpeculativeNumberShiftLeft_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_SpeculativeNumberShiftLeft_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_SpeculativeNumberShiftLeft_Test_test_info_() {
    *TyperTest_Monotonicity_SpeculativeNumberShiftLeft_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_42a2_b42a2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_SpeculativeNumberShiftLeft".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            __Cr_unique_ptr_42a2_b42a2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_SpeculativeNumberShiftLeft_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_SpeculativeNumberShiftLeft_Test>::internal_new_7cdb0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_SpeculativeNumberShiftLeft_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeNumberShiftRightLogical_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeNumberShiftRightLogical_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberShiftRightLogical_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberShiftRightLogical_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberShiftRightLogical_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberShiftRightLogical_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberShiftRightLogical_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_SpeculativeNumberShiftRightLogical_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_SpeculativeNumberShiftRightLogical_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_SpeculativeNumberShiftRightLogical_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_SpeculativeNumberShiftRightLogical_Test_vtable {
        destroy: TyperTest_Monotonicity_SpeculativeNumberShiftRightLogical_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_SpeculativeNumberShiftRightLogical_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_SpeculativeNumberShiftRightLogical_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_SpeculativeNumberShiftRightLogical_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::SpeculativeNumberShiftRightLogical(
                &raw mut (*this).base.simplified_,
                number_operation_hint::kNumber,
            ),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_SpeculativeNumberShiftRightLogical_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_SpeculativeNumberShiftRightLogical_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_SpeculativeNumberShiftRightLogical_Test_test_info_() {
    *TyperTest_Monotonicity_SpeculativeNumberShiftRightLogical_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_42fe);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_SpeculativeNumberShiftRightLogical".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            unique_ptr_42fe::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TyperTest_Monotonicity_SpeculativeNumberShiftRightLogical_Test>,
                >(TestFactoryImpl::<
                    TyperTest_Monotonicity_SpeculativeNumberShiftRightLogical_Test,
                >::internal_new_6c3d6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_SpeculativeNumberShiftRightLogical_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeNumberShiftRight_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeNumberShiftRight_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberShiftRight_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberShiftRight_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberShiftRight_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberShiftRight_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberShiftRight_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_SpeculativeNumberShiftRight_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_SpeculativeNumberShiftRight_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_SpeculativeNumberShiftRight_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_SpeculativeNumberShiftRight_Test_vtable {
        destroy: TyperTest_Monotonicity_SpeculativeNumberShiftRight_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_SpeculativeNumberShiftRight_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_SpeculativeNumberShiftRight_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_SpeculativeNumberShiftRight_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::SpeculativeNumberShiftRight(
                &raw mut (*this).base.simplified_,
                number_operation_hint::kNumber,
            ),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_SpeculativeNumberShiftRight_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_SpeculativeNumberShiftRight_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_SpeculativeNumberShiftRight_Test_test_info_() {
    *TyperTest_Monotonicity_SpeculativeNumberShiftRight_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0dae);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_SpeculativeNumberShiftRight".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            unique_ptr_0dae::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_SpeculativeNumberShiftRight_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_SpeculativeNumberShiftRight_Test>::internal_new_93920(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_SpeculativeNumberShiftRight_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeNumberSubtract_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeNumberSubtract_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberSubtract_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberSubtract_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberSubtract_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberSubtract_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeNumberSubtract_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_SpeculativeNumberSubtract_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_SpeculativeNumberSubtract_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_SpeculativeNumberSubtract_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_SpeculativeNumberSubtract_Test_vtable {
        destroy: TyperTest_Monotonicity_SpeculativeNumberSubtract_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_SpeculativeNumberSubtract_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_SpeculativeNumberSubtract_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_SpeculativeNumberSubtract_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::SpeculativeNumberSubtract(
                &raw mut (*this).base.simplified_,
                number_operation_hint::kNumber,
            ),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_SpeculativeNumberSubtract_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_SpeculativeNumberSubtract_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_SpeculativeNumberSubtract_Test_test_info_() {
    *TyperTest_Monotonicity_SpeculativeNumberSubtract_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4bfc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_SpeculativeNumberSubtract".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            unique_ptr_4bfc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_SpeculativeNumberSubtract_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_SpeculativeNumberSubtract_Test>::internal_new_cb11b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_SpeculativeNumberSubtract_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeSmallIntegerAdd_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeSmallIntegerAdd_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeSmallIntegerAdd_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeSmallIntegerAdd_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeSmallIntegerAdd_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeSmallIntegerAdd_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeSmallIntegerAdd_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_SpeculativeSmallIntegerAdd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_SpeculativeSmallIntegerAdd_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_SpeculativeSmallIntegerAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_SpeculativeSmallIntegerAdd_Test_vtable {
        destroy: TyperTest_Monotonicity_SpeculativeSmallIntegerAdd_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_SpeculativeSmallIntegerAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_SpeculativeSmallIntegerAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_SpeculativeSmallIntegerAdd_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::SpeculativeSmallIntegerAdd(
                &raw mut (*this).base.simplified_,
                number_operation_hint::kNumber,
            ),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_SpeculativeSmallIntegerAdd_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_SpeculativeSmallIntegerAdd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_SpeculativeSmallIntegerAdd_Test_test_info_() {
    *TyperTest_Monotonicity_SpeculativeSmallIntegerAdd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f020);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_SpeculativeSmallIntegerAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            unique_ptr_f020::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_SpeculativeSmallIntegerAdd_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_SpeculativeSmallIntegerAdd_Test>::internal_new_922cf(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_SpeculativeSmallIntegerAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeSmallIntegerSubtract_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_SpeculativeSmallIntegerSubtract_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeSmallIntegerSubtract_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeSmallIntegerSubtract_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeSmallIntegerSubtract_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeSmallIntegerSubtract_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_SpeculativeSmallIntegerSubtract_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_SpeculativeSmallIntegerSubtract_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_SpeculativeSmallIntegerSubtract_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_SpeculativeSmallIntegerSubtract_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_SpeculativeSmallIntegerSubtract_Test_vtable {
        destroy: TyperTest_Monotonicity_SpeculativeSmallIntegerSubtract_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_SpeculativeSmallIntegerSubtract_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_SpeculativeSmallIntegerSubtract_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_SpeculativeSmallIntegerSubtract_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TyperTest::TestBinaryMonotonicity_Operator_ptr(
            this as *mut TyperTest,
            SimplifiedOperatorBuilder::SpeculativeSmallIntegerSubtract(
                &raw mut (*this).base.simplified_,
                number_operation_hint::kNumber,
            ),
            Type::Any(),
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_SpeculativeSmallIntegerSubtract_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_SpeculativeSmallIntegerSubtract_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_SpeculativeSmallIntegerSubtract_Test_test_info_() {
    *TyperTest_Monotonicity_SpeculativeSmallIntegerSubtract_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_55b7_b55b7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_SpeculativeSmallIntegerSubtract".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                556,
            ),
            __Cr_unique_ptr_55b7_b55b7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TyperTest_Monotonicity_SpeculativeSmallIntegerSubtract_Test>,
                >(TestFactoryImpl::<
                    TyperTest_Monotonicity_SpeculativeSmallIntegerSubtract_Test,
                >::internal_new_ce505());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_SpeculativeSmallIntegerSubtract_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberExpm1_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberExpm1_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberLog2_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberLog2_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberAcos_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberAcos_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberSign_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberSign_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberCos_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberCos_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberTan_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberTan_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberAcosh_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberAcosh_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberLog1p_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberLog1p_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberRound_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberRound_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberExp_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberExp_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberToString_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberToString_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberSqrt_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberSqrt_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberToUint32_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberToUint32_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberFround_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberFround_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberSin_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberSin_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberTrunc_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberTrunc_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberCbrt_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberCbrt_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberFloor_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberFloor_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberLog_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberLog_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberAtan_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberAtan_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberAtanh_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberAtanh_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberAsin_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberAsin_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberAsinh_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberAsinh_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberToBoolean_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberToBoolean_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberClz32_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberClz32_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberToInt32_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberToInt32_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberTanh_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberTanh_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberCeil_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberCeil_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberSinh_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberSinh_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberLog10_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberLog10_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberAbs_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberAbs_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberCosh_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberCosh_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_4fe31(
            typer,
            TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::Integral32OrMinusZeroToBigInt(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d8a6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_Integral32OrMinusZeroToBigInt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            unique_ptr_d8a6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test>,
                >(TestFactoryImpl::<
                    TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test,
                >::internal_new_35be7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberAbs_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberAbs_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAbs_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAbs_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAbs_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAbs_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAbs_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAbs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberAbs_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberAbs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberAbs_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberAbs_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberAbs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberAbs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberAbs_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_bff52(
            typer,
            TyperTest_Monotonicity_Operation_NumberAbs_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberAbs_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberAbs(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberAbs_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberAbs_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberAbs_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberAbs_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberAbs_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4c6c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberAbs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            unique_ptr_4c6c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberAbs_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberAbs_Test>::internal_new_a4902(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberAbs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberAcos_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberAcos_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAcos_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAcos_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAcos_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAcos_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAcos_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAcos_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberAcos_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberAcos_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberAcos_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberAcos_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberAcos_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberAcos_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberAcos_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_5c27b(
            typer,
            TyperTest_Monotonicity_Operation_NumberAcos_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberAcos_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberAcos(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberAcos_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberAcos_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberAcos_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberAcos_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberAcos_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cc96);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberAcos".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            unique_ptr_cc96::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberAcos_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberAcos_Test>::internal_new_55de1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberAcos_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberAcosh_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberAcosh_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAcosh_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAcosh_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAcosh_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAcosh_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAcosh_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAcosh_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberAcosh_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberAcosh_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberAcosh_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberAcosh_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberAcosh_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberAcosh_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberAcosh_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_50fe0(
            typer,
            TyperTest_Monotonicity_Operation_NumberAcosh_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberAcosh_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberAcosh(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberAcosh_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberAcosh_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberAcosh_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberAcosh_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberAcosh_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_924b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberAcosh".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            unique_ptr_924b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberAcosh_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberAcosh_Test>::internal_new_8d7d8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberAcosh_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberAsin_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberAsin_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAsin_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAsin_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAsin_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAsin_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAsin_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAsin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberAsin_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberAsin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberAsin_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberAsin_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberAsin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberAsin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberAsin_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_f4c14(
            typer,
            TyperTest_Monotonicity_Operation_NumberAsin_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberAsin_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberAsin(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberAsin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberAsin_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberAsin_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberAsin_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberAsin_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a511);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberAsin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            unique_ptr_a511::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberAsin_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberAsin_Test>::internal_new_c50f7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberAsin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberAsinh_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberAsinh_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAsinh_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAsinh_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAsinh_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAsinh_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAsinh_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAsinh_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberAsinh_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberAsinh_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberAsinh_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberAsinh_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberAsinh_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberAsinh_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberAsinh_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_15926(
            typer,
            TyperTest_Monotonicity_Operation_NumberAsinh_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberAsinh_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberAsinh(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberAsinh_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberAsinh_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberAsinh_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberAsinh_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberAsinh_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b83e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberAsinh".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            unique_ptr_b83e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberAsinh_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberAsinh_Test>::internal_new_e7437(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberAsinh_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberAtan_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberAtan_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAtan_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAtan_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAtan_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAtan_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAtan_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAtan_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberAtan_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberAtan_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberAtan_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberAtan_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberAtan_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberAtan_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberAtan_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_0c86f(
            typer,
            TyperTest_Monotonicity_Operation_NumberAtan_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberAtan_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberAtan(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberAtan_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberAtan_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberAtan_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberAtan_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberAtan_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9f1f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberAtan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            unique_ptr_9f1f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberAtan_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberAtan_Test>::internal_new_d3691(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberAtan_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberAtanh_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberAtanh_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAtanh_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAtanh_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAtanh_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAtanh_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAtanh_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAtanh_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberAtanh_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberAtanh_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberAtanh_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberAtanh_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberAtanh_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberAtanh_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberAtanh_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_071ba(
            typer,
            TyperTest_Monotonicity_Operation_NumberAtanh_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberAtanh_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberAtanh(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberAtanh_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberAtanh_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberAtanh_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberAtanh_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberAtanh_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_55ab);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberAtanh".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            unique_ptr_55ab::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberAtanh_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberAtanh_Test>::internal_new_6f988(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberAtanh_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberCbrt_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberCbrt_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberCbrt_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberCbrt_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberCbrt_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberCbrt_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberCbrt_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberCbrt_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberCbrt_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberCbrt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberCbrt_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberCbrt_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberCbrt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberCbrt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberCbrt_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_f294b(
            typer,
            TyperTest_Monotonicity_Operation_NumberCbrt_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberCbrt_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberCbrt(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberCbrt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberCbrt_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberCbrt_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberCbrt_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberCbrt_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_fe0e_bfe0e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberCbrt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            __Cr_unique_ptr_fe0e_bfe0e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberCbrt_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberCbrt_Test>::internal_new_b9b6b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberCbrt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberCeil_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberCeil_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberCeil_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberCeil_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberCeil_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberCeil_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberCeil_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberCeil_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberCeil_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberCeil_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberCeil_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberCeil_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberCeil_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberCeil_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberCeil_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_142f7(
            typer,
            TyperTest_Monotonicity_Operation_NumberCeil_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberCeil_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberCeil(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberCeil_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberCeil_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberCeil_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberCeil_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberCeil_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_887d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberCeil".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            unique_ptr_887d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberCeil_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberCeil_Test>::internal_new_262a7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberCeil_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberClz32_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberClz32_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberClz32_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberClz32_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberClz32_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberClz32_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberClz32_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberClz32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberClz32_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberClz32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberClz32_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberClz32_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberClz32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberClz32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberClz32_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_2f048(
            typer,
            TyperTest_Monotonicity_Operation_NumberClz32_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberClz32_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberClz32(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberClz32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberClz32_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberClz32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberClz32_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberClz32_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_24e9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberClz32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            unique_ptr_24e9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberClz32_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberClz32_Test>::internal_new_34080(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberClz32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberCos_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberCos_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberCos_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberCos_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberCos_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberCos_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberCos_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberCos_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberCos_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberCos_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberCos_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberCos_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberCos_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberCos_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberCos_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_48fc9(
            typer,
            TyperTest_Monotonicity_Operation_NumberCos_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberCos_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberCos(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberCos_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberCos_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberCos_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberCos_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberCos_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a77b_2a77b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberCos".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            __Cr_unique_ptr_a77b_2a77b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberCos_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberCos_Test>::internal_new_e0bda(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberCos_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberCosh_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberCosh_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberCosh_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberCosh_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberCosh_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberCosh_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberCosh_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberCosh_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberCosh_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberCosh_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberCosh_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberCosh_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberCosh_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberCosh_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberCosh_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_776f7(
            typer,
            TyperTest_Monotonicity_Operation_NumberCosh_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberCosh_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberCosh(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberCosh_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberCosh_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberCosh_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberCosh_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberCosh_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8031);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberCosh".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            unique_ptr_8031::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberCosh_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberCosh_Test>::internal_new_97ec4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberCosh_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberExp_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberExp_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberExp_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberExp_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberExp_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberExp_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberExp_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberExp_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberExp_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberExp_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberExp_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberExp_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberExp_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberExp_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberExp_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_05d9f(
            typer,
            TyperTest_Monotonicity_Operation_NumberExp_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberExp_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberExp(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberExp_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberExp_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberExp_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberExp_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberExp_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d2f9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberExp".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            unique_ptr_d2f9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberExp_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberExp_Test>::internal_new_f3336(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberExp_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberExpm1_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberExpm1_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberExpm1_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberExpm1_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberExpm1_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberExpm1_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberExpm1_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberExpm1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberExpm1_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberExpm1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberExpm1_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberExpm1_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberExpm1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberExpm1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberExpm1_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_31417(
            typer,
            TyperTest_Monotonicity_Operation_NumberExpm1_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberExpm1_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberExpm1(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberExpm1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberExpm1_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberExpm1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberExpm1_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberExpm1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2212);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberExpm1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            unique_ptr_2212::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberExpm1_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberExpm1_Test>::internal_new_d98ca(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberExpm1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberFloor_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberFloor_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberFloor_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberFloor_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberFloor_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberFloor_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberFloor_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberFloor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberFloor_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberFloor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberFloor_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberFloor_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberFloor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberFloor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberFloor_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_62d32(
            typer,
            TyperTest_Monotonicity_Operation_NumberFloor_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberFloor_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberFloor(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberFloor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberFloor_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberFloor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberFloor_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberFloor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1a85);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberFloor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            unique_ptr_1a85::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberFloor_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberFloor_Test>::internal_new_ef0a0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberFloor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberFround_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberFround_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberFround_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberFround_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberFround_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberFround_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberFround_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberFround_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberFround_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberFround_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberFround_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberFround_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberFround_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberFround_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberFround_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_c93b0(
            typer,
            TyperTest_Monotonicity_Operation_NumberFround_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberFround_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberFround(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberFround_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberFround_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberFround_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberFround_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberFround_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_040f_c040f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberFround".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            __Cr_unique_ptr_040f_c040f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberFround_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberFround_Test>::internal_new_85f85(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberFround_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberLog10_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberLog10_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberLog10_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberLog10_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberLog10_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberLog10_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberLog10_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberLog10_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberLog10_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberLog10_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberLog10_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberLog10_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberLog10_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberLog10_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberLog10_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_37f4c(
            typer,
            TyperTest_Monotonicity_Operation_NumberLog10_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberLog10_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberLog10(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberLog10_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberLog10_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberLog10_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberLog10_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberLog10_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0ecc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberLog10".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            unique_ptr_0ecc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberLog10_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberLog10_Test>::internal_new_b44e6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberLog10_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberLog1p_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberLog1p_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberLog1p_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberLog1p_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberLog1p_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberLog1p_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberLog1p_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberLog1p_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberLog1p_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberLog1p_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberLog1p_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberLog1p_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberLog1p_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberLog1p_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberLog1p_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_b275b(
            typer,
            TyperTest_Monotonicity_Operation_NumberLog1p_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberLog1p_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberLog1p(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberLog1p_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberLog1p_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberLog1p_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberLog1p_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberLog1p_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3209);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberLog1p".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            unique_ptr_3209::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberLog1p_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberLog1p_Test>::internal_new_0fa5d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberLog1p_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberLog2_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberLog2_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberLog2_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberLog2_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberLog2_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberLog2_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberLog2_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberLog2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberLog2_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberLog2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberLog2_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberLog2_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberLog2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberLog2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberLog2_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_ea2a8(
            typer,
            TyperTest_Monotonicity_Operation_NumberLog2_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberLog2_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberLog2(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberLog2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberLog2_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberLog2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberLog2_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberLog2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b28c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberLog2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            unique_ptr_b28c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberLog2_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberLog2_Test>::internal_new_97a78(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberLog2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberLog_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberLog_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberLog_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberLog_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberLog_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberLog_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberLog_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberLog_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberLog_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberLog_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberLog_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberLog_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberLog_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberLog_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberLog_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_7f62a(
            typer,
            TyperTest_Monotonicity_Operation_NumberLog_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberLog_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberLog(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberLog_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberLog_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberLog_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberLog_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberLog_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bbc7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberLog".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            unique_ptr_bbc7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberLog_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberLog_Test>::internal_new_c89ad(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberLog_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberRound_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberRound_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberRound_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberRound_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberRound_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberRound_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberRound_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberRound_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberRound_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberRound_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberRound_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberRound_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberRound_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberRound_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberRound_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_cd8ab(
            typer,
            TyperTest_Monotonicity_Operation_NumberRound_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberRound_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberRound(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberRound_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberRound_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberRound_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberRound_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberRound_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_63b8_563b8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberRound".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            __Cr_unique_ptr_63b8_563b8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberRound_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberRound_Test>::internal_new_b3ab0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberRound_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberSign_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberSign_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSign_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSign_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSign_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSign_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSign_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSign_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberSign_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberSign_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberSign_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberSign_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberSign_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberSign_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberSign_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_559c1(
            typer,
            TyperTest_Monotonicity_Operation_NumberSign_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberSign_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberSign(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberSign_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberSign_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberSign_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberSign_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberSign_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a59b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberSign".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            unique_ptr_a59b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberSign_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberSign_Test>::internal_new_9aa10(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberSign_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_31e47(
            typer,
            TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberSilenceNaN(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1137);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberSilenceNaN".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            unique_ptr_1137::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test>::internal_new_7a529(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberSin_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberSin_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSin_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSin_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSin_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSin_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSin_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberSin_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberSin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberSin_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberSin_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberSin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberSin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberSin_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_ae0e8(
            typer,
            TyperTest_Monotonicity_Operation_NumberSin_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberSin_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberSin(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberSin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberSin_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberSin_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberSin_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberSin_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6c91);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberSin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            unique_ptr_6c91::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberSin_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberSin_Test>::internal_new_3a9d5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberSin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberSinh_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberSinh_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSinh_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSinh_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSinh_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSinh_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSinh_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSinh_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberSinh_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberSinh_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberSinh_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberSinh_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberSinh_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberSinh_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberSinh_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_722a4(
            typer,
            TyperTest_Monotonicity_Operation_NumberSinh_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberSinh_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberSinh(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberSinh_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberSinh_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberSinh_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberSinh_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberSinh_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fd93);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberSinh".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            unique_ptr_fd93::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberSinh_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberSinh_Test>::internal_new_00af1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberSinh_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberSqrt_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberSqrt_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSqrt_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSqrt_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSqrt_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSqrt_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSqrt_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSqrt_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberSqrt_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberSqrt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberSqrt_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberSqrt_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberSqrt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberSqrt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberSqrt_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_cec50(
            typer,
            TyperTest_Monotonicity_Operation_NumberSqrt_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberSqrt_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberSqrt(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberSqrt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberSqrt_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberSqrt_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberSqrt_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberSqrt_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_57f2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberSqrt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            unique_ptr_57f2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberSqrt_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberSqrt_Test>::internal_new_9d1a0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberSqrt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberTan_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberTan_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberTan_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberTan_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberTan_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberTan_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberTan_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberTan_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberTan_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberTan_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberTan_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberTan_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberTan_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberTan_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberTan_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_b3df2(
            typer,
            TyperTest_Monotonicity_Operation_NumberTan_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberTan_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberTan(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberTan_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberTan_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberTan_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberTan_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberTan_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_7085_d7085);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberTan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            __Cr_unique_ptr_7085_d7085::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberTan_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberTan_Test>::internal_new_e072c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberTan_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberTanh_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberTanh_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberTanh_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberTanh_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberTanh_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberTanh_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberTanh_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberTanh_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberTanh_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberTanh_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberTanh_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberTanh_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberTanh_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberTanh_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberTanh_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_fa318(
            typer,
            TyperTest_Monotonicity_Operation_NumberTanh_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberTanh_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberTanh(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberTanh_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberTanh_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberTanh_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberTanh_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberTanh_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_42d2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberTanh".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            unique_ptr_42d2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberTanh_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberTanh_Test>::internal_new_0a2a6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberTanh_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberToBoolean_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberToBoolean_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberToBoolean_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberToBoolean_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberToBoolean_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberToBoolean_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberToBoolean_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_Operation_NumberToBoolean_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberToBoolean_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberToBoolean_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberToBoolean_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberToBoolean_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberToBoolean_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberToBoolean_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberToBoolean_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_1b2eb(
            typer,
            TyperTest_Monotonicity_Operation_NumberToBoolean_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberToBoolean_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberToBoolean(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberToBoolean_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberToBoolean_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberToBoolean_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberToBoolean_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberToBoolean_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2304);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberToBoolean".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            unique_ptr_2304::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberToBoolean_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberToBoolean_Test>::internal_new_4efd6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberToBoolean_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberToInt32_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberToInt32_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberToInt32_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberToInt32_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberToInt32_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberToInt32_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberToInt32_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberToInt32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberToInt32_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberToInt32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberToInt32_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberToInt32_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberToInt32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberToInt32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberToInt32_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_8cb14(
            typer,
            TyperTest_Monotonicity_Operation_NumberToInt32_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberToInt32_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberToInt32(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberToInt32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberToInt32_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberToInt32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberToInt32_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberToInt32_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_49a9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberToInt32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            unique_ptr_49a9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberToInt32_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberToInt32_Test>::internal_new_f86c4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberToInt32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberToString_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberToString_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberToString_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberToString_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberToString_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberToString_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberToString_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberToString_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberToString_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberToString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberToString_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberToString_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberToString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberToString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberToString_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_789a6(
            typer,
            TyperTest_Monotonicity_Operation_NumberToString_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberToString_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberToString(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberToString_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberToString_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberToString_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberToString_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberToString_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_594b_b594b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberToString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            __Cr_unique_ptr_594b_b594b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberToString_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberToString_Test>::internal_new_ed981(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberToString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberToUint32_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberToUint32_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberToUint32_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberToUint32_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberToUint32_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberToUint32_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberToUint32_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberToUint32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberToUint32_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberToUint32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberToUint32_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberToUint32_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberToUint32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberToUint32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberToUint32_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_5aac7(
            typer,
            TyperTest_Monotonicity_Operation_NumberToUint32_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberToUint32_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberToUint32(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberToUint32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberToUint32_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberToUint32_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberToUint32_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberToUint32_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5397);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberToUint32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            unique_ptr_5397::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberToUint32_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberToUint32_Test>::internal_new_d3492(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberToUint32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_25e76(
            typer,
            TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberToUint8Clamped(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_dc5f_1e0653f432cddc5f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberToUint8Clamped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            __Cr_unique_ptr_dc5f_1e0653f432cddc5f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test>,
                >(TestFactoryImpl::<
                    TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test,
                >::internal_new_ac7ae());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberTrunc_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberTrunc_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberTrunc_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberTrunc_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberTrunc_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberTrunc_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberTrunc_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberTrunc_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberTrunc_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberTrunc_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberTrunc_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberTrunc_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberTrunc_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberTrunc_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberTrunc_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_8eaa9<*mut Type, Type>);
        __Cr_function_8eaa9::<*mut Type, Type>::__Cr_ctor_Lambda_void_Lambda_647_7a55e(
            typer,
            TyperTest_Monotonicity_Operation_NumberTrunc_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestUnaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_8eaa9::<*mut Type, Type>::__Cr_new_function_fn_ref_1b3eb(typer)).0,
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberTrunc_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type) -> Type {
        OperationTyper::NumberTrunc(&raw mut (*(*this).this_).base.operation_typer_, type1)
    }
}

impl TyperTest_Monotonicity_Operation_NumberTrunc_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberTrunc_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberTrunc_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberTrunc_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberTrunc_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7a67);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberTrunc".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                572,
            ),
            unique_ptr_7a67::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberTrunc_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberTrunc_Test>::internal_new_fbd60(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberTrunc_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberShiftRight_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberShiftRight_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberShiftLeft_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberShiftLeft_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberSubtract_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberSubtract_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberPow_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberPow_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberDivide_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberDivide_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberMin_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberMin_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberAtan2_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberAtan2_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberImul_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberImul_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberMax_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberMax_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberMultiply_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberMultiply_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberAdd_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberAdd_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberModulus_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_NumberModulus_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberAdd_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberAdd_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAdd_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAdd_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAdd_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAdd_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAdd_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAdd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberAdd_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberAdd_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberAdd_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberAdd_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_a6934(
            typer,
            TyperTest_Monotonicity_Operation_NumberAdd_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Number(),
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberAdd_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::NumberAdd(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}

impl TyperTest_Monotonicity_Operation_NumberAdd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberAdd_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberAdd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberAdd_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberAdd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dc3c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            unique_ptr_dc3c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberAdd_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberAdd_Test>::internal_new_ff980(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberAtan2_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberAtan2_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAtan2_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAtan2_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAtan2_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAtan2_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAtan2_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberAtan2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberAtan2_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberAtan2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberAtan2_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberAtan2_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberAtan2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberAtan2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberAtan2_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_07a10(
            typer,
            TyperTest_Monotonicity_Operation_NumberAtan2_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Number(),
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberAtan2_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::NumberAtan2(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}

impl TyperTest_Monotonicity_Operation_NumberAtan2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberAtan2_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberAtan2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberAtan2_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberAtan2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5844);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberAtan2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            unique_ptr_5844::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberAtan2_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberAtan2_Test>::internal_new_9b2e5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberAtan2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_e078a(
            typer,
            TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Number(),
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::NumberBitwiseAnd(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}

impl TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_7a88_f7a88);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberBitwiseAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            __Cr_unique_ptr_7a88_f7a88::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test>::internal_new_17546(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_9541e(
            typer,
            TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Number(),
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::NumberBitwiseOr(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}

impl TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2fbd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberBitwiseOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            unique_ptr_2fbd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test>::internal_new_3106c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_22237(
            typer,
            TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Number(),
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::NumberBitwiseXor(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}

impl TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f1f0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberBitwiseXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            unique_ptr_f1f0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test>::internal_new_cb4e1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberDivide_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberDivide_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberDivide_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberDivide_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberDivide_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberDivide_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberDivide_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberDivide_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberDivide_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberDivide_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberDivide_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberDivide_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberDivide_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberDivide_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberDivide_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_88c1a(
            typer,
            TyperTest_Monotonicity_Operation_NumberDivide_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Number(),
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberDivide_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::NumberDivide(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}

impl TyperTest_Monotonicity_Operation_NumberDivide_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberDivide_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberDivide_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberDivide_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberDivide_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_051a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberDivide".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            unique_ptr_051a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberDivide_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberDivide_Test>::internal_new_2db6e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberDivide_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberImul_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberImul_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberImul_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberImul_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberImul_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberImul_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberImul_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberImul_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberImul_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberImul_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberImul_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberImul_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberImul_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberImul_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberImul_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_648f7(
            typer,
            TyperTest_Monotonicity_Operation_NumberImul_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Number(),
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberImul_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::NumberImul(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}

impl TyperTest_Monotonicity_Operation_NumberImul_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberImul_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberImul_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberImul_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberImul_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b9bd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberImul".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            unique_ptr_b9bd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberImul_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberImul_Test>::internal_new_e5f6f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberImul_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberMax_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberMax_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberMax_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberMax_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberMax_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberMax_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberMax_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberMax_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberMax_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberMax_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberMax_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberMax_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberMax_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberMax_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberMax_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_53994(
            typer,
            TyperTest_Monotonicity_Operation_NumberMax_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Number(),
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberMax_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::NumberMax(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}

impl TyperTest_Monotonicity_Operation_NumberMax_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberMax_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberMax_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberMax_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberMax_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9b47);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberMax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            unique_ptr_9b47::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberMax_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberMax_Test>::internal_new_3ed5d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberMax_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberMin_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberMin_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberMin_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberMin_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberMin_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberMin_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberMin_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberMin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberMin_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberMin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberMin_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberMin_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberMin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberMin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberMin_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_59803(
            typer,
            TyperTest_Monotonicity_Operation_NumberMin_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Number(),
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberMin_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::NumberMin(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}

impl TyperTest_Monotonicity_Operation_NumberMin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberMin_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberMin_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberMin_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberMin_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0cfe);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberMin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            unique_ptr_0cfe::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberMin_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberMin_Test>::internal_new_d2bcb(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberMin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberModulus_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberModulus_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberModulus_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberModulus_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberModulus_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberModulus_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberModulus_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberModulus_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberModulus_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberModulus_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberModulus_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberModulus_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberModulus_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberModulus_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberModulus_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_68cda(
            typer,
            TyperTest_Monotonicity_Operation_NumberModulus_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Number(),
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberModulus_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::NumberModulus(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}

impl TyperTest_Monotonicity_Operation_NumberModulus_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberModulus_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberModulus_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberModulus_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberModulus_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6a74);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberModulus".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            unique_ptr_6a74::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberModulus_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberModulus_Test>::internal_new_67f9c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberModulus_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberMultiply_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberMultiply_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberMultiply_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberMultiply_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberMultiply_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberMultiply_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberMultiply_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberMultiply_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberMultiply_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberMultiply_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberMultiply_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberMultiply_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberMultiply_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberMultiply_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberMultiply_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_bd0f3(
            typer,
            TyperTest_Monotonicity_Operation_NumberMultiply_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Number(),
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberMultiply_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::NumberMultiply(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}

impl TyperTest_Monotonicity_Operation_NumberMultiply_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberMultiply_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberMultiply_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberMultiply_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberMultiply_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eab9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberMultiply".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            unique_ptr_eab9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberMultiply_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberMultiply_Test>::internal_new_1b362(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberMultiply_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberPow_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberPow_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberPow_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberPow_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberPow_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberPow_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberPow_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberPow_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberPow_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberPow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberPow_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberPow_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberPow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberPow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberPow_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_d1ac7(
            typer,
            TyperTest_Monotonicity_Operation_NumberPow_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Number(),
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberPow_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::NumberPow(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}

impl TyperTest_Monotonicity_Operation_NumberPow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberPow_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberPow_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberPow_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberPow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_57c2_d57c2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberPow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            __Cr_unique_ptr_57c2_d57c2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberPow_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberPow_Test>::internal_new_afc21(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberPow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberShiftLeft_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberShiftLeft_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberShiftLeft_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberShiftLeft_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberShiftLeft_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberShiftLeft_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberShiftLeft_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_Operation_NumberShiftLeft_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberShiftLeft_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberShiftLeft_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberShiftLeft_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberShiftLeft_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberShiftLeft_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberShiftLeft_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberShiftLeft_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_97302(
            typer,
            TyperTest_Monotonicity_Operation_NumberShiftLeft_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Number(),
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberShiftLeft_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::NumberShiftLeft(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}

impl TyperTest_Monotonicity_Operation_NumberShiftLeft_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberShiftLeft_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberShiftLeft_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberShiftLeft_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberShiftLeft_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b332);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberShiftLeft".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            unique_ptr_b332::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberShiftLeft_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberShiftLeft_Test>::internal_new_2a031(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberShiftLeft_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_14ea7(
            typer,
            TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Number(),
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::NumberShiftRightLogical(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}

impl TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8d71);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberShiftRightLogical".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            unique_ptr_8d71::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test>,
                >(TestFactoryImpl::<
                    TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test,
                >::internal_new_e8514());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberShiftRight_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberShiftRight_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberShiftRight_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberShiftRight_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberShiftRight_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberShiftRight_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberShiftRight_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_Operation_NumberShiftRight_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberShiftRight_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberShiftRight_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberShiftRight_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberShiftRight_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberShiftRight_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberShiftRight_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberShiftRight_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_2f789(
            typer,
            TyperTest_Monotonicity_Operation_NumberShiftRight_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Number(),
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberShiftRight_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::NumberShiftRight(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}

impl TyperTest_Monotonicity_Operation_NumberShiftRight_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberShiftRight_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberShiftRight_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberShiftRight_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberShiftRight_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c805);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberShiftRight".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            unique_ptr_c805::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberShiftRight_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberShiftRight_Test>::internal_new_8f45d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberShiftRight_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberSubtract_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_NumberSubtract_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSubtract_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSubtract_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSubtract_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSubtract_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSubtract_Test),
    pub Setup:
        unsafe fn(*mut TyperTest_Monotonicity_Operation_NumberSubtract_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_NumberSubtract_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_NumberSubtract_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_NumberSubtract_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_NumberSubtract_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_NumberSubtract_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_NumberSubtract_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_NumberSubtract_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_5458e(
            typer,
            TyperTest_Monotonicity_Operation_NumberSubtract_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Number(),
                Type::Number(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_NumberSubtract_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::NumberSubtract(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}

impl TyperTest_Monotonicity_Operation_NumberSubtract_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_NumberSubtract_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_NumberSubtract_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_NumberSubtract_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_NumberSubtract_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cadc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_NumberSubtract".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                585,
            ),
            unique_ptr_cadc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Monotonicity_Operation_NumberSubtract_Test>>(
                    TestFactoryImpl::<TyperTest_Monotonicity_Operation_NumberSubtract_Test>::internal_new_e880e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_NumberSubtract_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_39b46(
            typer,
            TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Any(),
                Type::Any(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::SpeculativeAdditiveSafeIntegerAdd(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_789d_d789d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            __Cr_unique_ptr_789d_d789d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test>,
                >(TestFactoryImpl::<
                    TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test,
                >::internal_new_a28d6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_4ebb5(
            typer,
            TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test_TestBody_Lambda {
                this_: this,
            },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Any(),
                Type::Any(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::SpeculativeAdditiveSafeIntegerSubtract(
            &raw mut (*(*this).this_).base.operation_typer_,
            type1,
            type2,
        )
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_506a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            unique_ptr_506a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test>,
                >(TestFactoryImpl::<
                    TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test,
                >::internal_new_89b96());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_60e39(
            typer,
            TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Any(),
                Type::Any(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::SpeculativeNumberAdd(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c7e0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_SpeculativeNumberAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            unique_ptr_c7e0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test>,
                >(TestFactoryImpl::<
                    TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test,
                >::internal_new_95254());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_0a6db(
            typer,
            TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Any(),
                Type::Any(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::SpeculativeNumberBitwiseAnd(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_df56_1df56);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_SpeculativeNumberBitwiseAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            __Cr_unique_ptr_df56_1df56::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test>,
                >(TestFactoryImpl::<
                    TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test,
                >::internal_new_e58c1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_76596(
            typer,
            TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Any(),
                Type::Any(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::SpeculativeNumberBitwiseOr(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_742d_0742d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_SpeculativeNumberBitwiseOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            __Cr_unique_ptr_742d_0742d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test>,
                >(TestFactoryImpl::<
                    TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test,
                >::internal_new_114b9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_f90bf(
            typer,
            TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Any(),
                Type::Any(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::SpeculativeNumberBitwiseXor(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_003b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_SpeculativeNumberBitwiseXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            unique_ptr_003b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test>,
                >(TestFactoryImpl::<
                    TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test,
                >::internal_new_d85ec());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_12180(
            typer,
            TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Any(),
                Type::Any(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::SpeculativeNumberDivide(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9c0f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_SpeculativeNumberDivide".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            unique_ptr_9c0f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test>,
                >(TestFactoryImpl::<
                    TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test,
                >::internal_new_e9753());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_9d384(
            typer,
            TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Any(),
                Type::Any(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::SpeculativeNumberModulus(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c81b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_SpeculativeNumberModulus".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            unique_ptr_c81b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test>,
                >(TestFactoryImpl::<
                    TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test,
                >::internal_new_6cb8d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_6d7a0(
            typer,
            TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Any(),
                Type::Any(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::SpeculativeNumberMultiply(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1fef_71fef);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_SpeculativeNumberMultiply".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            __Cr_unique_ptr_1fef_71fef::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test>,
                >(TestFactoryImpl::<
                    TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test,
                >::internal_new_b9493());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_070b3(
            typer,
            TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Any(),
                Type::Any(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::SpeculativeNumberPow(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3177);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_SpeculativeNumberPow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            unique_ptr_3177::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test>,
                >(TestFactoryImpl::<
                    TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test,
                >::internal_new_5d88f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_4aa7c(
            typer,
            TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Any(),
                Type::Any(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::SpeculativeNumberShiftLeft(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3218);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_SpeculativeNumberShiftLeft".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            unique_ptr_3218::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test>,
                >(TestFactoryImpl::<
                    TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test,
                >::internal_new_ed862());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_86b4c(
            typer,
            TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Any(),
                Type::Any(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::SpeculativeNumberShiftRightLogical(
            &raw mut (*(*this).this_).base.operation_typer_,
            type1,
            type2,
        )
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bd3b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_SpeculativeNumberShiftRightLogical".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            unique_ptr_bd3b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test>,
                >(TestFactoryImpl::<
                    TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test,
                >::internal_new_8e51d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_6afaa(
            typer,
            TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Any(),
                Type::Any(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::SpeculativeNumberShiftRight(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4aa7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_SpeculativeNumberShiftRight".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            unique_ptr_4aa7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test>,
                >(TestFactoryImpl::<
                    TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test,
                >::internal_new_832bf());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_5317b(
            typer,
            TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Any(),
                Type::Any(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::SpeculativeNumberSubtract(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_0047_00047);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_SpeculativeNumberSubtract".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            __Cr_unique_ptr_0047_00047::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test>,
                >(TestFactoryImpl::<
                    TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test,
                >::internal_new_45899());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_9042b(
            typer,
            TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Any(),
                Type::Any(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::SpeculativeSmallIntegerAdd(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9fbb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_SpeculativeSmallIntegerAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            unique_ptr_9fbb::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test>,
                >(TestFactoryImpl::<
                    TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test,
                >::internal_new_afc1a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test),
    pub delete: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test),
    pub Setup: unsafe fn(
        *mut TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test_vtable {
        destroy: TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_40bbb(
            typer,
            TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test_TestBody_Lambda { this_: this },
        );
        let _typer = rt::guard(typer);
        for _ in 0..(*this).base.kRepetitions {
            TyperTest::TestBinaryMonotonicity(
                this as *mut TyperTest,
                &mut rt::scoped(__Cr_function_fn_e82cf::__Cr_new_function_fn_ref_b3bd9(typer)).0,
                Type::Any(),
                Type::Any(),
            );
        }
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::SpeculativeSmallIntegerSubtract(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}

impl TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test_test_info_() {
    *TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b3a1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Monotonicity_Operation_SpeculativeSmallIntegerSubtract".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TyperTest(),
            SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                598,
            ),
            unique_ptr_b3a1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test>,
                >(TestFactoryImpl::<
                    TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test,
                >::internal_new_cb98d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Manual_Operation_NumberMax_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Manual_Operation_NumberMax_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Manual_Operation_NumberMax_Test),
    pub delete: unsafe fn(*mut TyperTest_Manual_Operation_NumberMax_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Manual_Operation_NumberMax_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Manual_Operation_NumberMax_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Manual_Operation_NumberMax_Test),
    pub Setup: unsafe fn(*mut TyperTest_Manual_Operation_NumberMax_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Manual_Operation_NumberMax_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Manual_Operation_NumberMax_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Manual_Operation_NumberMax_Test_vtable {
        destroy: TyperTest_Manual_Operation_NumberMax_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Manual_Operation_NumberMax_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Manual_Operation_NumberMax_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Manual_Operation_NumberMax_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(t, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_9f7e4(
            t,
            TyperTest_Manual_Operation_NumberMax_Test_TestBody_Lambda { this_: this },
        );
        let _t = rt::guard(t);
        let zero = Type::Constant(0.0, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone));
        let zero_or_minuszero = Type::Union(
            zero,
            Type::MinusZero(),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let dot_five =
            Type::Constant(0.5, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone));
        let a = __Cr_function_fn_e82cf::__Cr_call_T_T_const_9d2b7(t, Type::MinusZero(), Type::MinusZero());
        rt::check!(Type::Is(&Type::MinusZero(), a), V8_Fatal, c"Type::MinusZero().Is(a)");
        let b = __Cr_function_fn_e82cf::__Cr_call_T_T_const_9d2b7(t, Type::MinusZero(), zero_or_minuszero);
        rt::check!(Type::Is(&Type::MinusZero(), b), V8_Fatal, c"Type::MinusZero().Is(b)");
        rt::check!(Type::Is(&raw const zero, b), V8_Fatal, c"zero.Is(b)");
        // Monotonicity.
        rt::check!(Type::Is(&raw const a, b), V8_Fatal, c"a.Is(b)");
        let c = __Cr_function_fn_e82cf::__Cr_call_T_T_const_9d2b7(t, zero_or_minuszero, Type::MinusZero());
        rt::check!(Type::Is(&Type::MinusZero(), c), V8_Fatal, c"Type::MinusZero().Is(c)");
        rt::check!(Type::Is(&raw const zero, c), V8_Fatal, c"zero.Is(c)");
        // Monotonicity.
        rt::check!(Type::Is(&raw const a, c), V8_Fatal, c"a.Is(c)");
        let d = __Cr_function_fn_e82cf::__Cr_call_T_T_const_9d2b7(t, zero_or_minuszero, zero_or_minuszero);
        rt::check!(Type::Is(&Type::MinusZero(), d), V8_Fatal, c"Type::MinusZero().Is(d)");
        rt::check!(Type::Is(&raw const zero, d), V8_Fatal, c"zero.Is(d)");
        // Monotonicity.
        rt::check!(Type::Is(&raw const b, d), V8_Fatal, c"b.Is(d)");
        // Monotonicity.
        rt::check!(Type::Is(&raw const c, d), V8_Fatal, c"c.Is(d)");
        let e = __Cr_function_fn_e82cf::__Cr_call_T_T_const_9d2b7(
            t,
            Type::MinusZero(),
            Type::Union(
                Type::MinusZero(),
                dot_five,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        rt::check!(Type::Is(&Type::MinusZero(), e), V8_Fatal, c"Type::MinusZero().Is(e)");
        rt::check!(Type::Is(&raw const dot_five, e), V8_Fatal, c"dot_five.Is(e)");
        // Monotonicity.
        rt::check!(Type::Is(&raw const a, e), V8_Fatal, c"a.Is(e)");
        let f = __Cr_function_fn_e82cf::__Cr_call_T_T_const_9d2b7(t, Type::MinusZero(), zero);
        rt::check!(Type::Is(&raw const zero, f), V8_Fatal, c"zero.Is(f)");
        // Monotonicity.
        rt::check!(Type::Is(&raw const f, b), V8_Fatal, c"f.Is(b)");
        let g = __Cr_function_fn_e82cf::__Cr_call_T_T_const_9d2b7(t, zero, Type::MinusZero());
        rt::check!(Type::Is(&raw const zero, g), V8_Fatal, c"zero.Is(g)");
        // Monotonicity.
        rt::check!(Type::Is(&raw const g, c), V8_Fatal, c"g.Is(c)");
        let h = __Cr_function_fn_e82cf::__Cr_call_T_T_const_9d2b7(t, Type::Signed32(), Type::MinusZero());
        rt::check!(Type::Is(&Type::MinusZero(), h), V8_Fatal, c"Type::MinusZero().Is(h)");
        let i = __Cr_function_fn_e82cf::__Cr_call_T_T_const_9d2b7(t, Type::Signed32(), zero_or_minuszero);
        // Monotonicity.
        rt::check!(Type::Is(&raw const h, i), V8_Fatal, c"h.Is(i)");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Manual_Operation_NumberMax_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Manual_Operation_NumberMax_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Manual_Operation_NumberMax_Test_test_info_() {
    *TyperTest_Manual_Operation_NumberMax_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_d3dd);
            <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Manual_Operation_NumberMax".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_TyperTest(),
                SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    601,
                ),
                SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    601,
                ),
                unique_ptr_d3dd::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Manual_Operation_NumberMax_Test>>(
                        TestFactoryImpl::<TyperTest_Manual_Operation_NumberMax_Test>::internal_new_f75bb(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TyperTest_Manual_Operation_NumberMax_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Manual_Operation_NumberMax_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Manual_Operation_NumberMax_Test,
}

impl TyperTest_Manual_Operation_NumberMax_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::NumberMax(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Manual_Operation_NumberMin_Test {
    pub base: TyperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Manual_Operation_NumberMin_Test_vtable {
    pub destroy: unsafe fn(*mut TyperTest_Manual_Operation_NumberMin_Test),
    pub delete: unsafe fn(*mut TyperTest_Manual_Operation_NumberMin_Test),
    pub SetUp: unsafe fn(*mut TyperTest_Manual_Operation_NumberMin_Test),
    pub TearDown: unsafe fn(*mut TyperTest_Manual_Operation_NumberMin_Test),
    pub TestBody: unsafe fn(*mut TyperTest_Manual_Operation_NumberMin_Test),
    pub Setup: unsafe fn(*mut TyperTest_Manual_Operation_NumberMin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TyperTest_Manual_Operation_NumberMin_Test_VTABLE: rt::Const<(
    rt::VTable<TyperTest_Manual_Operation_NumberMin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperTest_Manual_Operation_NumberMin_Test_vtable {
        destroy: TyperTest_Manual_Operation_NumberMin_Test::dtor,
        delete: |p0| unsafe {
            TyperTest_Manual_Operation_NumberMin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TyperTest_Manual_Operation_NumberMin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TyperTest_Manual_Operation_NumberMin_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(t, __Cr_function_fn_e82cf);
        __Cr_function_fn_e82cf::__Cr_ctor_Lambda_void_Lambda_647_5f228(
            t,
            TyperTest_Manual_Operation_NumberMin_Test_TestBody_Lambda { this_: this },
        );
        let _t = rt::guard(t);
        let zero = Type::Constant(0.0, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone));
        let zero_or_minuszero = Type::Union(
            zero,
            Type::MinusZero(),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let one = Type::Constant(1.0, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone));
        let minus_dot_five =
            Type::Constant(-0.5, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone));
        let a = __Cr_function_fn_e82cf::__Cr_call_T_T_const_9d2b7(t, Type::MinusZero(), Type::MinusZero());
        rt::check!(Type::Is(&Type::MinusZero(), a), V8_Fatal, c"Type::MinusZero().Is(a)");
        let b = __Cr_function_fn_e82cf::__Cr_call_T_T_const_9d2b7(t, Type::MinusZero(), zero_or_minuszero);
        rt::check!(Type::Is(&Type::MinusZero(), b), V8_Fatal, c"Type::MinusZero().Is(b)");
        rt::check!(Type::Is(&raw const zero, b), V8_Fatal, c"zero.Is(b)");
        // Monotonicity.
        rt::check!(Type::Is(&raw const a, b), V8_Fatal, c"a.Is(b)");
        let c = __Cr_function_fn_e82cf::__Cr_call_T_T_const_9d2b7(t, zero_or_minuszero, Type::MinusZero());
        rt::check!(Type::Is(&Type::MinusZero(), c), V8_Fatal, c"Type::MinusZero().Is(c)");
        rt::check!(Type::Is(&raw const zero, c), V8_Fatal, c"zero.Is(c)");
        // Monotonicity.
        rt::check!(Type::Is(&raw const a, c), V8_Fatal, c"a.Is(c)");
        let d = __Cr_function_fn_e82cf::__Cr_call_T_T_const_9d2b7(t, zero_or_minuszero, zero_or_minuszero);
        rt::check!(Type::Is(&Type::MinusZero(), d), V8_Fatal, c"Type::MinusZero().Is(d)");
        rt::check!(Type::Is(&raw const zero, d), V8_Fatal, c"zero.Is(d)");
        // Monotonicity.
        rt::check!(Type::Is(&raw const b, d), V8_Fatal, c"b.Is(d)");
        // Monotonicity.
        rt::check!(Type::Is(&raw const c, d), V8_Fatal, c"c.Is(d)");
        let e = __Cr_function_fn_e82cf::__Cr_call_T_T_const_9d2b7(
            t,
            Type::MinusZero(),
            Type::Union(
                Type::MinusZero(),
                minus_dot_five,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        rt::check!(Type::Is(&Type::MinusZero(), e), V8_Fatal, c"Type::MinusZero().Is(e)");
        rt::check!(Type::Is(&raw const minus_dot_five, e), V8_Fatal, c"minus_dot_five.Is(e)");
        // Monotonicity.
        rt::check!(Type::Is(&raw const a, e), V8_Fatal, c"a.Is(e)");
        let f = __Cr_function_fn_e82cf::__Cr_call_T_T_const_9d2b7(t, Type::MinusZero(), zero);
        rt::check!(Type::Is(&Type::MinusZero(), f), V8_Fatal, c"Type::MinusZero().Is(f)");
        // Monotonicity.
        rt::check!(Type::Is(&raw const f, b), V8_Fatal, c"f.Is(b)");
        let g = __Cr_function_fn_e82cf::__Cr_call_T_T_const_9d2b7(t, zero, Type::MinusZero());
        rt::check!(Type::Is(&Type::MinusZero(), g), V8_Fatal, c"Type::MinusZero().Is(g)");
        // Monotonicity.
        rt::check!(Type::Is(&raw const g, c), V8_Fatal, c"g.Is(c)");
        let h = __Cr_function_fn_e82cf::__Cr_call_T_T_const_9d2b7(t, one, Type::MinusZero());
        rt::check!(Type::Is(&Type::MinusZero(), h), V8_Fatal, c"Type::MinusZero().Is(h)");
        let i = __Cr_function_fn_e82cf::__Cr_call_T_T_const_9d2b7(t, Type::Signed32(), Type::MinusZero());
        rt::check!(Type::Is(&Type::MinusZero(), i), V8_Fatal, c"Type::MinusZero().Is(i)");
        let j = __Cr_function_fn_e82cf::__Cr_call_T_T_const_9d2b7(t, Type::Signed32(), zero_or_minuszero);
        // Monotonicity.
        rt::check!(Type::Is(&raw const i, j), V8_Fatal, c"i.Is(j)");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TyperTest::ctor(this as *mut TyperTest);
        *(this as *mut *const rt::Table) =
            &raw const TyperTest_Manual_Operation_NumberMin_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TyperTest_Manual_Operation_NumberMin_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TyperTest_Manual_Operation_NumberMin_Test_test_info_() {
    *TyperTest_Manual_Operation_NumberMin_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_d419);
            <basic_string<i8>>::ctor_0(t_1.p(), c"TyperTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Manual_Operation_NumberMin".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_TyperTest(),
                SuiteApiResolver::<TyperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    650,
                ),
                SuiteApiResolver::<TyperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(),
                    650,
                ),
                unique_ptr_d419::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<TyperTest_Manual_Operation_NumberMin_Test>>(
                        TestFactoryImpl::<TyperTest_Manual_Operation_NumberMin_Test>::internal_new_bd434(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TyperTest_Manual_Operation_NumberMin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TyperTest::dtor(this as *mut TyperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperTest_Manual_Operation_NumberMin_Test_TestBody_Lambda {
    pub this_: *mut TyperTest_Manual_Operation_NumberMin_Test,
}

impl TyperTest_Manual_Operation_NumberMin_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type1: Type, type2: Type) -> Type {
        OperationTyper::NumberMin(&raw mut (*(*this).this_).base.operation_typer_, type1, type2)
    }
}
