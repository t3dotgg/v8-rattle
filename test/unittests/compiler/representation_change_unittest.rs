// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/representation-change-unittest.cc

use crate::include::v8_internal::smi_values_are32_bits;
use crate::lib::memory::{
    UniquePtrRepresentationChangeTestBoolToBitConstantTest, UniquePtrRepresentationChangeTestMinusZeroCheckTest,
    UniquePtrRepresentationChangeTestNopsTest, UniquePtrRepresentationChangeTestSignednessInWord32Test,
    UniquePtrRepresentationChangeTestSingleChangesTest, UniquePtrRepresentationChangeTestToFloat32ConstantTest,
    UniquePtrRepresentationChangeTestToFloat64ConstantTest, UniquePtrRepresentationChangeTestToInt32ConstantTest,
    UniquePtrRepresentationChangeTestToInt64ConstantTest, UniquePtrRepresentationChangeTestToTaggedConstantTest,
    UniquePtrRepresentationChangeTestToUint32ConstantTest, UniquePtrRepresentationChangeTestTypeErrorsTest,
    UniquePtrRepresentationChangeTestWord64Test, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{check, check_eq, check_ne_2, cmp_eq_impl_ptr_2, v8_fatal};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineSemantic, MachineType};
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::CheckForMinusZeroMode;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::TruncateKind;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::{BoxedFloatMatcher, FloatMatcher, IntMatcher, ValueMatcher};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{OpEqualTo, OpEqualToF32, OpHash, OpHashF32, op_parameter};
use crate::src::compiler::representation_change::RepresentationChanger;
use crate::src::compiler::simplified_lowering_verifier::SimplifiedLoweringVerifier;
use crate::src::compiler::simplified_operator::{CheckMinusZeroParameters, check_minus_zero_parameters_of};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::type_cache::TypeCache;
use crate::src::compiler::use_info::{IdentifyZeros, Truncation, TypeCheckKind, UseInfo};
use crate::src::copies::base::logging::{cmp_eq_impl_ir_opcode_value, cmp_eq_impl_isize_isize};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::HandleScope;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone::Zone;
use crate::test_::common::value_helper::{ValueHelper, check_double_eq, check_float_eq};
use crate::test_::unittests::compiler::graph_and_builders::GraphAndBuilders;
use crate::test_::unittests::compiler::js_heap_broker_base::JSHeapBrokerTestBase;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_check_for_minus_zero_mode;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_representation_change_test;
use crate::test_::unittests::test_utils::{
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
    WithZoneMixinTestWithIsolate,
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
pub struct RepresentationChangerTester {
    pub base_graph_and_builders: GraphAndBuilders,
    pub base_js_heap_broker_test_base: JSHeapBrokerTestBase,
    pub isolate: *mut Isolate,
    pub javascript: JSOperatorBuilder,
    pub jsgraph: JSGraph,
    pub changer: RepresentationChanger,
}

impl RepresentationChangerTester {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        JSGraph::destroy(&raw mut (*this).jsgraph);
        JSHeapBrokerTestBase::destroy(&raw mut (*this).base_js_heap_broker_test_base);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, num_parameters: i32) {
        GraphAndBuilders::construct(this as *mut GraphAndBuilders, zone);
        JSHeapBrokerTestBase::construct(&raw mut (*this).base_js_heap_broker_test_base, isolate, zone);
        (*this).isolate = isolate;
        JSOperatorBuilder::construct(&raw mut (*this).javascript, zone);
        JSGraph::construct(
            &raw mut (*this).jsgraph,
            isolate,
            (*this).base_graph_and_builders.main_graph,
            &raw mut (*this).base_graph_and_builders.main_common,
            &raw mut (*this).javascript,
            &raw mut (*this).base_graph_and_builders.main_simplified,
            &raw mut (*this).base_graph_and_builders.main_machine,
        );
        RepresentationChanger::construct(
            &raw mut (*this).changer,
            &raw mut (*this).jsgraph,
            JSHeapBrokerTestBase::broker(&raw mut (*this).base_js_heap_broker_test_base),
            std::ptr::null_mut::<SimplifiedLoweringVerifier>(),
        );
        let s =
            TFGraph::new_node_2(Self::graph(this), CommonOperatorBuilder::start(Self::common(this), num_parameters));
        TFGraph::set_start(Self::graph(this), s);
    }

    #[inline]
    pub unsafe fn graph(this: *mut Self) -> *mut TFGraph { (*this).base_graph_and_builders.main_graph }

    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonOperatorBuilder {
        &raw mut (*this).base_graph_and_builders.main_common
    }

    #[inline]
    pub unsafe fn jsgraph(this: *mut Self) -> *mut JSGraph { &raw mut (*this).jsgraph }

    #[inline]
    pub unsafe fn changer(this: *mut Self) -> *mut RepresentationChanger { &raw mut (*this).changer }

    /// TODO(titzer): use ValueChecker / ValueUtil
    #[inline]
    pub unsafe fn check_int32_constant(this: *mut Self, n: *mut Node, expected: i32) {
        let m = IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::new(n);
        check!(m.base.has_resolved_value_2(), c"m.HasResolvedValue()");
        check_eq!(
            expected,
            *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&raw const m.base),
            c"expected == m.ResolvedValue()"
        );
    }

    #[inline]
    pub unsafe fn check_int64_constant(this: *mut Self, n: *mut Node, expected: isize) {
        let m = IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::new(n);
        check!(
            ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&raw const m.base),
            c"m.HasResolvedValue()"
        );
        let _cmp = cmp_eq_impl_isize_isize(
            expected,
            *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&raw const m.base),
        );
        rt::check!(_cmp, v8_fatal, c"expected == m.ResolvedValue()");
    }

    #[inline]
    pub unsafe fn check_uint32_constant(this: *mut Self, n: *mut Node, expected: u32) {
        let m = IntMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::new(n);
        check!(m.base.has_resolved_value_2(), c"m.HasResolvedValue()");
        check_eq!(
            expected as i32,
            *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&raw const m.base) as i32,
            c"static_cast<int>(expected) == static_cast<int>(m.ResolvedValue())"
        );
    }

    #[inline]
    pub unsafe fn check_float64_constant(this: *mut Self, n: *mut Node, expected: f64) {
        let m = BoxedFloatMatcher::new(n);
        check!(
            ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(&raw const m.base),
            c"m.HasResolvedValue()"
        );
        check_double_eq!(
            expected,
            BoxedFloatMatcher::scalar_value(&raw const m),
            c"DoubleWrapper(expected) == DoubleWrapper(m.ScalarValue())"
        );
    }

    #[inline]
    pub unsafe fn check_float32_constant(this: *mut Self, n: *mut Node, expected: f32) {
        let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::Float32Constant, Node::opcode(n));
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kFloat32Constant == n->opcode()");
        let fval = *op_parameter::<f32, OpEqualToF32, OpHashF32>(Node::op(n));
        check_float_eq!(expected, fval, c"FloatWrapper(expected) == FloatWrapper(fval)");
    }

    #[inline]
    pub unsafe fn check_number_constant(this: *mut Self, n: *mut Node, expected: f64) {
        let m = FloatMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::new(n);
        let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::NumberConstant, Node::opcode(n));
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kNumberConstant == n->opcode()");
        check!(
            ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(&raw const m.base),
            c"m.HasResolvedValue()"
        );
        check_double_eq!(
            expected,
            *ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(&raw const m.base),
            c"DoubleWrapper(expected) == DoubleWrapper(m.ResolvedValue())"
        );
    }

    #[inline]
    pub unsafe fn parameter(this: *mut Self, index: i32) -> *mut Node {
        let n = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::parameter(Self::common(this), index, std::ptr::null::<i8>()),
            TFGraph::start(Self::graph(this)),
        );
        NodeProperties::set_type(n, Type::any());
        n
    }

    #[inline]
    pub unsafe fn return_(this: *mut Self, input: *mut Node) -> *mut Node {
        let n = TFGraph::new_node_node_node_node_16(
            Self::graph(this),
            CommonOperatorBuilder::return_(Self::common(this), 1),
            MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, 0),
            input,
            TFGraph::start(Self::graph(this)),
            TFGraph::start(Self::graph(this)),
        );
        n
    }

    #[inline]
    pub unsafe fn check_type_error(
        this: *mut Self,
        from: MachineRepresentation,
        from_type: Type,
        to: MachineRepresentation,
    ) {
        (*Self::changer(this)).testing_type_errors = true;
        (*Self::changer(this)).type_error = false;
        let n = Self::parameter(this, 0);
        let use_ = Self::return_(this, n);
        let c = RepresentationChanger::get_representation_for(
            Self::changer(this),
            n,
            from,
            from_type,
            use_,
            UseInfo::new(to, Truncation::none(), TypeCheckKind::None, FeedbackSource::new()),
        );
        check!((*Self::changer(this)).type_error, c"changer()->type_error_");
        let _cmp = cmp_eq_impl_ptr_2::<Node>(n, c);
        rt::check!(_cmp, v8_fatal, c"n == c");
    }

    #[inline]
    pub unsafe fn check_nop(this: *mut Self, from: MachineRepresentation, from_type: Type, to: MachineRepresentation) {
        let n = Self::parameter(this, 0);
        let use_ = Self::return_(this, n);
        let c = RepresentationChanger::get_representation_for(
            Self::changer(this),
            n,
            from,
            from_type,
            use_,
            UseInfo::new(to, Truncation::none(), TypeCheckKind::None, FeedbackSource::new()),
        );
        let _cmp = cmp_eq_impl_ptr_2::<Node>(n, c);
        rt::check!(_cmp, v8_fatal, c"n == c");
    }
}

impl rt::Destroy for RepresentationChangerTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut RepresentationChangerTester) { RepresentationChangerTester::destroy(this) }
}

pub static MACHINE_TYPES: rt::Const<[MachineType; 11]> = rt::Const::new([
    MachineType { representation: MachineRepresentation::Float32, semantic: MachineSemantic::Number },
    MachineType { representation: MachineRepresentation::Float64, semantic: MachineSemantic::Number },
    MachineType { representation: MachineRepresentation::Word8, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word8, semantic: MachineSemantic::Uint32 },
    MachineType { representation: MachineRepresentation::Word16, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word16, semantic: MachineSemantic::Uint32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Uint32 },
    MachineType { representation: MachineRepresentation::Word64, semantic: MachineSemantic::Int64 },
    MachineType { representation: MachineRepresentation::Word64, semantic: MachineSemantic::Uint64 },
    MachineType { representation: MachineRepresentation::Tagged, semantic: MachineSemantic::Any },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl RepresentationChangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) = &raw const REPRESENTATION_CHANGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }

    #[inline]
    pub unsafe fn check_change(
        this: *mut Self,
        expected: IrOpcodeValue,
        from: MachineRepresentation,
        from_type: Type,
        use_info: UseInfo,
    ) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::object!(
            local_zone = Zone::construct(
                Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"CheckChange".as_ptr()
            )
        );
        rt::object!(r = RepresentationChangerTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), local_zone, 0));
        let n = RepresentationChangerTester::parameter(r, 0);
        let use_ = RepresentationChangerTester::return_(r, n);
        let c = RepresentationChanger::get_representation_for(
            RepresentationChangerTester::changer(r),
            n,
            from,
            from_type,
            use_,
            use_info,
        );
        check_ne_2!(c, n, c"c != n");
        let _cmp = cmp_eq_impl_ir_opcode_value(expected, Node::opcode(c));
        rt::check!(_cmp, v8_fatal, c"expected == c->opcode()");
        let _cmp = cmp_eq_impl_ptr_2::<Node>(n, Node::input_at(c, 0));
        rt::check!(_cmp, v8_fatal, c"n == c->InputAt(0)");
        if matches!(
            expected,
            IrOpcodeValue::CheckedFloat64ToInt32
                | IrOpcodeValue::CheckedFloat64ToInt64
                | IrOpcodeValue::CheckedTaggedToInt64
        ) {
            let mode: CheckForMinusZeroMode = if Type::maybe(&raw const from_type, Type::minus_zero()) {
                UseInfo::minus_zero_check(&raw const use_info)
            } else {
                CheckForMinusZeroMode::DontCheckForMinusZero
            };
            let _cmp = cmp_eq_impl_check_for_minus_zero_mode(
                mode,
                CheckMinusZeroParameters::mode(check_minus_zero_parameters_of(Node::op(c))),
            );
            rt::check!(_cmp, v8_fatal, c"mode == CheckMinusZeroParametersOf(c->op()).mode()");
        } else if matches!(expected, IrOpcodeValue::TruncateFloat64ToInt64) {
            check!(
                matches!(
                    *op_parameter::<TruncateKind, OpEqualTo<TruncateKind>, OpHash<TruncateKind>>(Node::op(c)),
                    TruncateKind::ArchitectureDefault
                ),
                c"TruncateKind::kArchitectureDefault == OpParameter<TruncateKind>(c->op())"
            );
        }
    }

    #[inline]
    pub unsafe fn check_change_machine_representation(
        this: *mut Self,
        expected: IrOpcodeValue,
        from: MachineRepresentation,
        from_type: Type,
        to: MachineRepresentation,
    ) {
        Self::check_change(
            this,
            expected,
            from,
            from_type,
            UseInfo::new(
                to,
                Truncation::any(IdentifyZeros::DistinguishZeros, false),
                TypeCheckKind::None,
                FeedbackSource::new(),
            ),
        );
    }

    #[inline]
    pub unsafe fn check_two_changes_with_use_info(
        this: *mut Self,
        expected2: IrOpcodeValue,
        expected1: IrOpcodeValue,
        from: MachineRepresentation,
        from_type: Type,
        to: MachineRepresentation,
        use_info: UseInfo,
    ) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::object!(
            local_zone = Zone::construct(
                Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"CheckTwoChanges".as_ptr()
            )
        );
        rt::object!(r = RepresentationChangerTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), local_zone, 0));
        let n = RepresentationChangerTester::parameter(r, 0);
        let use_ = RepresentationChangerTester::return_(r, n);
        let c1 = RepresentationChanger::get_representation_for(
            RepresentationChangerTester::changer(r),
            n,
            from,
            from_type,
            use_,
            use_info,
        );
        check_ne_2!(c1, n, c"c1 != n");
        let _cmp = cmp_eq_impl_ir_opcode_value(expected1, Node::opcode(c1));
        rt::check!(_cmp, v8_fatal, c"expected1 == c1->opcode()");
        if matches!(expected1, IrOpcodeValue::CheckedFloat64ToInt32 | IrOpcodeValue::CheckedFloat64ToInt64) {
            let mode: CheckForMinusZeroMode = if Type::maybe(&raw const from_type, Type::minus_zero()) {
                UseInfo::minus_zero_check(&raw const use_info)
            } else {
                CheckForMinusZeroMode::DontCheckForMinusZero
            };
            let _cmp = cmp_eq_impl_check_for_minus_zero_mode(
                mode,
                CheckMinusZeroParameters::mode(check_minus_zero_parameters_of(Node::op(c1))),
            );
            rt::check!(_cmp, v8_fatal, c"mode == CheckMinusZeroParametersOf(c1->op()).mode()");
        } else if matches!(expected1, IrOpcodeValue::TruncateFloat64ToInt64) {
            check!(
                matches!(
                    *op_parameter::<TruncateKind, OpEqualTo<TruncateKind>, OpHash<TruncateKind>>(Node::op(c1)),
                    TruncateKind::ArchitectureDefault
                ),
                c"TruncateKind::kArchitectureDefault == OpParameter<TruncateKind>(c1->op())"
            );
        }
        let c2 = Node::input_at(c1, 0);
        check_ne_2!(c2, n, c"c2 != n");
        let _cmp = cmp_eq_impl_ir_opcode_value(expected2, Node::opcode(c2));
        rt::check!(_cmp, v8_fatal, c"expected2 == c2->opcode()");
        let _cmp = cmp_eq_impl_ptr_2::<Node>(n, Node::input_at(c2, 0));
        rt::check!(_cmp, v8_fatal, c"n == c2->InputAt(0)");
    }

    #[inline]
    pub unsafe fn check_two_changes(
        this: *mut Self,
        expected2: IrOpcodeValue,
        expected1: IrOpcodeValue,
        from: MachineRepresentation,
        from_type: Type,
        to: MachineRepresentation,
    ) {
        Self::check_two_changes_with_use_info(
            this,
            expected2,
            expected1,
            from,
            from_type,
            to,
            UseInfo::new(to, Truncation::none(), TypeCheckKind::None, FeedbackSource::new()),
        );
    }

    #[inline]
    pub unsafe fn check_change_machine_representation_with_use_info(
        this: *mut Self,
        expected: IrOpcodeValue,
        from: MachineRepresentation,
        from_type: Type,
        to: MachineRepresentation,
        use_info: UseInfo,
    ) {
        Self::check_change(this, expected, from, from_type, use_info);
    }

    #[inline]
    pub unsafe fn test_minus_zero_check(this: *mut Self, expected: IrOpcodeValue, from_type: Type) {
        Self::check_change(
            this,
            expected,
            MachineRepresentation::Float64,
            from_type,
            UseInfo::checked_signed_small_as_word32(IdentifyZeros::DistinguishZeros, FeedbackSource::new()),
        );
        Self::check_change(
            this,
            expected,
            MachineRepresentation::Float64,
            from_type,
            UseInfo::checked_signed_small_as_word32(IdentifyZeros::IdentifyZeros, FeedbackSource::new()),
        );
        Self::check_change(
            this,
            expected,
            MachineRepresentation::Float64,
            from_type,
            UseInfo::checked_signed32_as_word32(IdentifyZeros::DistinguishZeros, FeedbackSource::new()),
        );
        Self::check_change(
            this,
            expected,
            MachineRepresentation::Float64,
            from_type,
            UseInfo::checked_signed32_as_word32(IdentifyZeros::DistinguishZeros, FeedbackSource::new()),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTestVtable {
    pub destroy: unsafe fn(*mut RepresentationChangeTest),
    pub delete: unsafe fn(*mut RepresentationChangeTest),
    pub set_up: unsafe fn(*mut RepresentationChangeTest),
    pub tear_down: unsafe fn(*mut RepresentationChangeTest),
    pub test_body: unsafe fn(*mut RepresentationChangeTest),
    pub setup: unsafe fn(*mut RepresentationChangeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REPRESENTATION_CHANGE_TEST_VTABLE: rt::Const<(rt::VTable<RepresentationChangeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RepresentationChangeTestVtable {
            destroy: RepresentationChangeTest::destroy,
            delete: |p0| unsafe {
                RepresentationChangeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTestBoolToBitConstantTest {
    pub base: RepresentationChangeTest,
}

impl RepresentationChangeTestBoolToBitConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = RepresentationChangerTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), 0));
        let true_node = JSGraph::true_constant(RepresentationChangerTester::jsgraph(r)).to_node_ptr();
        let true_use = RepresentationChangerTester::return_(r, true_node);
        let true_bit = RepresentationChanger::get_representation_for(
            RepresentationChangerTester::changer(r),
            true_node,
            MachineRepresentation::Tagged,
            Type::none(),
            true_use,
            UseInfo::new(MachineRepresentation::Bit, Truncation::none(), TypeCheckKind::None, FeedbackSource::new()),
        );
        RepresentationChangerTester::check_int32_constant(r, true_bit, 1);
        let false_node = JSGraph::false_constant(RepresentationChangerTester::jsgraph(r)).to_node_ptr();
        let false_use = RepresentationChangerTester::return_(r, false_node);
        let false_bit = RepresentationChanger::get_representation_for(
            RepresentationChangerTester::changer(r),
            false_node,
            MachineRepresentation::Tagged,
            Type::none(),
            false_use,
            UseInfo::new(MachineRepresentation::Bit, Truncation::none(), TypeCheckKind::None, FeedbackSource::new()),
        );
        RepresentationChangerTester::check_int32_constant(r, false_bit, 0);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRepresentationChangeTestBoolToBitConstantTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RepresentationChangeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BoolToBit_constant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    235,
                );
                t_2.live()
            },
            get_type_id_representation_change_test(),
            SuiteApiResolver::<RepresentationChangeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                235,
            ),
            SuiteApiResolver::<RepresentationChangeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                235,
            ),
            UniquePtrRepresentationChangeTestBoolToBitConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RepresentationChangeTestBoolToBitConstantTest>>(TestFactoryImplVtable::<RepresentationChangeTestBoolToBitConstantTest>::new_representation_change_test_bool_to_bit_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RepresentationChangeTestBoolToBitConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RepresentationChangeTest::construct(this as *mut RepresentationChangeTest);
        *(this as *mut *const rt::Table) =
            &raw const REPRESENTATION_CHANGE_TEST_BOOL_TO_BIT_CONSTANT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RepresentationChangeTest::destroy(this as *mut RepresentationChangeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTestBoolToBitConstantTestVtable {
    pub destroy: unsafe fn(*mut RepresentationChangeTestBoolToBitConstantTest),
    pub delete: unsafe fn(*mut RepresentationChangeTestBoolToBitConstantTest),
    pub set_up: unsafe fn(*mut RepresentationChangeTestBoolToBitConstantTest),
    pub tear_down: unsafe fn(*mut RepresentationChangeTestBoolToBitConstantTest),
    pub test_body: unsafe fn(*mut RepresentationChangeTestBoolToBitConstantTest),
    pub setup: unsafe fn(*mut RepresentationChangeTestBoolToBitConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REPRESENTATION_CHANGE_TEST_BOOL_TO_BIT_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<RepresentationChangeTestBoolToBitConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RepresentationChangeTestBoolToBitConstantTestVtable {
        destroy: RepresentationChangeTestBoolToBitConstantTest::destroy,
        delete: |p0| unsafe {
            RepresentationChangeTestBoolToBitConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RepresentationChangeTestBoolToBitConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTestToTaggedConstantTest {
    pub base: RepresentationChangeTest,
}

impl RepresentationChangeTestToTaggedConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = RepresentationChangerTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), 0));
        let range = ValueHelper::float64_vector();
        for i in rt::values(range.begin(), range.end()) {
            let n = JSGraph::constant_no_hole(RepresentationChangerTester::jsgraph(r), i);
            let use_ = RepresentationChangerTester::return_(r, n);
            let c = RepresentationChanger::get_representation_for(
                RepresentationChangerTester::changer(r),
                n,
                MachineRepresentation::Float64,
                Type::none(),
                use_,
                UseInfo::new(
                    MachineRepresentation::Tagged,
                    Truncation::none(),
                    TypeCheckKind::None,
                    FeedbackSource::new(),
                ),
            );
            RepresentationChangerTester::check_number_constant(r, c, i);
        }
        let range_2 = ValueHelper::int32_vector();
        for i in rt::values(range_2.begin(), range_2.end()) {
            let n = JSGraph::constant_no_hole(RepresentationChangerTester::jsgraph(r), i as f64);
            let use_ = RepresentationChangerTester::return_(r, n);
            let c = RepresentationChanger::get_representation_for(
                RepresentationChangerTester::changer(r),
                n,
                MachineRepresentation::Word32,
                Type::signed32(),
                use_,
                UseInfo::new(
                    MachineRepresentation::Tagged,
                    Truncation::none(),
                    TypeCheckKind::None,
                    FeedbackSource::new(),
                ),
            );
            RepresentationChangerTester::check_number_constant(r, c, i as f64);
        }
        let range_3 = ValueHelper::uint32_vector();
        for i in rt::values(range_3.begin(), range_3.end()) {
            let n = JSGraph::constant_no_hole(RepresentationChangerTester::jsgraph(r), i as f64);
            let use_ = RepresentationChangerTester::return_(r, n);
            let c = RepresentationChanger::get_representation_for(
                RepresentationChangerTester::changer(r),
                n,
                MachineRepresentation::Word32,
                Type::unsigned32(),
                use_,
                UseInfo::new(
                    MachineRepresentation::Tagged,
                    Truncation::none(),
                    TypeCheckKind::None,
                    FeedbackSource::new(),
                ),
            );
            RepresentationChangerTester::check_number_constant(r, c, i as f64);
        }
    }
}

pub static REPRESENTATION_CHANGE_TEST_TO_TAGGED_CONSTANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_representation_change_test_to_tagged_constant_test_test_info() {
    *REPRESENTATION_CHANGE_TEST_TO_TAGGED_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRepresentationChangeTestToTaggedConstantTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RepresentationChangeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ToTagged_constant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    253,
                );
                t_2.live()
            },
            get_type_id_representation_change_test(),
            SuiteApiResolver::<RepresentationChangeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                253,
            ),
            SuiteApiResolver::<RepresentationChangeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                253,
            ),
            UniquePtrRepresentationChangeTestToTaggedConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RepresentationChangeTestToTaggedConstantTest>>(TestFactoryImplVtable::<RepresentationChangeTestToTaggedConstantTest>::new_representation_change_test_to_tagged_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RepresentationChangeTestToTaggedConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RepresentationChangeTest::construct(this as *mut RepresentationChangeTest);
        *(this as *mut *const rt::Table) =
            &raw const REPRESENTATION_CHANGE_TEST_TO_TAGGED_CONSTANT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RepresentationChangeTest::destroy(this as *mut RepresentationChangeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTestToTaggedConstantTestVtable {
    pub destroy: unsafe fn(*mut RepresentationChangeTestToTaggedConstantTest),
    pub delete: unsafe fn(*mut RepresentationChangeTestToTaggedConstantTest),
    pub set_up: unsafe fn(*mut RepresentationChangeTestToTaggedConstantTest),
    pub tear_down: unsafe fn(*mut RepresentationChangeTestToTaggedConstantTest),
    pub test_body: unsafe fn(*mut RepresentationChangeTestToTaggedConstantTest),
    pub setup: unsafe fn(*mut RepresentationChangeTestToTaggedConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REPRESENTATION_CHANGE_TEST_TO_TAGGED_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<RepresentationChangeTestToTaggedConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RepresentationChangeTestToTaggedConstantTestVtable {
        destroy: RepresentationChangeTestToTaggedConstantTest::destroy,
        delete: |p0| unsafe {
            RepresentationChangeTestToTaggedConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RepresentationChangeTestToTaggedConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTestToFloat64ConstantTest {
    pub base: RepresentationChangeTest,
}

impl RepresentationChangeTestToFloat64ConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = RepresentationChangerTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), 0));
        let range = ValueHelper::float64_vector();
        for i in rt::values(range.begin(), range.end()) {
            let n = JSGraph::constant_no_hole(RepresentationChangerTester::jsgraph(r), i);
            let use_ = RepresentationChangerTester::return_(r, n);
            let c = RepresentationChanger::get_representation_for(
                RepresentationChangerTester::changer(r),
                n,
                MachineRepresentation::Tagged,
                Type::none(),
                use_,
                UseInfo::new(
                    MachineRepresentation::Float64,
                    Truncation::none(),
                    TypeCheckKind::None,
                    FeedbackSource::new(),
                ),
            );
            RepresentationChangerTester::check_float64_constant(r, c, i);
        }
        let range_2 = ValueHelper::int32_vector();
        for i in rt::values(range_2.begin(), range_2.end()) {
            let n = JSGraph::constant_no_hole(RepresentationChangerTester::jsgraph(r), i as f64);
            let use_ = RepresentationChangerTester::return_(r, n);
            let c = RepresentationChanger::get_representation_for(
                RepresentationChangerTester::changer(r),
                n,
                MachineRepresentation::Word32,
                Type::signed32(),
                use_,
                UseInfo::new(
                    MachineRepresentation::Float64,
                    Truncation::none(),
                    TypeCheckKind::None,
                    FeedbackSource::new(),
                ),
            );
            RepresentationChangerTester::check_float64_constant(r, c, i as f64);
        }
        let range_3 = ValueHelper::uint32_vector();
        for i in rt::values(range_3.begin(), range_3.end()) {
            let n = JSGraph::constant_no_hole(RepresentationChangerTester::jsgraph(r), i as f64);
            let use_ = RepresentationChangerTester::return_(r, n);
            let c = RepresentationChanger::get_representation_for(
                RepresentationChangerTester::changer(r),
                n,
                MachineRepresentation::Word32,
                Type::unsigned32(),
                use_,
                UseInfo::new(
                    MachineRepresentation::Float64,
                    Truncation::none(),
                    TypeCheckKind::None,
                    FeedbackSource::new(),
                ),
            );
            RepresentationChangerTester::check_float64_constant(r, c, i as f64);
        }
        let n = JSGraph::constant_no_hole(RepresentationChangerTester::jsgraph(r), 0.0);
        let use_ = RepresentationChangerTester::return_(r, n);
        let c = RepresentationChanger::get_representation_for(
            RepresentationChangerTester::changer(r),
            n,
            MachineRepresentation::Word64,
            Type::range_f64(0.0, 0.0, GraphAndBuilders::zone(r as *const GraphAndBuilders)),
            use_,
            UseInfo::new(
                MachineRepresentation::Float64,
                Truncation::none(),
                TypeCheckKind::None,
                FeedbackSource::new(),
            ),
        );
        RepresentationChangerTester::check_float64_constant(r, c, 0.0);
    }
}

pub static REPRESENTATION_CHANGE_TEST_TO_FLOAT64_CONSTANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_representation_change_test_to_float64_constant_test_test_info() {
    *REPRESENTATION_CHANGE_TEST_TO_FLOAT64_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRepresentationChangeTestToFloat64ConstantTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RepresentationChangeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ToFloat64_constant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    284,
                );
                t_2.live()
            },
            get_type_id_representation_change_test(),
            SuiteApiResolver::<RepresentationChangeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                284,
            ),
            SuiteApiResolver::<RepresentationChangeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                284,
            ),
            UniquePtrRepresentationChangeTestToFloat64ConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RepresentationChangeTestToFloat64ConstantTest>>(TestFactoryImplVtable::<RepresentationChangeTestToFloat64ConstantTest>::new_representation_change_test_to_float64_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RepresentationChangeTestToFloat64ConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RepresentationChangeTest::construct(this as *mut RepresentationChangeTest);
        *(this as *mut *const rt::Table) =
            &raw const REPRESENTATION_CHANGE_TEST_TO_FLOAT64_CONSTANT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RepresentationChangeTest::destroy(this as *mut RepresentationChangeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTestToFloat64ConstantTestVtable {
    pub destroy: unsafe fn(*mut RepresentationChangeTestToFloat64ConstantTest),
    pub delete: unsafe fn(*mut RepresentationChangeTestToFloat64ConstantTest),
    pub set_up: unsafe fn(*mut RepresentationChangeTestToFloat64ConstantTest),
    pub tear_down: unsafe fn(*mut RepresentationChangeTestToFloat64ConstantTest),
    pub test_body: unsafe fn(*mut RepresentationChangeTestToFloat64ConstantTest),
    pub setup: unsafe fn(*mut RepresentationChangeTestToFloat64ConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REPRESENTATION_CHANGE_TEST_TO_FLOAT64_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<RepresentationChangeTestToFloat64ConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RepresentationChangeTestToFloat64ConstantTestVtable {
        destroy: RepresentationChangeTestToFloat64ConstantTest::destroy,
        delete: |p0| unsafe {
            RepresentationChangeTestToFloat64ConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RepresentationChangeTestToFloat64ConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn is_float32_int32(val: i32) -> bool { val >= -(1 << 23) && val <= 1 << 23 }

pub unsafe fn is_float32_uint32(val: u32) -> bool { val <= 1 << 23 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTestToFloat32ConstantTest {
    pub base: RepresentationChangeTest,
}

impl RepresentationChangeTestToFloat32ConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = RepresentationChangerTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), 0));
        let range = ValueHelper::float32_vector();
        for at_1 in rt::each(range.begin(), range.end()) {
            let i = *at_1 as f64;
            let n = JSGraph::constant_no_hole(RepresentationChangerTester::jsgraph(r), i);
            let use_ = RepresentationChangerTester::return_(r, n);
            let c = RepresentationChanger::get_representation_for(
                RepresentationChangerTester::changer(r),
                n,
                MachineRepresentation::Tagged,
                Type::none(),
                use_,
                UseInfo::new(
                    MachineRepresentation::Float32,
                    Truncation::none(),
                    TypeCheckKind::None,
                    FeedbackSource::new(),
                ),
            );
            RepresentationChangerTester::check_float32_constant(r, c, i as f32);
        }
        let range_2 = ValueHelper::int32_vector();
        for i in rt::values(range_2.begin(), range_2.end()) {
            if !is_float32_int32(i) {
                continue;
            }
            let n = JSGraph::constant_no_hole(RepresentationChangerTester::jsgraph(r), i as f64);
            let use_ = RepresentationChangerTester::return_(r, n);
            let c = RepresentationChanger::get_representation_for(
                RepresentationChangerTester::changer(r),
                n,
                MachineRepresentation::Word32,
                Type::signed32(),
                use_,
                UseInfo::new(
                    MachineRepresentation::Float32,
                    Truncation::none(),
                    TypeCheckKind::None,
                    FeedbackSource::new(),
                ),
            );
            RepresentationChangerTester::check_float32_constant(r, c, i as f32);
        }
        let range_3 = ValueHelper::uint32_vector();
        for i in rt::values(range_3.begin(), range_3.end()) {
            if !is_float32_uint32(i) {
                continue;
            }
            let n = JSGraph::constant_no_hole(RepresentationChangerTester::jsgraph(r), i as f64);
            let use_ = RepresentationChangerTester::return_(r, n);
            let c = RepresentationChanger::get_representation_for(
                RepresentationChangerTester::changer(r),
                n,
                MachineRepresentation::Word32,
                Type::unsigned32(),
                use_,
                UseInfo::new(
                    MachineRepresentation::Float32,
                    Truncation::none(),
                    TypeCheckKind::None,
                    FeedbackSource::new(),
                ),
            );
            RepresentationChangerTester::check_float32_constant(r, c, i as f32);
        }
    }
}

pub static REPRESENTATION_CHANGE_TEST_TO_FLOAT32_CONSTANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_representation_change_test_to_float32_constant_test_test_info() {
    *REPRESENTATION_CHANGE_TEST_TO_FLOAT32_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRepresentationChangeTestToFloat32ConstantTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RepresentationChangeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ToFloat32_constant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    330,
                );
                t_2.live()
            },
            get_type_id_representation_change_test(),
            SuiteApiResolver::<RepresentationChangeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                330,
            ),
            SuiteApiResolver::<RepresentationChangeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                330,
            ),
            UniquePtrRepresentationChangeTestToFloat32ConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RepresentationChangeTestToFloat32ConstantTest>>(TestFactoryImplVtable::<RepresentationChangeTestToFloat32ConstantTest>::new_representation_change_test_to_float32_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RepresentationChangeTestToFloat32ConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RepresentationChangeTest::construct(this as *mut RepresentationChangeTest);
        *(this as *mut *const rt::Table) =
            &raw const REPRESENTATION_CHANGE_TEST_TO_FLOAT32_CONSTANT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RepresentationChangeTest::destroy(this as *mut RepresentationChangeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTestToFloat32ConstantTestVtable {
    pub destroy: unsafe fn(*mut RepresentationChangeTestToFloat32ConstantTest),
    pub delete: unsafe fn(*mut RepresentationChangeTestToFloat32ConstantTest),
    pub set_up: unsafe fn(*mut RepresentationChangeTestToFloat32ConstantTest),
    pub tear_down: unsafe fn(*mut RepresentationChangeTestToFloat32ConstantTest),
    pub test_body: unsafe fn(*mut RepresentationChangeTestToFloat32ConstantTest),
    pub setup: unsafe fn(*mut RepresentationChangeTestToFloat32ConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REPRESENTATION_CHANGE_TEST_TO_FLOAT32_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<RepresentationChangeTestToFloat32ConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RepresentationChangeTestToFloat32ConstantTestVtable {
        destroy: RepresentationChangeTestToFloat32ConstantTest::destroy,
        delete: |p0| unsafe {
            RepresentationChangeTestToFloat32ConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RepresentationChangeTestToFloat32ConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTestToInt32ConstantTest {
    pub base: RepresentationChangeTest,
}

impl RepresentationChangeTestToInt32ConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = RepresentationChangerTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), 0));
        let range = ValueHelper::int32_vector();
        for i in rt::values(range.begin(), range.end()) {
            let value = i as f64;
            let n = JSGraph::constant_no_hole(RepresentationChangerTester::jsgraph(r), value);
            NodeProperties::set_type(n, Type::constant(value, GraphAndBuilders::zone(r as *const GraphAndBuilders)));
            let use_ = RepresentationChangerTester::return_(r, n);
            let c = RepresentationChanger::get_representation_for(
                RepresentationChangerTester::changer(r),
                n,
                MachineRepresentation::Tagged,
                Type::signed32(),
                use_,
                UseInfo::new(
                    MachineRepresentation::Word32,
                    Truncation::none(),
                    TypeCheckKind::None,
                    FeedbackSource::new(),
                ),
            );
            RepresentationChangerTester::check_int32_constant(r, c, i);
        }
    }
}

pub static REPRESENTATION_CHANGE_TEST_TO_INT32_CONSTANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_representation_change_test_to_int32_constant_test_test_info() {
    *REPRESENTATION_CHANGE_TEST_TO_INT32_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRepresentationChangeTestToInt32ConstantTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RepresentationChangeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ToInt32_constant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    363,
                );
                t_2.live()
            },
            get_type_id_representation_change_test(),
            SuiteApiResolver::<RepresentationChangeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                363,
            ),
            SuiteApiResolver::<RepresentationChangeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                363,
            ),
            UniquePtrRepresentationChangeTestToInt32ConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RepresentationChangeTestToInt32ConstantTest>>(TestFactoryImplVtable::<RepresentationChangeTestToInt32ConstantTest>::new_representation_change_test_to_int32_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RepresentationChangeTestToInt32ConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RepresentationChangeTest::construct(this as *mut RepresentationChangeTest);
        *(this as *mut *const rt::Table) =
            &raw const REPRESENTATION_CHANGE_TEST_TO_INT32_CONSTANT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RepresentationChangeTest::destroy(this as *mut RepresentationChangeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTestToInt32ConstantTestVtable {
    pub destroy: unsafe fn(*mut RepresentationChangeTestToInt32ConstantTest),
    pub delete: unsafe fn(*mut RepresentationChangeTestToInt32ConstantTest),
    pub set_up: unsafe fn(*mut RepresentationChangeTestToInt32ConstantTest),
    pub tear_down: unsafe fn(*mut RepresentationChangeTestToInt32ConstantTest),
    pub test_body: unsafe fn(*mut RepresentationChangeTestToInt32ConstantTest),
    pub setup: unsafe fn(*mut RepresentationChangeTestToInt32ConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REPRESENTATION_CHANGE_TEST_TO_INT32_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<RepresentationChangeTestToInt32ConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RepresentationChangeTestToInt32ConstantTestVtable {
        destroy: RepresentationChangeTestToInt32ConstantTest::destroy,
        delete: |p0| unsafe {
            RepresentationChangeTestToInt32ConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RepresentationChangeTestToInt32ConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTestToUint32ConstantTest {
    pub base: RepresentationChangeTest,
}

impl RepresentationChangeTestToUint32ConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = RepresentationChangerTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), 0));
        let range = ValueHelper::uint32_vector();
        for i in rt::values(range.begin(), range.end()) {
            let value = i as f64;
            let n = JSGraph::constant_no_hole(RepresentationChangerTester::jsgraph(r), value);
            NodeProperties::set_type(n, Type::constant(value, GraphAndBuilders::zone(r as *const GraphAndBuilders)));
            let use_ = RepresentationChangerTester::return_(r, n);
            let c = RepresentationChanger::get_representation_for(
                RepresentationChangerTester::changer(r),
                n,
                MachineRepresentation::Tagged,
                Type::unsigned32(),
                use_,
                UseInfo::new(
                    MachineRepresentation::Word32,
                    Truncation::none(),
                    TypeCheckKind::None,
                    FeedbackSource::new(),
                ),
            );
            RepresentationChangerTester::check_uint32_constant(r, c, i);
        }
    }
}

pub static REPRESENTATION_CHANGE_TEST_TO_UINT32_CONSTANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_representation_change_test_to_uint32_constant_test_test_info() {
    *REPRESENTATION_CHANGE_TEST_TO_UINT32_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRepresentationChangeTestToUint32ConstantTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RepresentationChangeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ToUint32_constant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    379,
                );
                t_2.live()
            },
            get_type_id_representation_change_test(),
            SuiteApiResolver::<RepresentationChangeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                379,
            ),
            SuiteApiResolver::<RepresentationChangeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                379,
            ),
            UniquePtrRepresentationChangeTestToUint32ConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RepresentationChangeTestToUint32ConstantTest>>(TestFactoryImplVtable::<RepresentationChangeTestToUint32ConstantTest>::new_representation_change_test_to_uint32_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RepresentationChangeTestToUint32ConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RepresentationChangeTest::construct(this as *mut RepresentationChangeTest);
        *(this as *mut *const rt::Table) =
            &raw const REPRESENTATION_CHANGE_TEST_TO_UINT32_CONSTANT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RepresentationChangeTest::destroy(this as *mut RepresentationChangeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTestToUint32ConstantTestVtable {
    pub destroy: unsafe fn(*mut RepresentationChangeTestToUint32ConstantTest),
    pub delete: unsafe fn(*mut RepresentationChangeTestToUint32ConstantTest),
    pub set_up: unsafe fn(*mut RepresentationChangeTestToUint32ConstantTest),
    pub tear_down: unsafe fn(*mut RepresentationChangeTestToUint32ConstantTest),
    pub test_body: unsafe fn(*mut RepresentationChangeTestToUint32ConstantTest),
    pub setup: unsafe fn(*mut RepresentationChangeTestToUint32ConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REPRESENTATION_CHANGE_TEST_TO_UINT32_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<RepresentationChangeTestToUint32ConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RepresentationChangeTestToUint32ConstantTestVtable {
        destroy: RepresentationChangeTestToUint32ConstantTest::destroy,
        delete: |p0| unsafe {
            RepresentationChangeTestToUint32ConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RepresentationChangeTestToUint32ConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTestToInt64ConstantTest {
    pub base: RepresentationChangeTest,
}

impl RepresentationChangeTestToInt64ConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = RepresentationChangerTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), 0));
        let range = ValueHelper::int32_vector();
        for i in rt::values(range.begin(), range.end()) {
            let value = i as f64;
            let n = JSGraph::constant_no_hole(RepresentationChangerTester::jsgraph(r), value);
            NodeProperties::set_type(n, Type::constant(value, GraphAndBuilders::zone(r as *const GraphAndBuilders)));
            let use_ = RepresentationChangerTester::return_(r, n);
            let c = RepresentationChanger::get_representation_for(
                RepresentationChangerTester::changer(r),
                n,
                MachineRepresentation::Tagged,
                (*TypeCache::get()).safe_integer,
                use_,
                UseInfo::new(
                    MachineRepresentation::Word64,
                    Truncation::none(),
                    TypeCheckKind::None,
                    FeedbackSource::new(),
                ),
            );
            RepresentationChangerTester::check_int64_constant(r, c, i as isize);
        }
    }
}

pub static REPRESENTATION_CHANGE_TEST_TO_INT64_CONSTANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_representation_change_test_to_int64_constant_test_test_info() {
    *REPRESENTATION_CHANGE_TEST_TO_INT64_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRepresentationChangeTestToInt64ConstantTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RepresentationChangeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ToInt64_constant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    393,
                );
                t_2.live()
            },
            get_type_id_representation_change_test(),
            SuiteApiResolver::<RepresentationChangeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                393,
            ),
            SuiteApiResolver::<RepresentationChangeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                393,
            ),
            UniquePtrRepresentationChangeTestToInt64ConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RepresentationChangeTestToInt64ConstantTest>>(TestFactoryImplVtable::<RepresentationChangeTestToInt64ConstantTest>::new_representation_change_test_to_int64_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RepresentationChangeTestToInt64ConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RepresentationChangeTest::construct(this as *mut RepresentationChangeTest);
        *(this as *mut *const rt::Table) =
            &raw const REPRESENTATION_CHANGE_TEST_TO_INT64_CONSTANT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RepresentationChangeTest::destroy(this as *mut RepresentationChangeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTestToInt64ConstantTestVtable {
    pub destroy: unsafe fn(*mut RepresentationChangeTestToInt64ConstantTest),
    pub delete: unsafe fn(*mut RepresentationChangeTestToInt64ConstantTest),
    pub set_up: unsafe fn(*mut RepresentationChangeTestToInt64ConstantTest),
    pub tear_down: unsafe fn(*mut RepresentationChangeTestToInt64ConstantTest),
    pub test_body: unsafe fn(*mut RepresentationChangeTestToInt64ConstantTest),
    pub setup: unsafe fn(*mut RepresentationChangeTestToInt64ConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REPRESENTATION_CHANGE_TEST_TO_INT64_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<RepresentationChangeTestToInt64ConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RepresentationChangeTestToInt64ConstantTestVtable {
        destroy: RepresentationChangeTestToInt64ConstantTest::destroy,
        delete: |p0| unsafe {
            RepresentationChangeTestToInt64ConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RepresentationChangeTestToInt64ConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTestWord64Test {
    pub base: RepresentationChangeTest,
}

impl RepresentationChangeTestWord64Test {
    pub unsafe fn test_body(this: *mut Self) {
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeInt32ToInt64,
            MachineRepresentation::Word8,
            (*TypeCache::get()).int8,
            MachineRepresentation::Word64,
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeUint32ToUint64,
            MachineRepresentation::Word8,
            (*TypeCache::get()).uint8,
            MachineRepresentation::Word64,
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeInt32ToInt64,
            MachineRepresentation::Word16,
            (*TypeCache::get()).int16,
            MachineRepresentation::Word64,
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeUint32ToUint64,
            MachineRepresentation::Word16,
            (*TypeCache::get()).uint16,
            MachineRepresentation::Word64,
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeInt32ToInt64,
            MachineRepresentation::Word32,
            Type::signed32(),
            MachineRepresentation::Word64,
        );
        RepresentationChangeTest::check_change_machine_representation_with_use_info(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeInt32ToInt64,
            MachineRepresentation::Word32,
            Type::signed32_or_minus_zero(),
            MachineRepresentation::Word64,
            UseInfo::new(
                MachineRepresentation::Word64,
                Truncation::any(IdentifyZeros::IdentifyZeros, false),
                TypeCheckKind::None,
                FeedbackSource::new(),
            ),
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeUint32ToUint64,
            MachineRepresentation::Word32,
            Type::unsigned32(),
            MachineRepresentation::Word64,
        );
        RepresentationChangeTest::check_change_machine_representation_with_use_info(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeUint32ToUint64,
            MachineRepresentation::Word32,
            Type::unsigned32_or_minus_zero(),
            MachineRepresentation::Word64,
            UseInfo::new(
                MachineRepresentation::Word64,
                Truncation::any(IdentifyZeros::IdentifyZeros, false),
                TypeCheckKind::None,
                FeedbackSource::new(),
            ),
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::TruncateInt64ToInt32,
            MachineRepresentation::Word64,
            Type::signed32(),
            MachineRepresentation::Word32,
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::TruncateInt64ToInt32,
            MachineRepresentation::Word64,
            Type::unsigned32(),
            MachineRepresentation::Word32,
        );
        RepresentationChangeTest::check_change_machine_representation_with_use_info(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::TruncateInt64ToInt32,
            MachineRepresentation::Word64,
            (*TypeCache::get()).safe_integer,
            MachineRepresentation::Word32,
            UseInfo::truncating_word32(),
        );
        RepresentationChangeTest::check_change_machine_representation_with_use_info(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::CheckedInt64ToInt32,
            MachineRepresentation::Word64,
            (*TypeCache::get()).safe_integer,
            MachineRepresentation::Word32,
            UseInfo::checked_signed32_as_word32(IdentifyZeros::IdentifyZeros, FeedbackSource::new()),
        );
        RepresentationChangeTest::check_change_machine_representation_with_use_info(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::CheckedUint64ToInt32,
            MachineRepresentation::Word64,
            (*TypeCache::get()).positive_safe_integer,
            MachineRepresentation::Word32,
            UseInfo::checked_signed32_as_word32(IdentifyZeros::IdentifyZeros, FeedbackSource::new()),
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeFloat64ToInt64,
            MachineRepresentation::Float64,
            Type::signed32(),
            MachineRepresentation::Word64,
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeFloat64ToInt64,
            MachineRepresentation::Float64,
            Type::unsigned32(),
            MachineRepresentation::Word64,
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeFloat64ToInt64,
            MachineRepresentation::Float64,
            (*TypeCache::get()).safe_integer,
            MachineRepresentation::Word64,
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeFloat64ToInt64,
            MachineRepresentation::Float64,
            (*TypeCache::get()).double_representable_int64,
            MachineRepresentation::Word64,
        );
        RepresentationChangeTest::check_change_machine_representation_with_use_info(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeFloat64ToInt64,
            MachineRepresentation::Float64,
            (*TypeCache::get()).double_representable_int64,
            MachineRepresentation::Word64,
            UseInfo::checked_signed64_as_word64(IdentifyZeros::IdentifyZeros, FeedbackSource::new()),
        );
        RepresentationChangeTest::check_change_machine_representation_with_use_info(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::TruncateFloat64ToInt64,
            MachineRepresentation::Float64,
            (*TypeCache::get()).double_representable_int64_or_minus_zero,
            MachineRepresentation::Word64,
            UseInfo::word64(IdentifyZeros::IdentifyZeros),
        );
        RepresentationChangeTest::check_change_machine_representation_with_use_info(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::TruncateFloat64ToInt64,
            MachineRepresentation::Float64,
            (*TypeCache::get()).double_representable_int64_or_minus_zero,
            MachineRepresentation::Word64,
            UseInfo::checked_signed64_as_word64(IdentifyZeros::IdentifyZeros, FeedbackSource::new()),
        );
        RepresentationChangeTest::check_change_machine_representation_with_use_info(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::TruncateFloat64ToInt64,
            MachineRepresentation::Float64,
            (*TypeCache::get()).double_representable_int64_or_minus_zero,
            MachineRepresentation::Word64,
            UseInfo::new(
                MachineRepresentation::Word64,
                Truncation::any(IdentifyZeros::IdentifyZeros, false),
                TypeCheckKind::ArrayIndex,
                FeedbackSource::new(),
            ),
        );
        RepresentationChangeTest::check_change_machine_representation_with_use_info(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::CheckedFloat64ToInt64,
            MachineRepresentation::Float64,
            (*TypeCache::get()).double_representable_int64_or_minus_zero,
            MachineRepresentation::Word64,
            UseInfo::checked_signed64_as_word64(IdentifyZeros::DistinguishZeros, FeedbackSource::new()),
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeFloat64ToUint64,
            MachineRepresentation::Float64,
            (*TypeCache::get()).double_representable_uint64,
            MachineRepresentation::Word64,
        );
        RepresentationChangeTest::check_change_machine_representation_with_use_info(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::CheckedFloat64ToInt64,
            MachineRepresentation::Float64,
            Type::number(),
            MachineRepresentation::Word64,
            UseInfo::checked_signed64_as_word64(IdentifyZeros::IdentifyZeros, FeedbackSource::new()),
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeInt64ToFloat64,
            MachineRepresentation::Word64,
            Type::signed32(),
            MachineRepresentation::Float64,
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeInt64ToFloat64,
            MachineRepresentation::Word64,
            Type::unsigned32(),
            MachineRepresentation::Float64,
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeInt64ToFloat64,
            MachineRepresentation::Word64,
            (*TypeCache::get()).safe_integer,
            MachineRepresentation::Float64,
        );
        RepresentationChangeTest::check_two_changes(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeFloat32ToFloat64,
            IrOpcodeValue::ChangeFloat64ToInt64,
            MachineRepresentation::Float32,
            Type::signed32(),
            MachineRepresentation::Word64,
        );
        RepresentationChangeTest::check_two_changes(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeFloat32ToFloat64,
            IrOpcodeValue::ChangeFloat64ToInt64,
            MachineRepresentation::Float32,
            Type::unsigned32(),
            MachineRepresentation::Word64,
        );
        RepresentationChangeTest::check_two_changes(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeFloat32ToFloat64,
            IrOpcodeValue::ChangeFloat64ToInt64,
            MachineRepresentation::Float32,
            (*TypeCache::get()).double_representable_int64,
            MachineRepresentation::Word64,
        );
        RepresentationChangeTest::check_two_changes_with_use_info(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeFloat32ToFloat64,
            IrOpcodeValue::TruncateFloat64ToInt64,
            MachineRepresentation::Float32,
            (*TypeCache::get()).double_representable_int64_or_minus_zero,
            MachineRepresentation::Word64,
            UseInfo::word64(IdentifyZeros::IdentifyZeros),
        );
        RepresentationChangeTest::check_two_changes_with_use_info(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeFloat32ToFloat64,
            IrOpcodeValue::TruncateFloat64ToInt64,
            MachineRepresentation::Float32,
            (*TypeCache::get()).double_representable_int64_or_minus_zero,
            MachineRepresentation::Word64,
            UseInfo::checked_signed64_as_word64(IdentifyZeros::IdentifyZeros, FeedbackSource::new()),
        );
        RepresentationChangeTest::check_two_changes_with_use_info(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeFloat32ToFloat64,
            IrOpcodeValue::TruncateFloat64ToInt64,
            MachineRepresentation::Float32,
            (*TypeCache::get()).double_representable_int64_or_minus_zero,
            MachineRepresentation::Word64,
            UseInfo::new(
                MachineRepresentation::Word64,
                Truncation::any(IdentifyZeros::IdentifyZeros, false),
                TypeCheckKind::ArrayIndex,
                FeedbackSource::new(),
            ),
        );
        RepresentationChangeTest::check_two_changes_with_use_info(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeFloat32ToFloat64,
            IrOpcodeValue::CheckedFloat64ToInt64,
            MachineRepresentation::Float32,
            (*TypeCache::get()).double_representable_int64_or_minus_zero,
            MachineRepresentation::Word64,
            UseInfo::checked_signed64_as_word64(IdentifyZeros::DistinguishZeros, FeedbackSource::new()),
        );
        RepresentationChangeTest::check_two_changes(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeFloat32ToFloat64,
            IrOpcodeValue::ChangeFloat64ToUint64,
            MachineRepresentation::Float32,
            (*TypeCache::get()).double_representable_uint64,
            MachineRepresentation::Word64,
        );
        RepresentationChangeTest::check_two_changes_with_use_info(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeFloat32ToFloat64,
            IrOpcodeValue::CheckedFloat64ToInt64,
            MachineRepresentation::Float32,
            Type::number(),
            MachineRepresentation::Word64,
            UseInfo::checked_signed64_as_word64(IdentifyZeros::IdentifyZeros, FeedbackSource::new()),
        );
        RepresentationChangeTest::check_two_changes(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeInt64ToFloat64,
            IrOpcodeValue::TruncateFloat64ToFloat32,
            MachineRepresentation::Word64,
            Type::signed32(),
            MachineRepresentation::Float32,
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeTaggedToInt64,
            MachineRepresentation::Tagged,
            Type::signed32(),
            MachineRepresentation::Word64,
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeTaggedToInt64,
            MachineRepresentation::Tagged,
            Type::unsigned32(),
            MachineRepresentation::Word64,
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeTaggedToInt64,
            MachineRepresentation::Tagged,
            (*TypeCache::get()).safe_integer,
            MachineRepresentation::Word64,
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeTaggedToInt64,
            MachineRepresentation::Tagged,
            (*TypeCache::get()).double_representable_int64,
            MachineRepresentation::Word64,
        );
        RepresentationChangeTest::check_change_machine_representation_with_use_info(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeTaggedToInt64,
            MachineRepresentation::Tagged,
            (*TypeCache::get()).double_representable_int64,
            MachineRepresentation::Word64,
            UseInfo::checked_signed64_as_word64(IdentifyZeros::IdentifyZeros, FeedbackSource::new()),
        );
        RepresentationChangeTest::check_two_changes_with_use_info(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeTaggedToFloat64,
            IrOpcodeValue::TruncateFloat64ToInt64,
            MachineRepresentation::Tagged,
            (*TypeCache::get()).double_representable_int64_or_minus_zero,
            MachineRepresentation::Word64,
            UseInfo::word64(IdentifyZeros::IdentifyZeros),
        );
        RepresentationChangeTest::check_two_changes_with_use_info(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeTaggedToFloat64,
            IrOpcodeValue::TruncateFloat64ToInt64,
            MachineRepresentation::TaggedPointer,
            (*TypeCache::get()).double_representable_int64_or_minus_zero,
            MachineRepresentation::Word64,
            UseInfo::word64(IdentifyZeros::IdentifyZeros),
        );
        RepresentationChangeTest::check_two_changes_with_use_info(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeTaggedToFloat64,
            IrOpcodeValue::TruncateFloat64ToInt64,
            MachineRepresentation::Tagged,
            (*TypeCache::get()).double_representable_int64_or_minus_zero,
            MachineRepresentation::Word64,
            UseInfo::checked_signed64_as_word64(IdentifyZeros::IdentifyZeros, FeedbackSource::new()),
        );
        RepresentationChangeTest::check_two_changes_with_use_info(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeTaggedToFloat64,
            IrOpcodeValue::TruncateFloat64ToInt64,
            MachineRepresentation::TaggedPointer,
            (*TypeCache::get()).double_representable_int64_or_minus_zero,
            MachineRepresentation::Word64,
            UseInfo::checked_signed64_as_word64(IdentifyZeros::IdentifyZeros, FeedbackSource::new()),
        );
        RepresentationChangeTest::check_change_machine_representation_with_use_info(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::CheckedTaggedToInt64,
            MachineRepresentation::Tagged,
            (*TypeCache::get()).double_representable_int64_or_minus_zero,
            MachineRepresentation::Word64,
            UseInfo::checked_signed64_as_word64(IdentifyZeros::DistinguishZeros, FeedbackSource::new()),
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeTaggedSignedToInt64,
            MachineRepresentation::TaggedSigned,
            Type::signed_small(),
            MachineRepresentation::Word64,
        );
        RepresentationChangeTest::check_change_machine_representation_with_use_info(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::CheckedTaggedToInt64,
            MachineRepresentation::Tagged,
            Type::number(),
            MachineRepresentation::Word64,
            UseInfo::checked_signed64_as_word64(IdentifyZeros::IdentifyZeros, FeedbackSource::new()),
        );
        RepresentationChangeTest::check_change_machine_representation_with_use_info(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::CheckedTaggedToInt64,
            MachineRepresentation::TaggedPointer,
            Type::number(),
            MachineRepresentation::Word64,
            UseInfo::checked_signed64_as_word64(IdentifyZeros::IdentifyZeros, FeedbackSource::new()),
        );
        RepresentationChangeTest::check_two_changes(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::TruncateInt64ToInt32,
            IrOpcodeValue::ChangeInt31ToTaggedSigned,
            MachineRepresentation::Word64,
            Type::signed31(),
            MachineRepresentation::Tagged,
        );
        RepresentationChangeTest::check_two_changes(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::TruncateInt64ToInt32,
            IrOpcodeValue::ChangeInt32ToTagged,
            MachineRepresentation::Word64,
            Type::signed32(),
            MachineRepresentation::Tagged,
        );
        RepresentationChangeTest::check_two_changes(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::TruncateInt64ToInt32,
            IrOpcodeValue::ChangeUint32ToTagged,
            MachineRepresentation::Word64,
            Type::unsigned32(),
            MachineRepresentation::Tagged,
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeInt64ToTagged,
            MachineRepresentation::Word64,
            (*TypeCache::get()).safe_integer,
            MachineRepresentation::Tagged,
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeUint64ToTagged,
            MachineRepresentation::Word64,
            (*TypeCache::get()).positive_safe_integer,
            MachineRepresentation::Tagged,
        );
        RepresentationChangeTest::check_two_changes(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::TruncateInt64ToInt32,
            IrOpcodeValue::ChangeInt31ToTaggedSigned,
            MachineRepresentation::Word64,
            Type::signed31(),
            MachineRepresentation::TaggedSigned,
        );
        if smi_values_are32_bits() {
            RepresentationChangeTest::check_two_changes(
                this as *mut RepresentationChangeTest,
                IrOpcodeValue::TruncateInt64ToInt32,
                IrOpcodeValue::ChangeInt32ToTagged,
                MachineRepresentation::Word64,
                Type::signed32(),
                MachineRepresentation::TaggedSigned,
            );
        }
        RepresentationChangeTest::check_change_machine_representation_with_use_info(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::CheckedInt64ToTaggedSigned,
            MachineRepresentation::Word64,
            (*TypeCache::get()).safe_integer,
            MachineRepresentation::TaggedSigned,
            UseInfo::checked_signed_small_as_tagged_signed(FeedbackSource::new(), IdentifyZeros::DistinguishZeros),
        );
        RepresentationChangeTest::check_change_machine_representation_with_use_info(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::CheckedUint64ToTaggedSigned,
            MachineRepresentation::Word64,
            (*TypeCache::get()).positive_safe_integer,
            MachineRepresentation::TaggedSigned,
            UseInfo::checked_signed_small_as_tagged_signed(FeedbackSource::new(), IdentifyZeros::DistinguishZeros),
        );
        RepresentationChangeTest::check_two_changes(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeInt64ToFloat64,
            IrOpcodeValue::ChangeFloat64ToTaggedPointer,
            MachineRepresentation::Word64,
            (*TypeCache::get()).safe_integer,
            MachineRepresentation::TaggedPointer,
        );
    }
}

pub static REPRESENTATION_CHANGE_TEST_WORD64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_representation_change_test_word64_test_test_info() {
    *REPRESENTATION_CHANGE_TEST_WORD64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRepresentationChangeTestWord64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RepresentationChangeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Word64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    407,
                );
                t_2.live()
            },
            get_type_id_representation_change_test(),
            SuiteApiResolver::<RepresentationChangeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                407,
            ),
            SuiteApiResolver::<RepresentationChangeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                407,
            ),
            UniquePtrRepresentationChangeTestWord64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RepresentationChangeTestWord64Test>>(TestFactoryImplVtable::<RepresentationChangeTestWord64Test>::new_representation_change_test_word64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RepresentationChangeTestWord64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RepresentationChangeTest::construct(this as *mut RepresentationChangeTest);
        *(this as *mut *const rt::Table) =
            &raw const REPRESENTATION_CHANGE_TEST_WORD64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RepresentationChangeTest::destroy(this as *mut RepresentationChangeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTestWord64TestVtable {
    pub destroy: unsafe fn(*mut RepresentationChangeTestWord64Test),
    pub delete: unsafe fn(*mut RepresentationChangeTestWord64Test),
    pub set_up: unsafe fn(*mut RepresentationChangeTestWord64Test),
    pub tear_down: unsafe fn(*mut RepresentationChangeTestWord64Test),
    pub test_body: unsafe fn(*mut RepresentationChangeTestWord64Test),
    pub setup: unsafe fn(*mut RepresentationChangeTestWord64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REPRESENTATION_CHANGE_TEST_WORD64_TEST_VTABLE: rt::Const<(
    rt::VTable<RepresentationChangeTestWord64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RepresentationChangeTestWord64TestVtable {
        destroy: RepresentationChangeTestWord64Test::destroy,
        delete: |p0| unsafe {
            RepresentationChangeTestWord64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RepresentationChangeTestWord64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTestSingleChangesTest {
    pub base: RepresentationChangeTest,
}

impl RepresentationChangeTestSingleChangesTest {
    pub unsafe fn test_body(this: *mut Self) {
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeTaggedToBit,
            MachineRepresentation::Tagged,
            Type::boolean(),
            MachineRepresentation::Bit,
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeBitToTagged,
            MachineRepresentation::Bit,
            Type::boolean(),
            MachineRepresentation::Tagged,
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeInt31ToTaggedSigned,
            MachineRepresentation::Word32,
            Type::signed31(),
            MachineRepresentation::Tagged,
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeInt32ToTagged,
            MachineRepresentation::Word32,
            Type::signed32(),
            MachineRepresentation::Tagged,
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeUint32ToTagged,
            MachineRepresentation::Word32,
            Type::unsigned32(),
            MachineRepresentation::Tagged,
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeFloat64ToTagged,
            MachineRepresentation::Float64,
            Type::number(),
            MachineRepresentation::Tagged,
        );
        RepresentationChangeTest::check_two_changes(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeFloat64ToInt32,
            IrOpcodeValue::ChangeInt31ToTaggedSigned,
            MachineRepresentation::Float64,
            Type::signed31(),
            MachineRepresentation::Tagged,
        );
        RepresentationChangeTest::check_two_changes(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeFloat64ToInt32,
            IrOpcodeValue::ChangeInt32ToTagged,
            MachineRepresentation::Float64,
            Type::signed32(),
            MachineRepresentation::Tagged,
        );
        RepresentationChangeTest::check_two_changes(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeFloat64ToUint32,
            IrOpcodeValue::ChangeUint32ToTagged,
            MachineRepresentation::Float64,
            Type::unsigned32(),
            MachineRepresentation::Tagged,
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeTaggedToInt32,
            MachineRepresentation::Tagged,
            Type::signed32(),
            MachineRepresentation::Word32,
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeTaggedToUint32,
            MachineRepresentation::Tagged,
            Type::unsigned32(),
            MachineRepresentation::Word32,
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeTaggedToFloat64,
            MachineRepresentation::Tagged,
            Type::number(),
            MachineRepresentation::Float64,
        );
        RepresentationChangeTest::check_change(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::TruncateTaggedToFloat64,
            MachineRepresentation::Tagged,
            Type::number_or_undefined(),
            UseInfo::new(
                MachineRepresentation::Float64,
                Truncation::oddball_and_bigint_to_number(IdentifyZeros::DistinguishZeros),
                TypeCheckKind::None,
                FeedbackSource::new(),
            ),
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeTaggedToFloat64,
            MachineRepresentation::Tagged,
            Type::signed31(),
            MachineRepresentation::Float64,
        );
        // Int32,Uint32 <-> Float64 are actually machine conversions.
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeInt32ToFloat64,
            MachineRepresentation::Word32,
            Type::signed32(),
            MachineRepresentation::Float64,
        );
        RepresentationChangeTest::check_change_machine_representation_with_use_info(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeInt32ToFloat64,
            MachineRepresentation::Word32,
            Type::signed32_or_minus_zero(),
            MachineRepresentation::Float64,
            UseInfo::new(
                MachineRepresentation::Float64,
                Truncation::any(IdentifyZeros::IdentifyZeros, false),
                TypeCheckKind::None,
                FeedbackSource::new(),
            ),
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeUint32ToFloat64,
            MachineRepresentation::Word32,
            Type::unsigned32(),
            MachineRepresentation::Float64,
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeFloat64ToInt32,
            MachineRepresentation::Float64,
            Type::signed32(),
            MachineRepresentation::Word32,
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeFloat64ToUint32,
            MachineRepresentation::Float64,
            Type::unsigned32(),
            MachineRepresentation::Word32,
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::TruncateFloat64ToFloat32,
            MachineRepresentation::Float64,
            Type::number(),
            MachineRepresentation::Float32,
        );
        // Int32,Uint32 <-> Float32 require two changes.
        RepresentationChangeTest::check_two_changes(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeInt32ToFloat64,
            IrOpcodeValue::TruncateFloat64ToFloat32,
            MachineRepresentation::Word32,
            Type::signed32(),
            MachineRepresentation::Float32,
        );
        RepresentationChangeTest::check_two_changes(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeUint32ToFloat64,
            IrOpcodeValue::TruncateFloat64ToFloat32,
            MachineRepresentation::Word32,
            Type::unsigned32(),
            MachineRepresentation::Float32,
        );
        RepresentationChangeTest::check_two_changes(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeFloat32ToFloat64,
            IrOpcodeValue::ChangeFloat64ToInt32,
            MachineRepresentation::Float32,
            Type::signed32(),
            MachineRepresentation::Word32,
        );
        RepresentationChangeTest::check_two_changes(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeFloat32ToFloat64,
            IrOpcodeValue::ChangeFloat64ToUint32,
            MachineRepresentation::Float32,
            Type::unsigned32(),
            MachineRepresentation::Word32,
        );
        // Float32 <-> Tagged require two changes.
        RepresentationChangeTest::check_two_changes(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeFloat32ToFloat64,
            IrOpcodeValue::ChangeFloat64ToTagged,
            MachineRepresentation::Float32,
            Type::number(),
            MachineRepresentation::Tagged,
        );
        RepresentationChangeTest::check_two_changes(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeTaggedToFloat64,
            IrOpcodeValue::TruncateFloat64ToFloat32,
            MachineRepresentation::Tagged,
            Type::number(),
            MachineRepresentation::Float32,
        );
    }
}

pub static REPRESENTATION_CHANGE_TEST_SINGLE_CHANGES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_representation_change_test_single_changes_test_test_info() {
    *REPRESENTATION_CHANGE_TEST_SINGLE_CHANGES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRepresentationChangeTestSingleChangesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RepresentationChangeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SingleChanges".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    644,
                );
                t_2.live()
            },
            get_type_id_representation_change_test(),
            SuiteApiResolver::<RepresentationChangeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                644,
            ),
            SuiteApiResolver::<RepresentationChangeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                644,
            ),
            UniquePtrRepresentationChangeTestSingleChangesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RepresentationChangeTestSingleChangesTest>>(TestFactoryImplVtable::<RepresentationChangeTestSingleChangesTest>::new_representation_change_test_single_changes_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RepresentationChangeTestSingleChangesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RepresentationChangeTest::construct(this as *mut RepresentationChangeTest);
        *(this as *mut *const rt::Table) =
            &raw const REPRESENTATION_CHANGE_TEST_SINGLE_CHANGES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RepresentationChangeTest::destroy(this as *mut RepresentationChangeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTestSingleChangesTestVtable {
    pub destroy: unsafe fn(*mut RepresentationChangeTestSingleChangesTest),
    pub delete: unsafe fn(*mut RepresentationChangeTestSingleChangesTest),
    pub set_up: unsafe fn(*mut RepresentationChangeTestSingleChangesTest),
    pub tear_down: unsafe fn(*mut RepresentationChangeTestSingleChangesTest),
    pub test_body: unsafe fn(*mut RepresentationChangeTestSingleChangesTest),
    pub setup: unsafe fn(*mut RepresentationChangeTestSingleChangesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REPRESENTATION_CHANGE_TEST_SINGLE_CHANGES_TEST_VTABLE: rt::Const<(
    rt::VTable<RepresentationChangeTestSingleChangesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RepresentationChangeTestSingleChangesTestVtable {
        destroy: RepresentationChangeTestSingleChangesTest::destroy,
        delete: |p0| unsafe {
            RepresentationChangeTestSingleChangesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RepresentationChangeTestSingleChangesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTestSignednessInWord32Test {
    pub base: RepresentationChangeTest,
}

impl RepresentationChangeTestSignednessInWord32Test {
    pub unsafe fn test_body(this: *mut Self) {
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeTaggedToInt32,
            MachineRepresentation::Tagged,
            Type::signed32(),
            MachineRepresentation::Word32,
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeTaggedToUint32,
            MachineRepresentation::Tagged,
            Type::unsigned32(),
            MachineRepresentation::Word32,
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeInt32ToFloat64,
            MachineRepresentation::Word32,
            Type::signed32(),
            MachineRepresentation::Float64,
        );
        RepresentationChangeTest::check_change_machine_representation(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeFloat64ToInt32,
            MachineRepresentation::Float64,
            Type::signed32(),
            MachineRepresentation::Word32,
        );
        RepresentationChangeTest::check_change_machine_representation_with_use_info(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::TruncateFloat64ToWord32,
            MachineRepresentation::Float64,
            Type::number(),
            MachineRepresentation::Word32,
            UseInfo::new(
                MachineRepresentation::Word32,
                Truncation::word32(),
                TypeCheckKind::None,
                FeedbackSource::new(),
            ),
        );
        RepresentationChangeTest::check_change_machine_representation_with_use_info(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::CheckedTruncateTaggedToWord32,
            MachineRepresentation::Tagged,
            Type::non_internal(),
            MachineRepresentation::Word32,
            UseInfo::checked_number_or_oddball_as_word32(FeedbackSource::new()),
        );
        RepresentationChangeTest::check_two_changes(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeInt32ToFloat64,
            IrOpcodeValue::TruncateFloat64ToFloat32,
            MachineRepresentation::Word32,
            Type::signed32(),
            MachineRepresentation::Float32,
        );
        RepresentationChangeTest::check_two_changes(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::ChangeFloat32ToFloat64,
            IrOpcodeValue::TruncateFloat64ToWord32,
            MachineRepresentation::Float32,
            Type::number(),
            MachineRepresentation::Word32,
        );
        RepresentationChangeTest::check_change(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::CheckedUint32ToInt32,
            MachineRepresentation::Word32,
            Type::unsigned32(),
            UseInfo::checked_signed32_as_word32(IdentifyZeros::IdentifyZeros, FeedbackSource::new()),
        );
    }
}

pub static REPRESENTATION_CHANGE_TEST_SIGNEDNESS_IN_WORD32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_representation_change_test_signedness_in_word32_test_test_info() {
    *REPRESENTATION_CHANGE_TEST_SIGNEDNESS_IN_WORD32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRepresentationChangeTestSignednessInWord32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RepresentationChangeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SignednessInWord32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    732,
                );
                t_2.live()
            },
            get_type_id_representation_change_test(),
            SuiteApiResolver::<RepresentationChangeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                732,
            ),
            SuiteApiResolver::<RepresentationChangeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                732,
            ),
            UniquePtrRepresentationChangeTestSignednessInWord32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RepresentationChangeTestSignednessInWord32Test>>(TestFactoryImplVtable::<RepresentationChangeTestSignednessInWord32Test>::new_representation_change_test_signedness_in_word32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RepresentationChangeTestSignednessInWord32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RepresentationChangeTest::construct(this as *mut RepresentationChangeTest);
        *(this as *mut *const rt::Table) =
            &raw const REPRESENTATION_CHANGE_TEST_SIGNEDNESS_IN_WORD32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RepresentationChangeTest::destroy(this as *mut RepresentationChangeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTestSignednessInWord32TestVtable {
    pub destroy: unsafe fn(*mut RepresentationChangeTestSignednessInWord32Test),
    pub delete: unsafe fn(*mut RepresentationChangeTestSignednessInWord32Test),
    pub set_up: unsafe fn(*mut RepresentationChangeTestSignednessInWord32Test),
    pub tear_down: unsafe fn(*mut RepresentationChangeTestSignednessInWord32Test),
    pub test_body: unsafe fn(*mut RepresentationChangeTestSignednessInWord32Test),
    pub setup: unsafe fn(*mut RepresentationChangeTestSignednessInWord32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REPRESENTATION_CHANGE_TEST_SIGNEDNESS_IN_WORD32_TEST_VTABLE: rt::Const<(
    rt::VTable<RepresentationChangeTestSignednessInWord32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RepresentationChangeTestSignednessInWord32TestVtable {
        destroy: RepresentationChangeTestSignednessInWord32Test::destroy,
        delete: |p0| unsafe {
            RepresentationChangeTestSignednessInWord32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RepresentationChangeTestSignednessInWord32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTestMinusZeroCheckTest {
    pub base: RepresentationChangeTest,
}

impl RepresentationChangeTestMinusZeroCheckTest {
    pub unsafe fn test_body(this: *mut Self) {
        RepresentationChangeTest::test_minus_zero_check(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::CheckedFloat64ToInt32,
            Type::number_or_oddball(),
        );
        // plain_number cannot be minus zero so the minus zero check should be
        // eliminated.
        RepresentationChangeTest::test_minus_zero_check(
            this as *mut RepresentationChangeTest,
            IrOpcodeValue::CheckedFloat64ToInt32,
            Type::plain_number(),
        );
    }
}

pub static REPRESENTATION_CHANGE_TEST_MINUS_ZERO_CHECK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_representation_change_test_minus_zero_check_test_test_info() {
    *REPRESENTATION_CHANGE_TEST_MINUS_ZERO_CHECK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRepresentationChangeTestMinusZeroCheckTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RepresentationChangeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MinusZeroCheck".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    765,
                );
                t_2.live()
            },
            get_type_id_representation_change_test(),
            SuiteApiResolver::<RepresentationChangeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                765,
            ),
            SuiteApiResolver::<RepresentationChangeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                765,
            ),
            UniquePtrRepresentationChangeTestMinusZeroCheckTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RepresentationChangeTestMinusZeroCheckTest>>(TestFactoryImplVtable::<RepresentationChangeTestMinusZeroCheckTest>::new_representation_change_test_minus_zero_check_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RepresentationChangeTestMinusZeroCheckTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RepresentationChangeTest::construct(this as *mut RepresentationChangeTest);
        *(this as *mut *const rt::Table) =
            &raw const REPRESENTATION_CHANGE_TEST_MINUS_ZERO_CHECK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RepresentationChangeTest::destroy(this as *mut RepresentationChangeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTestMinusZeroCheckTestVtable {
    pub destroy: unsafe fn(*mut RepresentationChangeTestMinusZeroCheckTest),
    pub delete: unsafe fn(*mut RepresentationChangeTestMinusZeroCheckTest),
    pub set_up: unsafe fn(*mut RepresentationChangeTestMinusZeroCheckTest),
    pub tear_down: unsafe fn(*mut RepresentationChangeTestMinusZeroCheckTest),
    pub test_body: unsafe fn(*mut RepresentationChangeTestMinusZeroCheckTest),
    pub setup: unsafe fn(*mut RepresentationChangeTestMinusZeroCheckTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REPRESENTATION_CHANGE_TEST_MINUS_ZERO_CHECK_TEST_VTABLE: rt::Const<(
    rt::VTable<RepresentationChangeTestMinusZeroCheckTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RepresentationChangeTestMinusZeroCheckTestVtable {
        destroy: RepresentationChangeTestMinusZeroCheckTest::destroy,
        delete: |p0| unsafe {
            RepresentationChangeTestMinusZeroCheckTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RepresentationChangeTestMinusZeroCheckTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTestNopsTest {
    pub base: RepresentationChangeTest,
}

impl RepresentationChangeTestNopsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = RepresentationChangerTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), 0));
        // X -> X is always a nop for any single representation X.
        let mut i: usize = 0;
        while i < rt::len(MACHINE_TYPES.p()) {
            RepresentationChangerTester::check_nop(
                r,
                (*(MACHINE_TYPES.p() as *const MachineType).add(i)).representation(),
                Type::number(),
                (*(MACHINE_TYPES.p() as *const MachineType).add(i)).representation(),
            );
            i += 1;
        }
        // 32-bit floats.
        RepresentationChangerTester::check_nop(
            r,
            MachineRepresentation::Float32,
            Type::number(),
            MachineRepresentation::Float32,
        );
        // 32-bit words can be used as smaller word sizes and vice versa, because
        // loads from memory implicitly sign or zero extend the value to the
        // full machine word size, and stores implicitly truncate.
        RepresentationChangerTester::check_nop(
            r,
            MachineRepresentation::Word32,
            Type::signed32(),
            MachineRepresentation::Word8,
        );
        RepresentationChangerTester::check_nop(
            r,
            MachineRepresentation::Word32,
            Type::signed32(),
            MachineRepresentation::Word16,
        );
        RepresentationChangerTester::check_nop(
            r,
            MachineRepresentation::Word32,
            Type::signed32(),
            MachineRepresentation::Word32,
        );
        RepresentationChangerTester::check_nop(
            r,
            MachineRepresentation::Word8,
            Type::signed32(),
            MachineRepresentation::Word32,
        );
        RepresentationChangerTester::check_nop(
            r,
            MachineRepresentation::Word16,
            Type::signed32(),
            MachineRepresentation::Word32,
        );
        // kRepBit (result of comparison) is implicitly a wordish thing.
        RepresentationChangerTester::check_nop(
            r,
            MachineRepresentation::Bit,
            Type::boolean(),
            MachineRepresentation::Word8,
        );
        RepresentationChangerTester::check_nop(
            r,
            MachineRepresentation::Bit,
            Type::boolean(),
            MachineRepresentation::Word16,
        );
        RepresentationChangerTester::check_nop(
            r,
            MachineRepresentation::Bit,
            Type::boolean(),
            MachineRepresentation::Word32,
        );
    }
}

pub static REPRESENTATION_CHANGE_TEST_NOPS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_representation_change_test_nops_test_test_info() {
    *REPRESENTATION_CHANGE_TEST_NOPS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRepresentationChangeTestNopsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RepresentationChangeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Nops".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    772,
                );
                t_2.live()
            },
            get_type_id_representation_change_test(),
            SuiteApiResolver::<RepresentationChangeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                772,
            ),
            SuiteApiResolver::<RepresentationChangeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                772,
            ),
            UniquePtrRepresentationChangeTestNopsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RepresentationChangeTestNopsTest>>(
                    TestFactoryImplVtable::<RepresentationChangeTestNopsTest>::new_representation_change_test_nops_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RepresentationChangeTestNopsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RepresentationChangeTest::construct(this as *mut RepresentationChangeTest);
        *(this as *mut *const rt::Table) =
            &raw const REPRESENTATION_CHANGE_TEST_NOPS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RepresentationChangeTest::destroy(this as *mut RepresentationChangeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTestNopsTestVtable {
    pub destroy: unsafe fn(*mut RepresentationChangeTestNopsTest),
    pub delete: unsafe fn(*mut RepresentationChangeTestNopsTest),
    pub set_up: unsafe fn(*mut RepresentationChangeTestNopsTest),
    pub tear_down: unsafe fn(*mut RepresentationChangeTestNopsTest),
    pub test_body: unsafe fn(*mut RepresentationChangeTestNopsTest),
    pub setup: unsafe fn(*mut RepresentationChangeTestNopsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REPRESENTATION_CHANGE_TEST_NOPS_TEST_VTABLE: rt::Const<(
    rt::VTable<RepresentationChangeTestNopsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RepresentationChangeTestNopsTestVtable {
        destroy: RepresentationChangeTestNopsTest::destroy,
        delete: |p0| unsafe {
            RepresentationChangeTestNopsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RepresentationChangeTestNopsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTestTypeErrorsTest {
    pub base: RepresentationChangeTest,
}

impl RepresentationChangeTestTypeErrorsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = RepresentationChangerTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), 0));
        // Floats cannot be implicitly converted to/from comparison conditions.
        RepresentationChangerTester::check_type_error(
            r,
            MachineRepresentation::Bit,
            Type::number(),
            MachineRepresentation::Float32,
        );
        RepresentationChangerTester::check_type_error(
            r,
            MachineRepresentation::Bit,
            Type::boolean(),
            MachineRepresentation::Float32,
        );
        // Word64 is internal and shouldn't be implicitly converted.
        RepresentationChangerTester::check_type_error(
            r,
            MachineRepresentation::Word64,
            Type::internal(),
            MachineRepresentation::Tagged,
        );
        RepresentationChangerTester::check_type_error(
            r,
            MachineRepresentation::Tagged,
            Type::number(),
            MachineRepresentation::Word64,
        );
        RepresentationChangerTester::check_type_error(
            r,
            MachineRepresentation::Tagged,
            Type::boolean(),
            MachineRepresentation::Word64,
        );
        RepresentationChangerTester::check_type_error(
            r,
            MachineRepresentation::Word64,
            Type::internal(),
            MachineRepresentation::Word32,
        );
        RepresentationChangerTester::check_type_error(
            r,
            MachineRepresentation::Word32,
            Type::number(),
            MachineRepresentation::Word64,
        );
    }
}

pub static REPRESENTATION_CHANGE_TEST_TYPE_ERRORS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_representation_change_test_type_errors_test_test_info() {
    *REPRESENTATION_CHANGE_TEST_TYPE_ERRORS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRepresentationChangeTestTypeErrorsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RepresentationChangeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TypeErrors".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    808,
                );
                t_2.live()
            },
            get_type_id_representation_change_test(),
            SuiteApiResolver::<RepresentationChangeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                808,
            ),
            SuiteApiResolver::<RepresentationChangeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                808,
            ),
            UniquePtrRepresentationChangeTestTypeErrorsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RepresentationChangeTestTypeErrorsTest>>(TestFactoryImplVtable::<RepresentationChangeTestTypeErrorsTest>::new_representation_change_test_type_errors_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RepresentationChangeTestTypeErrorsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RepresentationChangeTest::construct(this as *mut RepresentationChangeTest);
        *(this as *mut *const rt::Table) =
            &raw const REPRESENTATION_CHANGE_TEST_TYPE_ERRORS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RepresentationChangeTest::destroy(this as *mut RepresentationChangeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTestTypeErrorsTestVtable {
    pub destroy: unsafe fn(*mut RepresentationChangeTestTypeErrorsTest),
    pub delete: unsafe fn(*mut RepresentationChangeTestTypeErrorsTest),
    pub set_up: unsafe fn(*mut RepresentationChangeTestTypeErrorsTest),
    pub tear_down: unsafe fn(*mut RepresentationChangeTestTypeErrorsTest),
    pub test_body: unsafe fn(*mut RepresentationChangeTestTypeErrorsTest),
    pub setup: unsafe fn(*mut RepresentationChangeTestTypeErrorsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REPRESENTATION_CHANGE_TEST_TYPE_ERRORS_TEST_VTABLE: rt::Const<(
    rt::VTable<RepresentationChangeTestTypeErrorsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RepresentationChangeTestTypeErrorsTestVtable {
        destroy: RepresentationChangeTestTypeErrorsTest::destroy,
        delete: |p0| unsafe {
            RepresentationChangeTestTypeErrorsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RepresentationChangeTestTypeErrorsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
